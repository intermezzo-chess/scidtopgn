//! Reading games from PGN text.
//!
//! [`parse_pgn`] reads every game and stops at the first that fails.
//! [`PgnParser`] yields each game or its error, so a caller can skip games
//! that fail. Each [`Game`] records problems that didn't stop it from being
//! read in [`Game::warnings`].
//!
//! The parser reads the notations SCID reads, not only standard SAN.
//! `docs/COMPATIBILITY.md` in the repository records where it differs from
//! SCID, and why.

use std::fmt;
use std::io::Read;

use shakmaty::san::{San, SanError};
use shakmaty::uci::UciMove;
use shakmaty::{Bitboard, CastlingSide, Chess, Color, File, Move, Position, Rank, Role, Square};

use crate::common::{GameResult, RatingType};
use crate::error::{Error, Result};
use crate::game::{
    comment_up_to_nul, AddedNag, Game, Marker, MoveNode, MAX_NAGS, MAX_TAGS, MAX_TAG_VALUE_LEN,
};
use crate::index::MAX_ELO;
use crate::mov::GameMove;
use crate::pgn_input::PgnInput;
use crate::position::{chess_from_fen_reporting_drops, ScidPosition};
use crate::Date;

/// A problem in a PGN game that didn't stop the game from being read.
///
/// `docs/COMPATIBILITY.md` lists the warnings and compares them with SCID. As
/// for [`Error`](crate::Error), the text that `Display` writes can change in
/// any release.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PgnWarning {
    /// The game's number in the input, counting from 1.
    pub game: usize,
    /// The line of the input the warning is about.
    pub line: u32,
    /// What the warning is about.
    pub kind: PgnWarningKind,
}

/// Gives the game, the line, and the problem, such as
/// `PGN game 1, line 3: skipped unknown text "zz"`.
impl fmt::Display for PgnWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PGN game {}, line {}: {}",
            self.game, self.line, self.kind
        )
    }
}

/// What a [`PgnWarning`] is about.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PgnWarningKind {
    /// Text in the moves that isn't a move, an annotation, or a result, such
    /// as `zz` or `nf3`. It is skipped.
    UnknownText {
        /// The text skipped.
        text: String,
    },
    /// Castling after the king or rook has moved and returned. SCID plays
    /// it, so this crate does too.
    CastlingWithoutRight {
        /// The move as written.
        text: String,
    },
    /// `O-O` played as `O-O-O` because only queenside castling is legal, as
    /// SCID does.
    KingsideReadAsQueenside {
        /// The move as written.
        text: String,
    },
    /// Castling rights in the `FEN` tag that don't fit the position. They
    /// are dropped.
    FenCastlingRights {
        /// The rights dropped, in FEN notation.
        rights: String,
    },
    /// An en passant square in the `FEN` tag that no pawn could have just
    /// moved past. It is dropped.
    FenEnPassant {
        /// The square dropped.
        square: Square,
    },
    /// The result at the end of the moves differs from the `Result` tag.
    /// The result at the end of the moves is used.
    ResultMismatch {
        /// The result in the `Result` tag.
        tag: GameResult,
        /// The result at the end of the moves.
        moves: GameResult,
    },
    /// The moves don't end with a result, so the `Result` tag, if any, is
    /// used.
    MissingResult {
        /// The result in the `Result` tag, if there is one.
        tag: Option<GameResult>,
    },
    /// A tag whose name is longer than 255 bytes, which SCID doesn't read.
    /// The tag is dropped.
    LongTagName {
        /// The name's length in bytes.
        length: usize,
    },
    /// A tag whose value is longer than 255 bytes, which SCID doesn't read.
    /// The tag is dropped.
    LongTagValue {
        /// The tag's name.
        name: String,
        /// The value's length in bytes.
        length: usize,
    },
    /// Text that isn't valid UTF-8, read with [`PgnParser::from_bytes`]. Its
    /// bytes are read as Windows-1252. Given once per game, on the first
    /// line with such bytes.
    NotUtf8,
    /// A result inside a variation. It is skipped, and the game goes on.
    /// SCID ends the game there instead.
    ResultInVariation {
        /// The result skipped.
        result: GameResult,
    },
    /// A rating above 4,000, the most an index entry stores, in a rating
    /// tag or at the end of a player's name. 4,000 is used, as in SCID.
    RatingTooLarge {
        /// The tag's name, such as `WhiteElo` or `White`.
        tag: String,
        /// The rating as written.
        rating: String,
    },
    /// A NAG after a move's first 7, the most SCID keeps. It is dropped, as
    /// in SCID.
    TooManyNags {
        /// The NAG dropped.
        nag: u8,
    },
    /// A NUL byte in a comment. The comment ends there, as in SCID, and
    /// the text after it is dropped.
    NulInComment,
    /// A tag with a new name once the game has tags of [`MAX_TAGS`] names
    /// besides those with fields of their own, the most SCID holds. It is
    /// dropped. A tag with one of those names still replaces its value,
    /// without a warning.
    TooManyTags {
        /// The tag's name.
        name: String,
    },
}

/// Describes the problem in a phrase, such as `skipped unknown text "zz"`.
impl fmt::Display for PgnWarningKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownText { text } => write!(f, "skipped unknown text {text:?}"),
            Self::CastlingWithoutRight { text } => {
                write!(f, "{text:?} castles without the castling right")
            }
            Self::KingsideReadAsQueenside { text } => write!(
                f,
                "read {text:?} as O-O-O because only queenside castling is legal"
            ),
            Self::FenCastlingRights { rights } => write!(
                f,
                "dropped castling rights {rights:?} from the FEN because they don't fit the position"
            ),
            Self::FenEnPassant { square } => write!(
                f,
                "dropped en passant square {square} from the FEN because no pawn could have just moved past it"
            ),
            Self::ResultMismatch { tag, moves } => write!(
                f,
                "the result {moves} after the moves replaces the Result tag {tag}"
            ),
            Self::MissingResult { tag: Some(tag) } => write!(
                f,
                "the moves don't end with a result, so the Result tag {tag} is used"
            ),
            Self::MissingResult { tag: None } => write!(
                f,
                "the moves don't end with a result, and there is no Result tag"
            ),
            Self::LongTagName { length } => write!(
                f,
                "dropped a tag because its name is {length} bytes, more than {MAX_TAG_VALUE_LEN}"
            ),
            Self::LongTagValue { name, length } => write!(
                f,
                "dropped tag {name:?} because its value is {length} bytes, more than {MAX_TAG_VALUE_LEN}"
            ),
            Self::TooManyTags { name } => write!(
                f,
                "dropped tag {name:?} because a game keeps at most {MAX_TAGS} tags besides those SCID stores in its index"
            ),
            Self::NotUtf8 => write!(f, "read text that isn't UTF-8 as Windows-1252"),
            Self::ResultInVariation { result } => {
                write!(f, "skipped result \"{result}\" inside a variation")
            }
            Self::RatingTooLarge { tag, rating } => write!(
                f,
                "read rating {rating:?} in tag {tag:?} as {MAX_ELO}, the highest rating SCID stores"
            ),
            Self::TooManyNags { nag } => write!(
                f,
                "dropped NAG ${nag} because a move keeps at most {}",
                MAX_NAGS - 1
            ),
            Self::NulInComment => write!(
                f,
                "ended a comment at a NUL byte and dropped the text after it"
            ),
        }
    }
}

/// How a line of moves ended.
enum LineEnd {
    /// The game's result, on `line`.
    Result { result: GameResult, line: u32 },
    /// The end of the input, or the next game's tags, after `line`.
    Missing { line: u32 },
    /// The `)` that ends a variation.
    Variation,
}

/// A token in the moves, after any move number.
#[derive(Debug, PartialEq)]
enum MoveToken {
    /// A move, with the annotation symbols written directly after it.
    Move {
        text: String,
        suffix: String,
    },
    /// Annotation symbols on their own, as NAGs.
    Nags(Vec<u8>),
    Result(GameResult),
    /// A move number, dots, a check sign, or an en passant marker.
    Ignored,
    /// Anything else. It is skipped with a warning.
    Unknown(String),
}

type MoveError = Box<dyn std::error::Error + Send + Sync>;

/// A move read from PGN, and the warning reading it raised, if any.
#[derive(Debug)]
struct ParsedMove {
    mv: GameMove,
    warning: Option<PgnWarningKind>,
}

impl From<GameMove> for ParsedMove {
    fn from(mv: GameMove) -> Self {
        ParsedMove { mv, warning: None }
    }
}

impl From<Move> for ParsedMove {
    fn from(m: Move) -> Self {
        GameMove::Move(m).into()
    }
}

/// Reads games from PGN text.
///
/// As an iterator, it yields each game or the error that stopped it. A game
/// starts at a line that starts with `[`, its first tag. Text before that
/// line, such as notes before the first game, is kept as the comment before
/// the game's first move, and text after the last game is dropped. After an
/// error it resumes at the next game's tags.
///
/// # Examples
///
/// Keep the games that parse and report the others:
///
/// ```
/// use scidtopgn::PgnParser;
///
/// let pgn = "[Event \"A\"]\n\n1. e4 e5 *\n\n\
///            [Event \"B\"]\n\n1. e4 Ke7 Ke2 *\n\n\
///            [Event \"C\"]\n\n1. d4 d5 1-0\n";
///
/// let mut games = Vec::new();
/// for result in PgnParser::new(pgn) {
///     match result {
///         Ok(game) => games.push(game),
///         Err(err) => eprintln!("skipped: {err}"),
///     }
/// }
/// let events: Vec<_> = games.iter().map(|game| game.event.as_str()).collect();
/// assert_eq!(events, ["A", "C"]);
/// ```
pub struct PgnParser<'a> {
    /// The input's text from just before the current game, or from earlier.
    /// The text before it is dropped as games are read.
    input: PgnInput<'a>,
    /// The position in `input`.
    pos: usize,
    line: u32,
    games: usize,
    /// The line the game last read starts on, or 0 before the first.
    game_line: u32,
    in_movetext: bool,
    /// How the current game's header failed, which decides whether the tag
    /// lines after it are the failed game's or the next game's. A broken
    /// header until a tag fails to read as anything else, before any tag
    /// of it was read.
    failed_header: FailedHeader,
    /// Whether reading the input failed, which ends the games.
    read_failed: bool,
}

/// How a failed header ends, which decides whether the tag lines after it
/// are the failed game's or the next game's.
#[derive(Clone, Copy)]
enum FailedHeader {
    /// The header ended at a line that isn't a tag at all, before any of
    /// its tags was read: the first well-formed tag after it starts a new
    /// game.
    Ended,
    /// The header is broken: its remaining tag lines are the failed
    /// game's own, and are skipped with it.
    Broken,
}

impl<'a> PgnParser<'a> {
    /// Reads games from `input`.
    pub fn new(input: &'a str) -> Self {
        Self::from_bytes(input.as_bytes())
    }

    /// Reads games from PGN that may not be valid UTF-8, such as a Latin-1
    /// file. Bytes that aren't valid UTF-8 are read as Windows-1252, and
    /// each game with such bytes gets a [`PgnWarningKind::NotUtf8`] warning.
    /// Valid UTF-8 is read as [`PgnParser::new`] reads it.
    pub fn from_bytes(input: &'a [u8]) -> Self {
        Self::from_reader(input)
    }

    /// Reads games from `reader`, such as a file or stdin, as
    /// [`from_bytes`](Self::from_bytes) reads its input, whatever amounts
    /// each read returns.
    ///
    /// The parser reads a block at a time, and holds the text of the game
    /// it is reading, not the games before it, so its memory doesn't grow
    /// with the number of games. It needn't be given a `BufReader`. The
    /// reader must be [`Send`], so that the parser is `Send` and `Sync`:
    /// pass [`std::io::stdin()`] rather than its lock, for example.
    ///
    /// # Errors
    ///
    /// As an iterator, a read that fails, other than with
    /// [`ErrorKind::Interrupted`](std::io::ErrorKind::Interrupted), which is
    /// retried, yields [`Error::Io`] in place of the game being read, and
    /// then no more games. [`parse_game`](Self::parse_game) returns it.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fs::File;
    /// use scidtopgn::PgnParser;
    ///
    /// # let dir = tempfile::tempdir()?;
    /// # let path = dir.path().join("games.pgn");
    /// # std::fs::write(&path, "[Event \"A\"]\n\n1. e4 *\n\n[Event \"B\"]\n\n1. d4 *\n")?;
    /// let mut events = Vec::new();
    /// for result in PgnParser::from_reader(File::open(&path)?) {
    ///     events.push(result?.event);
    /// }
    /// assert_eq!(events, ["A", "B"]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_reader(reader: impl Read + Send + 'a) -> Self {
        PgnParser {
            input: PgnInput::new(reader),
            pos: 0,
            line: 1,
            games: 0,
            game_line: 0,
            in_movetext: false,
            failed_header: FailedHeader::Broken,
            read_failed: false,
        }
    }

    /// The number of the game last read, counting from 1, or 0 before the
    /// first. Games that failed count, so it is the number an
    /// [`Error::PgnGame`] or a [`PgnWarning`] for the game gives.
    ///
    /// With [`game_line`](Self::game_line), it names a game that parsed but
    /// fails later, such as one too large to store in a database.
    ///
    /// # Examples
    ///
    /// ```
    /// use scidtopgn::PgnParser;
    ///
    /// let pgn = "[Event \"A\"]\n\n1. e4 Ke7 Ke2 *\n\n[Event \"B\"]\n\n1. d4 *\n";
    /// let mut parser = PgnParser::new(pgn);
    /// assert!(parser.next().unwrap().is_err());
    /// let game = parser.next().unwrap()?;
    /// assert_eq!(game.event, "B");
    /// assert_eq!((parser.game_number(), parser.game_line()), (2, 5));
    /// # Ok::<(), scidtopgn::Error>(())
    /// ```
    pub fn game_number(&self) -> usize {
        self.games
    }

    /// The line the game last read starts on, counting from 1, or 0 before
    /// the first. As an iterator, a game starts at its first tag line, the
    /// line an [`Error::PgnGame`] gives. [`parse_game`](Self::parse_game)
    /// starts a game where it starts reading.
    pub fn game_line(&self) -> u32 {
        self.game_line
    }

    /// Prepares to read a game: drops the text that the parser can no
    /// longer need, and reads more if all of it has been read.
    fn start_game(&mut self) {
        // Looking back from a position, the parser reads only the whitespace
        // before it on its line, up to a line break or another character.
        // That character and the text after it are kept.
        let keep = self.input.chars()[..self.pos]
            .iter()
            .rposition(|&c| c == '\n' || !(c == '\u{feff}' || c.is_whitespace()))
            .unwrap_or(0);
        self.pos -= self.input.drop_before(keep);
        if self.pos == self.input.chars().len() {
            self.input.fill();
        }
    }

    /// Ends reading after a read failed, and returns its error.
    fn take_read_error(&mut self) -> Option<Error> {
        let err = self.input.take_error()?;
        self.read_failed = true;
        Some(Error::Io(err))
    }

    fn peek(&self) -> Option<char> {
        self.input.chars().get(self.pos).copied()
    }

    /// Moves past the next character. More input is read when the window
    /// runs out, so that `peek` returns `None` only at the end.
    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        if self.pos == self.input.chars().len() {
            self.input.fill();
        }
        Some(c)
    }

    fn at_line_start(&self) -> bool {
        self.pos == 0 || self.input.chars()[self.pos - 1] == '\n'
    }

    /// Whether the next character starts a tag line: a `[` with only
    /// whitespace or a byte order mark before it on its line, as text
    /// before a game allows.
    fn at_tag_line(&self) -> bool {
        self.peek() == Some('[')
            && self.input.chars()[..self.pos]
                .iter()
                .rev()
                .find(|&&c| !(c == '\u{feff}' || (c.is_whitespace() && c != '\n')))
                .is_none_or(|&c| c == '\n')
    }

    fn error(&self, message: &str) -> Error {
        Error::Parse {
            line: self.line,
            message: message.to_string(),
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Skips whitespace other than line breaks, and byte order marks.
    fn skip_line_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\u{feff}' || (c.is_whitespace() && c != '\n') {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Moves back to `pos`, on line `line`.
    fn rewind(&mut self, pos: usize, line: u32) {
        self.pos = pos;
        self.line = line;
    }

    fn skip_to_end_of_line(&mut self) {
        while let Some(c) = self.peek() {
            self.advance();
            if c == '\n' {
                break;
            }
        }
    }

    /// Reads the text before the next game, up to the line whose first
    /// character other than whitespace or a byte order mark is `[`. Like
    /// SCID, everything before that line is text, even moves. Returns `None`
    /// if no game follows.
    ///
    /// Unlike SCID, a `[` after a result or a comment on the same line is
    /// text. A game starts only at a tag line, as everywhere else in the
    /// parser.
    ///
    /// Lines are joined by line breaks, without whitespace at their end or
    /// blank lines around them. Line comments and brace comments are skipped.
    ///
    /// The second item is the line of the first NUL in the text, if there
    /// is one, so a warning can name the line the damaged input is on
    /// rather than the first tag's line.
    fn read_pre_game_text(&mut self) -> Option<(String, Option<u32>)> {
        let mut lines: Vec<String> = Vec::new();
        let mut nul_line = None;
        loop {
            // A whole line, or the rest of one after a result or comment.
            // Recovery from a failed game can stop inside a line's indent.
            let whole_line = self.input.chars()[..self.pos]
                .iter()
                .rev()
                .take_while(|&&c| c != '\n')
                .all(|&c| c == '\u{feff}' || c.is_whitespace());
            let start = self.pos;
            let mut had_comment = false;
            loop {
                while self
                    .peek()
                    .is_some_and(|c| c == '\u{feff}' || (c.is_whitespace() && c != '\n'))
                {
                    self.advance();
                }
                if self.peek() != Some('{') {
                    break;
                }
                self.skip_comment();
                had_comment = true;
            }
            match self.peek()? {
                // A `[` after a result or comment on its line is text.
                '[' if whole_line && !had_comment => break,
                '%' | ';' => self.skip_to_end_of_line(),
                _ => {
                    let from = if whole_line && !had_comment {
                        start
                    } else {
                        self.pos
                    };
                    // The line the text is on, before reading to its end
                    // moves past the line break.
                    let text_line = self.line;
                    self.skip_to_end_of_line();
                    let line: String = self.input.chars()[from..self.pos].iter().collect();
                    let line = line.trim_start_matches('\u{feff}').trim_end();
                    // A blank line is kept only between lines of text.
                    if !line.is_empty() || !(had_comment || lines.is_empty()) {
                        if nul_line.is_none() && line.contains('\0') {
                            nul_line = Some(text_line);
                        }
                        lines.push(line.to_string());
                    }
                }
            }
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        Some((lines.join("\n"), nul_line))
    }

    /// Whether the line starting at the current `[` is a well-formed tag:
    /// `read_tag` reads it. Only called with the parser at a `[`.
    fn at_well_formed_tag_line(&mut self) -> bool {
        let (pos, line) = (self.pos, self.line);
        let well_formed = self.read_tag().is_ok();
        self.rewind(pos, line);
        well_formed
    }

    /// Whether the line starting at the current `[` is a broken tag,
    /// decided by how far the tag parser gets over the line, as
    /// [`tag_ahead_is_broken`](Self::tag_ahead_is_broken) reads it. Only
    /// called with the parser at a `[`.
    fn at_broken_tag_line(&mut self) -> bool {
        let (pos, line) = (self.pos, self.line);
        let broken = self.tag_ahead_is_broken();
        self.rewind(pos, line);
        broken
    }

    /// Whether the tag starting at the current `[` is broken: the tag
    /// parser reads a name from it — any characters but whitespace or
    /// `]`, as [`read_tag_name`](Self::read_tag_name) reads one — and
    /// reaches the value: its opening quote, the `]` where the value
    /// belongs (`[Site]`), or one unquoted word followed by the `]` or
    /// the end of the line (`[Site unquoted]`). A line the parser reads
    /// no tag out of isn't a broken tag: in `[Note: see below]` the
    /// words after the first are prose, not a value. A line whose name
    /// is one of the PGN standard's tag names is a broken tag however
    /// its value reads: `[Event World Championship]` is a tag with its
    /// quotes missing, not prose, and in `[Event"Bad"]` the quote
    /// didn't begin a value only because its whitespace is missing.
    fn tag_ahead_is_broken(&mut self) -> bool {
        self.advance();
        self.skip_whitespace();
        let name = self.read_tag_name();
        if name.is_empty() {
            return false;
        }
        // A quote inside the name means the quote didn't begin a value
        // after a name — unless the part before it is a standard tag
        // name, so `[Event"Bad"]` is a tag with its whitespace missing.
        if let Some((before_quote, _)) = name.split_once('"') {
            return is_standard_tag_name(before_quote);
        }
        self.skip_whitespace();
        match self.peek() {
            // The value began, or there is no value: a tag either way,
            // however the rest of it reads.
            Some('"') | Some(']') => true,
            // An unquoted value: a tag if it is the line's last word —
            // or if the name is a standard tag's, however many words
            // the value has: word count alone must not decide that a
            // standard tag is prose.
            Some(_) => {
                if is_standard_tag_name(&name) {
                    loop {
                        self.read_tag_name();
                        self.skip_line_whitespace();
                        if matches!(self.peek(), Some(']') | Some('\n') | None) {
                            break;
                        }
                    }
                    true
                } else {
                    self.read_tag_name();
                    self.skip_line_whitespace();
                    matches!(self.peek(), Some(']') | Some('\n') | None)
                }
            }
            None => false,
        }
    }

    /// Whether the line starting at the current `[` is a well-formed tag:
    /// `read_tag` reads it. Only called with the parser at a `[`.
    fn at_well_formed_tag_line(&mut self) -> bool {
        let (pos, line) = (self.pos, self.line);
        let well_formed = self.read_tag().is_ok();
        self.rewind(pos, line);
        well_formed
    }

    /// Whether the line starting at the current `[` is a broken tag,
    /// decided by how far the tag parser gets over the line, as
    /// [`tag_ahead_is_broken`](Self::tag_ahead_is_broken) reads it. Only
    /// called with the parser at a `[`.
    fn at_broken_tag_line(&mut self) -> bool {
        let (pos, line) = (self.pos, self.line);
        let broken = self.tag_ahead_is_broken();
        self.rewind(pos, line);
        broken
    }

    /// Whether the tag starting at the current `[` is broken: the tag
    /// parser reads a name from it — any characters but whitespace or
    /// `]`, as [`read_tag_name`](Self::read_tag_name) reads one — and
    /// reaches the value: its opening quote, the `]` where the value
    /// belongs (`[Site]`), or one unquoted word followed by the `]` or
    /// the end of the line (`[Site unquoted]`). A line the parser reads
    /// no tag out of isn't a broken tag: in `[Note: see below]` the
    /// words after the first are prose, not a value. A line whose name
    /// is one of the PGN standard's tag names is a broken tag however
    /// its value reads: `[Event World Championship]` is a tag with its
    /// quotes missing, not prose, and in `[Event"Bad"]` the quote
    /// didn't begin a value only because its whitespace is missing.
    fn tag_ahead_is_broken(&mut self) -> bool {
        self.advance();
        self.skip_whitespace();
        let name = self.read_tag_name();
        if name.is_empty() {
            return false;
        }
        // A quote inside the name means the quote didn't begin a value
        // after a name — unless the part before it is a standard tag
        // name, so `[Event"Bad"]` is a tag with its whitespace missing.
        if let Some((before_quote, _)) = name.split_once('"') {
            return is_standard_tag_name(before_quote);
        }
        self.skip_whitespace();
        match self.peek() {
            // The value began, or there is no value: a tag either way,
            // however the rest of it reads.
            Some('"') | Some(']') => true,
            // An unquoted value: a tag if it is the line's last word —
            // or if the name is a standard tag's, however many words
            // the value has: word count alone must not decide that a
            // standard tag is prose.
            Some(_) => {
                if is_standard_tag_name(&name) {
                    loop {
                        self.read_tag_name();
                        self.skip_line_whitespace();
                        if matches!(self.peek(), Some(']') | Some('\n') | None) {
                            break;
                        }
                    }
                    true
                } else {
                    self.read_tag_name();
                    self.skip_line_whitespace();
                    matches!(self.peek(), Some(']') | Some('\n') | None)
                }
            }
            None => false,
        }
    }

    /// Skips the rest of a game that failed to parse, up to the next tag
    /// line outside a comment. If the game failed in its tags, its remaining
    /// tag lines are skipped first; a failed tag leaves the parser just after
    /// its `[`. If the failed header ended at a line that isn't a tag at
    /// all, before any of its tags was read, the first well-formed tag
    /// after it starts the next game instead of being skipped with the
    /// failed one. A broken tag after the header ended starts a broken
    /// header instead: its remaining tags and moves are the failed game's.
    fn skip_to_next_game(&mut self, header: FailedHeader) {
        if !self.in_movetext {
            if !self.at_line_start() {
                self.skip_to_end_of_line();
            }
            let mut header = header;
            loop {
                self.skip_line_whitespace();
                if self.peek() != Some('[') {
                    break;
                }
                if matches!(header, FailedHeader::Ended) {
                    if self.at_well_formed_tag_line() {
                        break;
                    }
                    if self.at_broken_tag_line() {
                        header = FailedHeader::Broken;
                    }
                }
                self.skip_to_end_of_line();
            }
        }
        // Comments are read as the movetext parser reads them, so a brace in
        // a line comment doesn't hide the following games.
        while let Some(c) = self.peek() {
            if self.at_tag_line() {
                return;
            }
            match c {
                '{' => self.skip_comment(),
                ';' | '%' => self.skip_to_end_of_line(),
                _ => {
                    self.advance();
                }
            }
        }
    }

    /// Reads a tag value, which must end on its line. `\"` and `\\` are
    /// escapes, as in the PGN standard. A `\` before any other character is
    /// kept, as SCID keeps it.
    fn read_string(&mut self) -> Result<String> {
        self.skip_whitespace();
        if self.peek() != Some('"') {
            return Err(self.error("Expected '\"'"));
        }
        self.advance();

        let mut result = String::new();
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.advance();
            match c {
                '"' => return Ok(result),
                '\\' => match self.peek() {
                    Some(escaped @ ('"' | '\\')) => {
                        result.push(escaped);
                        self.advance();
                    }
                    _ => result.push(c),
                },
                _ => result.push(c),
            }
        }
        Err(self.error("Unterminated string"))
    }

    /// Parses a game from the current position. Unlike the iterator, it
    /// reads text before the game's tags, or a game without tags, as moves.
    ///
    /// Problems that don't stop the game from being read are recorded in
    /// [`Game::warnings`].
    ///
    /// # Errors
    ///
    /// Returns an error if a tag, the `FEN`, or a move is invalid, if the
    /// `Variant` tag names a variant other than standard chess, or if
    /// variations are nested more than 100 levels deep or a move has more
    /// than 255 of them, and [`Error::Io`] if reading the input fails.
    pub fn parse_game(&mut self) -> Result<Game> {
        self.start_game();
        let start = self.pos;
        self.game_line = self.line;
        let result = self.read_game("", None);
        if let Some(err) = self.take_read_error() {
            return Err(err);
        }
        let mut game = result?;
        self.warn_not_utf8(&mut game, start);
        Ok(game)
    }

    /// Parses a game, with `pre_game_text` as the comment before its first
    /// move, ahead of any comment after its tags. `pre_game_nul_line` is
    /// the line of the first NUL in that text, if there is one.
    fn read_game(&mut self, pre_game_text: &str, pre_game_nul_line: Option<u32>) -> Result<Game> {
        self.games += 1;
        let mut game = Game::new();
        // The warning for a NUL in the text before the game is recorded
        // before the tags are read, so the game's warnings stay in line
        // order, as `warn_not_utf8` assumes when it places its own warning
        // among them.
        if !pre_game_text.is_empty() {
            if let Some(line) = pre_game_nul_line {
                self.warn(&mut game, line, PgnWarningKind::NulInComment);
            }
        }
        let mut fen = None;
        let mut variant = None;
        let mut result_tag = None;
        let mut comments = Vec::new();
        let mut comment_nul_lines = Vec::new();
        self.in_movetext = false;
        self.failed_header = FailedHeader::Broken;
        // Whether a tag of this header has been read. A malformed line
        // after one is part of the header, not boundary prose before a
        // game, however the tag parser reads the line.
        let mut header_established = false;

        loop {
            self.skip_whitespace();

            match self.peek() {
                None => break,
                Some('[') => {
                    let (pos, line) = (self.pos, self.line);
                    let (name, value) = self.read_tag().inspect_err(|_| {
                        // A malformed tag may have read past its line, into
                        // the next game. Recovery starts from the tag.
                        self.rewind(pos, line);
                        // A line that isn't a tag at all ends the failed
                        // header; a broken tag doesn't. The distinction is
                        // how far the tag parser gets over the line, not
                        // the error's message: `Expected '"'` also
                        // describes a genuine tag missing its opening
                        // quote or value. Once a tag of the header has
                        // been read, though, the line is part of that
                        // header however the parser reads it: word count
                        // or quote placement alone must not reopen its
                        // remaining tags as a new game.
                        self.failed_header = if header_established || self.at_broken_tag_line() {
                            FailedHeader::Broken
                        } else {
                            FailedHeader::Ended
                        };
                        self.advance();
                    })?;
                    // A tag was read: the header is established.
                    header_established = true;
                    // Like SCID, a comment between tags is ignored.
                    comments.clear();
                    // Like SCID, a tag too long to store is dropped, whatever
                    // tag it is.
                    if name.len() > MAX_TAG_VALUE_LEN {
                        let kind = PgnWarningKind::LongTagName { length: name.len() };
                        self.warn(&mut game, line, kind);
                    } else if value.len() > MAX_TAG_VALUE_LEN {
                        let length = value.len();
                        let kind = PgnWarningKind::LongTagValue { name, length };
                        self.warn(&mut game, line, kind);
                    } else if name == "FEN" {
                        fen = Some((value, line));
                    } else {
                        if name == "Variant" {
                            variant = Some(value.clone());
                        } else if name == "Result" {
                            result_tag = Some(parse_result(&value));
                        }
                        if let Some(kind) = apply_tag(&mut game, &name, value) {
                            self.warn(&mut game, line, kind);
                        }
                    }
                }
                Some('%') => {
                    self.skip_to_end_of_line();
                }
                Some('{') => {
                    // A comment after the tags comes before the first move.
                    // An unterminated one runs to the end of the input, so
                    // there is nothing after it to read. Its NUL warning
                    // is recorded only after the FEN tag is checked below,
                    // in line order; warning here would put it before a
                    // FEN warning for an earlier line.
                    if let Ok((comment, nul_line)) = self.read_brace_comment() {
                        if let Some(line) = nul_line {
                            comment_nul_lines.push(line);
                        }
                        comments.push(comment);
                    }
                }
                Some(';') => {
                    self.skip_comment();
                }
                Some(c) if c.is_ascii_alphanumeric() || matches!(c, '$' | '*' | '(' | '-') => {
                    break;
                }
                // A stray closing brace or bracket before the first move
                // warns, as it does after a move. Other characters the
                // header loop skips stay silent: they are annotation symbols
                // or move-number punctuation, not stray closers.
                Some(c @ ('}' | ']')) => {
                    let line = self.line;
                    self.advance();
                    let text = c.to_string();
                    self.warn(&mut game, line, PgnWarningKind::UnknownText { text });
                }
                Some(_) => {
                    self.advance();
                }
            }
        }

        // Checked here rather than in `game.tags`, which keeps at most
        // MAX_TAGS tags.
        if let Some(variant) = variant.filter(|v| !is_standard_chess(v)) {
            return Err(Error::UnsupportedVariant { variant });
        }
        // Like SCID, a FEN tag sets the start position whether or not the
        // game also has a SetUp tag.
        if let Some((fen, line)) = fen {
            let (chess, dropped) = chess_from_fen_reporting_drops(&fen)?;
            if dropped.castling_rights.any() {
                let rights = castling_rights_text(dropped.castling_rights);
                self.warn(
                    &mut game,
                    line,
                    PgnWarningKind::FenCastlingRights { rights },
                );
            }
            if let Some(square) = dropped.ep_square {
                self.warn(&mut game, line, PgnWarningKind::FenEnPassant { square });
            }
            game.start_position = Some(chess);
        }
        // The comments above were read before the FEN tag was checked,
        // so the warnings for NULs in them are recorded only now, among
        // the FEN warnings in line order, as `warn_not_utf8` assumes
        // when it places its own warning among them.
        for line in comment_nul_lines {
            self.warn_in_line_order(&mut game, line, PgnWarningKind::NulInComment);
        }

        let start_idx = game.moves.len();
        let mut start = MoveNode::new();
        start.marker = Marker::StartMarker;
        game.moves.push(start);
        game.first_move = Some(start_idx);
        game.current_move = Some(start_idx);
        if !pre_game_text.is_empty() {
            game.append_comment(comment_up_to_nul(pre_game_text));
        }
        for comment in &comments {
            game.append_comment(comment);
        }

        let position = game.initial_position()?;
        self.in_movetext = true;
        // Like SCID, the result after the moves wins over the Result tag.
        match self.parse_line(&mut game, position, 0)? {
            LineEnd::Result { result, line } => {
                if let Some(tag) = result_tag.filter(|&tag| tag != result) {
                    let kind = PgnWarningKind::ResultMismatch { tag, moves: result };
                    self.warn(&mut game, line, kind);
                }
                game.result = result;
            }
            LineEnd::Missing { line } => {
                let kind = PgnWarningKind::MissingResult { tag: result_tag };
                self.warn(&mut game, line, kind);
            }
            LineEnd::Variation => {}
        }

        Ok(game)
    }

    /// Records a warning about the current game.
    fn warn(&self, game: &mut Game, line: u32, kind: PgnWarningKind) {
        game.warnings.push(PgnWarning {
            game: self.games,
            line,
            kind,
        });
    }

    /// Adds `nag` to the current move, with a warning if the move already
    /// has the most NAGs it keeps.
    fn add_nag(&self, game: &mut Game, line: u32, nag: u8) {
        if game.add_nag(nag) == AddedNag::MoveFull {
            self.warn(game, line, PgnWarningKind::TooManyNags { nag });
        }
    }

    /// Records a warning about the current game, among the game's
    /// others in line order.
    fn warn_in_line_order(&self, game: &mut Game, line: u32, kind: PgnWarningKind) {
        let at = game.warnings.partition_point(|w| w.line <= line);
        game.warnings.insert(
            at,
            PgnWarning {
                game: self.games,
                line,
                kind,
            },
        );
    }

    /// Records a warning if the game, read from `start` to the current
    /// position, had bytes that weren't valid UTF-8. The warning is placed
    /// among the game's others in line order.
    fn warn_not_utf8(&self, game: &mut Game, start: usize) {
        let not_utf8 = self.input.not_utf8();
        let i = not_utf8.partition_point(|&(pos, _)| pos < start);
        let Some(&(_, line)) = not_utf8.get(i).filter(|&&(pos, _)| pos < self.pos) else {
            return;
        };
        self.warn_in_line_order(game, line, PgnWarningKind::NotUtf8);
    }

    /// Reads a tag pair. Its tokens may be on separate lines.
    fn read_tag(&mut self) -> Result<(String, String)> {
        self.advance();

        self.skip_whitespace();
        let name = self.read_tag_name();

        let value = self.read_string()?;

        self.skip_whitespace();
        if self.peek() != Some(']') {
            return Err(self.error("Expected ']'"));
        }
        self.advance();

        Ok((name, value))
    }

    fn read_tag_name(&mut self) -> String {
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c.is_whitespace() || c == ']' {
                break;
            }
            name.push(c);
            self.advance();
        }
        name
    }

    /// Parses a line of moves played from `position`, with its variations,
    /// up to the `)` that ends a variation (`depth` > 0) or the game's
    /// result.
    fn parse_line(
        &mut self,
        game: &mut Game,
        mut position: ScidPosition,
        depth: u32,
    ) -> Result<LineEnd> {
        // The position before the last move, where its variations start.
        let mut before_last: Option<ScidPosition> = None;

        loop {
            let line_before = self.line;
            self.skip_whitespace();

            let Some(c) = self.peek() else {
                return if depth == 0 {
                    Ok(LineEnd::Missing { line: line_before })
                } else {
                    Err(self.error("Unterminated variation"))
                };
            };

            match c {
                ';' | '%' => {
                    self.skip_to_end_of_line();
                }
                '*' => {
                    self.advance();
                    let result = GameResult::None;
                    if depth > 0 {
                        self.warn(
                            game,
                            self.line,
                            PgnWarningKind::ResultInVariation { result },
                        );
                        continue;
                    }
                    return Ok(LineEnd::Result {
                        result,
                        line: self.line,
                    });
                }
                '{' => {
                    let (comment, nul_line) = self.read_brace_comment()?;
                    if let Some(line) = nul_line {
                        self.warn(game, line, PgnWarningKind::NulInComment);
                    }
                    game.append_comment(&comment);
                }
                '$' => {
                    let line = self.line;
                    self.advance();
                    let nag = self.read_nag()?;
                    self.add_nag(game, line, nag);
                }
                '(' => {
                    self.advance();
                    let start = before_last
                        .clone()
                        .ok_or_else(|| self.error("Variation before any move"))?;
                    if let Some(error) = game.variation_limit(depth + 1) {
                        return Err(self.error(&error.to_string()));
                    }
                    let parent = game.current_move;
                    game.add_variation()?;
                    self.parse_line(game, start, depth + 1)?;
                    game.current_move = parent;
                }
                ')' if depth == 0 => {
                    return Err(self.error("Unexpected ')'"));
                }
                ')' => {
                    self.advance();
                    return Ok(LineEnd::Variation);
                }
                // The next game's tags: this game has no result.
                '[' if depth == 0 && self.at_tag_line() => {
                    return Ok(LineEnd::Missing { line: line_before });
                }
                '[' => {
                    return Err(self.error("Unexpected '['"));
                }
                // A stray closing brace or bracket. SCID warns about them
                // too. Text after it is read on its own.
                '}' | ']' => {
                    let line = self.line;
                    self.advance();
                    let text = c.to_string();
                    self.warn(game, line, PgnWarningKind::UnknownText { text });
                }
                _ => {
                    let line = self.line;
                    let token = self.read_token();

                    match classify_token(&token) {
                        // SCID ends the game at a result inside a variation,
                        // and reads the rest of the moves as text before the
                        // next game. Skipping it keeps the whole game.
                        MoveToken::Result(result) if depth > 0 => {
                            self.warn(game, line, PgnWarningKind::ResultInVariation { result });
                        }
                        MoveToken::Result(result) => {
                            return Ok(LineEnd::Result { result, line });
                        }
                        MoveToken::Ignored => {}
                        MoveToken::Unknown(text) => {
                            self.warn(game, line, PgnWarningKind::UnknownText { text });
                        }
                        MoveToken::Nags(nags) => {
                            for nag in nags {
                                self.add_nag(game, line, nag);
                            }
                        }
                        MoveToken::Move { text, suffix } => {
                            let invalid = |source: MoveError| Error::PgnMove {
                                line,
                                san: strip_move_number(&token).to_string(),
                                source,
                            };
                            let parsed = parse_move(&text, &position).map_err(invalid)?;
                            if let Some(kind) = parsed.warning {
                                self.warn(game, line, kind);
                            }
                            before_last = Some(position.clone());
                            let played =
                                position.play(parsed.mv).map_err(|e| invalid(Box::new(e)))?;
                            game.append_move(parsed.mv, played.to_string(), depth == 0);

                            let (nags, rest) = parse_symbols(&suffix);
                            for nag in nags {
                                self.add_nag(game, line, nag);
                            }
                            if !rest.is_empty() {
                                let text = rest.to_string();
                                self.warn(game, line, PgnWarningKind::UnknownText { text });
                            }
                        }
                    }
                }
            }
        }
    }

    fn skip_comment(&mut self) {
        match self.peek() {
            Some('{') => {
                self.advance();
                while let Some(c) = self.peek() {
                    self.advance();
                    if c == '}' {
                        break;
                    }
                }
            }
            Some(';') => {
                self.skip_to_end_of_line();
            }
            _ => {}
        }
    }

    /// Reads a brace comment. The comment ends at a NUL, as in SCID,
    /// and the text after it is dropped. Returns the comment and the
    /// line of the first NUL in it, if there is one, so the caller can
    /// record the warning where it belongs in the game's line order.
    fn read_brace_comment(&mut self) -> Result<(String, Option<u32>)> {
        if self.peek() != Some('{') {
            return Err(self.error("Expected '{'"));
        }
        self.advance();

        let mut comment = String::new();
        let mut nul_line = None;
        while let Some(c) = self.advance() {
            if c == '}' {
                // Like SCID, line breaks and indentation in a comment
                // aren't kept.
                return Ok((single_space(comment_up_to_nul(&comment)), nul_line));
            }
            if c == '\0' && nul_line.is_none() {
                // The warning names the line the NUL is on, not the line
                // the comment ends on, so the damaged input can be found.
                nul_line = Some(self.line);
            }
            comment.push(c);
        }

        Err(self.error("Unterminated comment"))
    }

    fn read_nag(&mut self) -> Result<u8> {
        let mut num = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                num.push(c);
                self.advance();
            } else {
                break;
            }
        }
        num.parse().map_err(|_| self.error("Invalid NAG"))
    }

    fn read_token(&mut self) -> String {
        let mut token = String::new();
        while let Some(c) = self.peek() {
            // A comment, NAG, or `*` may follow a move without a space.
            if c.is_whitespace() || matches!(c, '(' | ')' | '{' | '}' | '[' | ']' | ';' | '$' | '*')
            {
                break;
            }
            token.push(c);
            self.advance();
        }
        token
    }
}

impl Iterator for PgnParser<'_> {
    type Item = Result<Game>;

    /// Parses the next game, which starts at its first tag line. Text before
    /// it is the comment before its first move. An error is wrapped in
    /// [`Error::PgnGame`], which gives the game's number and first tag line.
    /// An error reading the input is [`Error::Io`], and ends the games.
    fn next(&mut self) -> Option<Result<Game>> {
        if self.read_failed {
            return None;
        }
        self.start_game();
        let result = self.next_game();
        match self.take_read_error() {
            Some(err) => Some(Err(err)),
            None => result,
        }
    }
}

impl PgnParser<'_> {
    /// Parses the next game, as [`Iterator::next`] does, but reports no
    /// error reading the input.
    fn next_game(&mut self) -> Option<Result<Game>> {
        let start = self.pos;
        let (text, nul_line) = self.read_pre_game_text()?;

        let line = self.line;
        self.game_line = line;
        match self.read_game(&text, nul_line) {
            Ok(mut game) => {
                self.warn_not_utf8(&mut game, start);
                Some(Ok(game))
            }
            Err(source) => {
                // How the failed header ends decides whether the tag lines
                // after it are the failed game's or the next game's. It is
                // recorded when the tag fails to read (see `failed_header`),
                // not matched from the error's message.
                self.skip_to_next_game(self.failed_header);
                Some(Err(Error::PgnGame {
                    number: self.games,
                    line,
                    source: Box::new(source),
                }))
            }
        }
    }
}

/// The character a byte stands for in Windows-1252. The five bytes it leaves
/// undefined stand for the C1 control characters with the same numbers, as in
/// the WHATWG Encoding Standard.
pub(crate) fn windows_1252_char(byte: u8) -> char {
    const BYTES_80_TO_9F: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    match byte {
        0x80..=0x9F => BYTES_80_TO_9F[usize::from(byte - 0x80)],
        // The rest are the same as in Latin-1.
        _ => char::from(byte),
    }
}

/// The tag names the PGN standard defines for every game — the Seven Tag
/// Roster — plus the tags this parser reads structurally: a line starting
/// with one of these names is recognizable as a tag, however its value
/// reads, so a malformed first tag with one of them doesn't end a failed
/// header.
const STANDARD_TAG_NAMES: [&str; 10] = [
    "Event", "Site", "Date", "Round", "White", "Black", "Result", "FEN", "SetUp", "Variant",
];

/// Whether `name` is one of the PGN standard's tag names.
fn is_standard_tag_name(name: &str) -> bool {
    STANDARD_TAG_NAMES.contains(&name)
}

/// Sets the game's field for a tag, or adds it as an ordinary tag, as SCID's
/// `ExtractPgnTag` does. Returns a warning for a rating that is too large,
/// and for an ordinary tag with a new name once the game has tags of
/// [`MAX_TAGS`] names, which is dropped. SCID crashes at such a tag.
fn apply_tag(game: &mut Game, name: &str, value: String) -> Option<PgnWarningKind> {
    match name {
        "Event" => game.event = value,
        "Site" => game.site = value,
        "Date" => game.date = Date::from_string(&value),
        "Round" => game.round = value,
        "White" | "Black" => {
            let side = if name == "White" {
                Color::White
            } else {
                Color::Black
            };
            let mut player = tidy_player_name(&value);
            let rating = split_name_rating(&player).map(|(rest, digits)| {
                (rest.trim_end_matches([' ', '\t']).len(), digits.to_string())
            });
            if let Some((len, _)) = rating {
                player.truncate(len);
            }
            // Tidying can add a space after each comma, so the name is
            // checked again against the limit every tag is read with.
            if player.len() > MAX_TAG_VALUE_LEN {
                return Some(PgnWarningKind::LongTagValue {
                    name: name.to_string(),
                    length: player.len(),
                });
            }
            match side {
                Color::White => game.white = player,
                Color::Black => game.black = player,
            }
            // Like SCID, a rating in the name replaces any rating already
            // read, and is an Elo rating.
            return rating.and_then(|(_, digits)| {
                let (elo, kind) = rating_mut(game, side);
                *kind = RatingType::Elo;
                set_rating(elo, name, &digits)
            });
        }
        "Result" => game.result = parse_result(&value),
        "ECO" => game.eco = Some(value),
        "EventDate" => game.event_date = Some(Date::from_string(&value)),
        _ => {
            if let Some((side, rating_type)) = rating_tag(name) {
                let (elo, kind) = rating_mut(game, side);
                // Like SCID, the first rating tag with a rating sets the
                // player's rating. A later one is an ordinary tag.
                if elo.is_none() {
                    *kind = rating_type;
                    return set_rating(elo, name, &value);
                }
            }
            if game.tags.len() >= MAX_TAGS && game.find_tag(name).is_none() {
                return Some(PgnWarningKind::TooManyTags {
                    name: name.to_string(),
                });
            }
            game.add_tag(name, &value);
        }
    }
    None
}

/// `name` tidied as SCID's `standardPlayerName` tidies a player's name: no
/// spaces at the start, one space after each comma that something follows,
/// and no spaces or tabs at the end. Other characters, including other
/// spaces, are kept.
fn tidy_player_name(name: &str) -> String {
    let mut tidy = String::with_capacity(name.len() + 1);
    let mut after_comma = false;
    for c in name.chars() {
        match c {
            ',' => {
                tidy.push(',');
                after_comma = true;
            }
            ' ' if after_comma || tidy.is_empty() => {}
            _ => {
                if after_comma {
                    tidy.push(' ');
                    after_comma = false;
                }
                tidy.push(c);
            }
        }
    }
    tidy.truncate(tidy.trim_end_matches([' ', '\t']).len());
    tidy
}

/// Splits a rating such as ` (2850)` from the end of a player's name, as
/// SCID reads it: a space, `(`, four ASCII digits, and `)`, after at least
/// one other character. Returns the name before the space, and the digits.
fn split_name_rating(name: &str) -> Option<(&str, &str)> {
    let bytes = name.as_bytes();
    let n = bytes.len();
    let is_rating = n > 7
        && bytes[n - 7..n - 5] == *b" ("
        && bytes[n - 5..n - 1].iter().all(u8::is_ascii_digit)
        && bytes[n - 1] == b')';
    // The bytes checked are ASCII, so the slices are on character
    // boundaries.
    is_rating.then(|| (&name[..n - 7], &name[n - 5..n - 1]))
}

/// The side and kind of a rating tag, such as `WhiteUSCF`, as SCID reads
/// them: `White` or `Black` followed by a [`RatingType`]'s exact name.
pub(crate) fn rating_tag(name: &str) -> Option<(Color, RatingType)> {
    let (side, kind) = if let Some(kind) = name.strip_prefix("White") {
        (Color::White, kind)
    } else {
        (Color::Black, name.strip_prefix("Black")?)
    };
    Some((side, RatingType::from_name(kind)?))
}

/// The rating and its kind of `side` in `game`.
fn rating_mut(game: &mut Game, side: Color) -> (&mut Option<u16>, &mut RatingType) {
    match side {
        Color::White => (&mut game.white_elo, &mut game.white_rating_type),
        Color::Black => (&mut game.black_elo, &mut game.black_rating_type),
    }
}

/// Sets `elo` to the rating written as `text` in tag `tag`. A rating of 0, or
/// with no digits, leaves no rating. One above [`MAX_ELO`] is set to
/// [`MAX_ELO`], with a warning.
fn set_rating(elo: &mut Option<u16>, tag: &str, text: &str) -> Option<PgnWarningKind> {
    let rating = rating_value(text);
    *elo = u16::try_from(rating.min(u32::from(MAX_ELO)))
        .ok()
        .filter(|&rating| rating != 0);
    (rating > u32::from(MAX_ELO)).then(|| PgnWarningKind::RatingTooLarge {
        tag: tag.to_string(),
        rating: text.to_string(),
    })
}

/// Reads a rating as SCID's `strGetUnsigned` does: after any whitespace and
/// a `+`, the digits up to the first other character. Returns 0 if there are
/// none. A value too large for a `u32` gives `u32::MAX`.
///
/// A negative value gives 0. SCID's `strtoul` reads one as a number above
/// 4 billion instead, which SCID stores as 4,000.
fn rating_value(text: &str) -> u32 {
    let text = text.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']);
    if text.starts_with('-') {
        return 0;
    }
    text.strip_prefix('+')
        .unwrap_or(text)
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0u32, |n, digit| {
            n.saturating_mul(10).saturating_add(u32::from(digit - b'0'))
        })
}

/// Whether a `Variant` tag names standard chess. Lichess uses
/// "From Position" for standard chess from a FEN.
fn is_standard_chess(variant: &str) -> bool {
    matches!(
        variant.trim().to_ascii_lowercase().as_str(),
        "" | "standard" | "chess" | "normal" | "from position"
    )
}

/// The castling rights on `rooks`, the rooks' squares, in FEN notation.
fn castling_rights_text(rooks: Bitboard) -> String {
    let letter = |square: Square| match square {
        Square::H1 => 'K',
        Square::A1 => 'Q',
        Square::H8 => 'k',
        Square::A8 => 'q',
        _ if square.rank() == Rank::First => square.file().upper_char(),
        _ => square.file().char(),
    };
    let order = [Square::H1, Square::A1, Square::H8, Square::A8];
    order
        .into_iter()
        .filter(|&square| rooks.contains(square))
        .chain(rooks.into_iter().filter(|square| !order.contains(square)))
        .map(letter)
        .collect()
}

/// `text` with each run of whitespace replaced by one space, and none at
/// either end, as SCID's `strSingleSpace` gives. Whitespace is what C's
/// `isspace` matches, so other whitespace, such as a no-break space, is
/// kept.
fn single_space(text: &str) -> String {
    text.split([' ', '\t', '\n', '\x0b', '\x0c', '\r'])
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A result after the moves. SCID also accepts `:` for `-`, and `1/2` for a
/// draw.
fn parse_result_token(token: &str) -> Option<GameResult> {
    match token {
        "1-0" | "1:0" => Some(GameResult::White),
        "0-1" | "0:1" => Some(GameResult::Black),
        "1/2-1/2" | "1/2:1/2" | "1/2" | "½-½" => Some(GameResult::Draw),
        "*" => Some(GameResult::None),
        _ => None,
    }
}

/// Removes a move number such as `12.` or `12...` from the start of a token.
fn strip_move_number(token: &str) -> &str {
    let rest = token.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() < token.len() && rest.starts_with('.') {
        rest.trim_start_matches('.')
    } else {
        token
    }
}

/// SCID reads `--`, `Z0`, and `null` as a null move.
fn is_null_move(token: &str) -> bool {
    matches!(token, "--" | "Z0" | "null")
}

/// SCID ignores an en passant marker after a move, or on its own.
fn is_en_passant_marker(token: &str) -> bool {
    matches!(token, "ep" | "e.p." | "e.p")
}

/// Removes an en passant marker written directly after a move's
/// destination, as in `exd6ep`.
fn remove_en_passant_marker(token: &str) -> String {
    for marker in ["e.p.", "e.p", "ep"] {
        let found = token
            .match_indices(marker)
            .find(|&(i, _)| token[..i].ends_with(|c: char| c.is_ascii_digit()));
        if let Some((i, _)) = found {
            return format!("{}{}", &token[..i], &token[i + marker.len()..]);
        }
    }
    token.to_string()
}

/// Classifies a token in the moves.
fn classify_token(token: &str) -> MoveToken {
    let token = strip_move_number(token);
    if token.is_empty() || token.chars().all(|c| c == '.') || is_en_passant_marker(token) {
        return MoveToken::Ignored;
    }
    if let Some(result) = parse_result_token(token) {
        return MoveToken::Result(result);
    }
    // Before null moves, since `--+` is a symbol.
    if let Some(nags) = symbols_token(token) {
        return if nags.is_empty() {
            // Only check or mate signs.
            MoveToken::Ignored
        } else {
            MoveToken::Nags(nags)
        };
    }
    // A null move may have symbols attached, as in `Z0!`, but a word such as
    // `nullify` isn't a null move.
    if let Some(null) = ["--", "Z0", "null"].into_iter().find(|&n| {
        token
            .strip_prefix(n)
            .is_some_and(|rest| rest.is_empty() || starts_with_symbol(rest))
    }) {
        return MoveToken::Move {
            text: null.to_string(),
            suffix: token[null.len()..].to_string(),
        };
    }
    // A move number without a dot. `00` and `000` are castling.
    if token.bytes().all(|b| b.is_ascii_digit()) && !matches!(token, "00" | "000") {
        return MoveToken::Ignored;
    }
    // A single letter, such as a piece letter on its own, isn't a move.
    if token.len() < 2 || !token.starts_with(|c: char| "abcdefghKQRBNPOo0".contains(c)) {
        return MoveToken::Unknown(token.to_string());
    }
    let token = remove_en_passant_marker(token);
    let (text, suffix) = split_suffix(&token);
    MoveToken::Move {
        text: text.to_string(),
        suffix: suffix.to_string(),
    }
}

/// Whether `text` starts with an annotation symbol, a check sign, or a
/// mate sign.
fn starts_with_symbol(text: &str) -> bool {
    text.starts_with(['!', '?', '+', '#', '=', '-', '~'])
}

/// Splits a move from the annotation symbols written directly after it,
/// as in `e4!?`, `Nf3=`, `e4-+`, or `e4--+`.
fn split_suffix(token: &str) -> (&str, &str) {
    let bytes = token.as_bytes();
    let end = (0..bytes.len())
        .find(|&i| {
            let next = bytes.get(i + 1).copied();
            let in_move = match bytes[i] {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b':' => true,
                // `-` separates squares, as in `e2-e4` or `O-O`, and SCID
                // ignores one at the end of a move. Otherwise it starts a
                // symbol, as in `-+`, `-/+`, `--+`, or `->`.
                b'-' => next.is_none_or(|b| b.is_ascii_alphanumeric()),
                // `=` marks a promotion, as in `e8=Q`, but is also a symbol.
                b'=' => next.is_some_and(is_promotion_letter),
                _ => false,
            };
            !in_move
        })
        .unwrap_or(bytes.len());
    // `end` is at an ASCII byte or the end, so it is a char boundary.
    token.split_at(end)
}

fn is_promotion_letter(b: u8) -> bool {
    matches!(b, b'Q' | b'R' | b'B' | b'N' | b'q' | b'r' | b'b' | b'n')
}

/// SCID's annotation symbols and their NAGs, from `game_parseNag` in
/// `scid-cpp/scid/game.cpp`. `--` is a null move and `o-o` is castling, so
/// SCID's symbols for those aren't included.
const SYMBOL_NAGS: [(&str, u8); 22] = [
    ("!", 1),
    ("?", 2),
    ("!!", 3),
    ("??", 4),
    ("!?", 5),
    ("?!", 6),
    ("=", 10),
    ("~", 13),
    ("+=", 14),
    ("+/=", 14),
    ("=+", 15),
    ("=/+", 15),
    ("+/-", 16),
    ("-/+", 17),
    ("+-", 18),
    ("-+", 19),
    ("+--", 20),
    ("--+", 21),
    ("+>", 40),
    ("->", 41),
    ("=/&", 44),
    ("~=", 44),
];

/// Reads annotation symbols, check signs, and mate signs from the start of
/// `text`. Returns the symbols' NAGs and the text after the last one read.
/// Each symbol is the longest one that matches.
fn parse_symbols(mut text: &str) -> (Vec<u8>, &str) {
    let mut nags = Vec::new();
    loop {
        let symbol = SYMBOL_NAGS
            .iter()
            .filter(|(symbol, _)| text.starts_with(symbol))
            .max_by_key(|(symbol, _)| symbol.len());
        if let Some(&(symbol, nag)) = symbol {
            nags.push(nag);
            text = &text[symbol.len()..];
        } else if let Some(rest) = text.strip_prefix(['+', '#']) {
            text = rest;
        } else {
            return (nags, text);
        }
    }
}

/// The NAGs of a token made only of annotation symbols, check signs, and
/// mate signs, or of SCID's letter symbols `N` (novelty), `D` (diagram),
/// and `R` (various moves).
fn symbols_token(token: &str) -> Option<Vec<u8>> {
    match token {
        "N" => return Some(vec![146]),
        "D" => return Some(vec![201]),
        "R" => return Some(vec![144]),
        _ => {}
    }
    match parse_symbols(token) {
        (nags, "") => Some(nags),
        _ => None,
    }
}

/// The castling side of a castling token, written with `O`, `o`, or `0`,
/// with or without dashes.
fn castling_side(text: &str) -> Option<std::result::Result<CastlingSide, MoveError>> {
    if !text.starts_with(['O', 'o', '0']) || !text.chars().all(|c| "Oo0-".contains(c)) {
        return None;
    }
    Some(match text.chars().filter(|&c| c != '-').count() {
        2 => Ok(CastlingSide::KingSide),
        3 => Ok(CastlingSide::QueenSide),
        _ => Err(SanError::IllegalSan.into()),
    })
}

/// Parses a move in SAN, or in one of the other notations SCID reads.
///
/// Besides standard SAN this accepts:
///
/// - castling written with `0` or `o`, or without dashes (`0-0`, `OO`, `000`)
/// - castling after the king or rook has moved and returned, with a warning
/// - `O-O` when only queenside castling is legal, as `O-O-O`, with a warning
/// - a king moving two squares as castling (`Kg1`)
/// - coordinates (`e2e4`, `g1f3`, `e1g1`, `a7a8q`)
/// - a pawn move with a `P` (`Pe4`)
/// - `:` for a capture, and `-` between squares (`e:d5`, `Ng1-f3`)
/// - a missing or extra capture `x` when that leaves only one legal move
/// - a pawn capture without a rank when only one capture fits (`ed`, `ab=Q`)
/// - a promotion without `=` or with a lowercase piece (`a8Q`, `a8q`), or
///   without a piece, as a queen (`a8`)
/// - SCID's null moves
fn parse_move(text: &str, position: &ScidPosition) -> std::result::Result<ParsedMove, MoveError> {
    let chess = position.chess();
    if is_null_move(text) {
        return Ok(GameMove::Null.into());
    }
    if let Some(side) = castling_side(text) {
        return parse_castling(text, side?, position);
    }

    let text = match text.strip_prefix('P') {
        Some(rest) if rest.starts_with(|c: char| ('a'..='h').contains(&c)) => rest,
        _ => text,
    };
    let text: String = text
        .chars()
        .filter(|&c| c != '-')
        .map(|c| if c == ':' { 'x' } else { c })
        .collect();

    if let Some(m) = coordinate_move(&text, chess) {
        return Ok(m?.into());
    }
    if let Some(m) = pawn_capture_without_rank(&text, chess) {
        return Ok(m?.into());
    }

    let text = normalize_promotion(&text);
    let mut san = San::from_ascii(text.as_bytes())?;
    // SCID promotes to a queen when no piece is given.
    if let San::Normal {
        role: Role::Pawn,
        to,
        promotion: promotion @ None,
        ..
    } = &mut san
    {
        if matches!(to.rank(), Rank::First | Rank::Eighth) {
            *promotion = Some(Role::Queen);
        }
    }
    match san.to_move(chess) {
        Ok(m) => Ok(m.into()),
        Err(SanError::IllegalSan) => alternative_move(&san, chess)
            .map(ParsedMove::from)
            .ok_or_else(|| SanError::IllegalSan.into()),
        Err(e) => Err(e.into()),
    }
}

/// Castling on `side`, falling back as SCID does: `O-O` is played as
/// `O-O-O` if only queenside castling is legal, and castling without the
/// castling right is played if it would otherwise be legal.
fn parse_castling(
    text: &str,
    side: CastlingSide,
    position: &ScidPosition,
) -> std::result::Result<ParsedMove, MoveError> {
    let castle = |side| San::Castle(side).to_move(position.chess()).ok();
    if let Some(m) = castle(side) {
        return Ok(m.into());
    }
    let text = text.to_string();
    let (mv, warning) = if let Some(m) =
        castle(CastlingSide::QueenSide).filter(|_| side == CastlingSide::KingSide)
    {
        (m, PgnWarningKind::KingsideReadAsQueenside { text })
    } else if let Some(m) = position.castle_without_right(side) {
        (m, PgnWarningKind::CastlingWithoutRight { text })
    } else {
        return Err(SanError::IllegalSan.into());
    };
    Ok(ParsedMove {
        mv: GameMove::Move(mv),
        warning: Some(warning),
    })
}

/// A move in coordinates, such as `e2e4`, `g1f3`, `e1g1`, `exd5` written as
/// `e4xd5`, or `a7a8q`. Returns `None` if `text` isn't in coordinates.
fn coordinate_move(text: &str, chess: &Chess) -> Option<std::result::Result<Move, MoveError>> {
    let text = text.replace('x', "");
    let bytes = text.as_bytes();
    let (squares, promotion) = match bytes {
        [squares @ .., b'=', piece] | [squares @ .., piece] if is_promotion_letter(*piece) => {
            (squares, Some(*piece))
        }
        squares => (squares, None),
    };
    let [from_file, from_rank, to_file, to_rank] = squares else {
        return None;
    };
    let square = |file: u8, rank: u8| {
        Some(Square::from_coords(
            File::from_char(char::from(file))?,
            Rank::from_char(char::from(rank))?,
        ))
    };
    let from = square(*from_file, *from_rank)?;
    let to = square(*to_file, *to_rank)?;
    let promotion = match promotion {
        Some(piece) => Some(Role::from_char(char::from(piece.to_ascii_lowercase()))?),
        None => None,
    };
    let uci = UciMove::Normal {
        from,
        to,
        promotion,
    };
    Some(uci.to_move(chess).map_err(Into::into))
}

/// A pawn capture without the destination's rank, such as `ed`, `exd`, or
/// `ab=Q`. SCID picks the lowest rank when more than one capture fits; this
/// crate rejects that as ambiguous. Returns `None` if `text` isn't in this
/// form.
fn pawn_capture_without_rank(
    text: &str,
    chess: &Chess,
) -> Option<std::result::Result<Move, MoveError>> {
    let bytes = text.as_bytes();
    // `ab` is a capture on the b-file, not a promotion to a bishop.
    let (files, promotion) = match bytes {
        [_, _] | [_, b'x', _] => (bytes, None),
        [files @ .., b'=', piece] | [files @ .., piece] if is_promotion_letter(*piece) => {
            (files, Some(*piece))
        }
        _ => return None,
    };
    let ([from, to] | [from, b'x', to]) = files else {
        return None;
    };
    let from = File::from_char(char::from(*from))?;
    let to = File::from_char(char::from(*to))?;
    let promotion = match promotion {
        Some(piece) => Some(Role::from_char(char::from(piece.to_ascii_lowercase()))?),
        None => None,
    };
    let candidates: Vec<Move> = chess
        .legal_moves()
        .into_iter()
        .filter(|m| {
            m.role() == Role::Pawn
                && m.is_capture()
                && m.from().map(Square::file) == Some(from)
                && m.to().file() == to
                // SCID promotes to a queen when no piece is given.
                && m.promotion().is_none_or(|role| role == promotion.unwrap_or(Role::Queen))
                && (promotion.is_none() || m.promotion().is_some())
        })
        .collect();
    Some(match candidates[..] {
        [m] => Ok(m),
        [] => Err(SanError::IllegalSan.into()),
        _ => Err(SanError::AmbiguousSan.into()),
    })
}

/// Writes a pawn's promotion as SAN does, as in `a8=Q`: SCID also accepts
/// it without `=` and with a lowercase piece.
fn normalize_promotion(text: &str) -> String {
    let is_pawn_move = text.starts_with(|c: char| ('a'..='h').contains(&c));
    match text.as_bytes() {
        [square @ .., rank @ (b'1' | b'8'), b'=', piece]
        | [square @ .., rank @ (b'1' | b'8'), piece]
            if is_pawn_move && is_promotion_letter(*piece) =>
        {
            let square = &text[..square.len()];
            let rank = char::from(*rank);
            let piece = char::from(piece.to_ascii_uppercase());
            format!("{square}{rank}={piece}")
        }
        _ => text.to_string(),
    }
}

/// Another reading of a SAN move that isn't legal as written: SCID ignores
/// the capture sign, and reads a king moving two squares from its original
/// square as castling.
fn alternative_move(san: &San, chess: &Chess) -> Option<Move> {
    let San::Normal {
        role,
        file,
        rank,
        capture,
        to,
        promotion,
    } = *san
    else {
        return None;
    };
    let other_capture = San::Normal {
        role,
        file,
        rank,
        capture: !capture,
        to,
        promotion,
    };
    if let Ok(m) = other_capture.to_move(chess) {
        return Some(m);
    }
    if role != Role::King {
        return None;
    }
    let home = Square::from_coords(File::E, chess.turn().backrank());
    let from_home = chess.board().king_of(chess.turn()) == Some(home)
        && file.is_none_or(|f| f == File::E)
        && rank.is_none_or(|r| r == home.rank());
    let side = match to {
        _ if !from_home || to.rank() != home.rank() => return None,
        _ if to.file() == File::G => CastlingSide::KingSide,
        _ if to.file() == File::C => CastlingSide::QueenSide,
        _ => return None,
    };
    San::Castle(side).to_move(chess).ok()
}

fn parse_result(s: &str) -> GameResult {
    match s.trim() {
        "1-0" => GameResult::White,
        "0-1" => GameResult::Black,
        "1/2-1/2" | "½-½" => GameResult::Draw,
        _ => GameResult::None,
    }
}

/// Parses every game in `pgn`.
///
/// # Errors
///
/// Returns [`Error::PgnGame`] for the first game that fails to parse. To
/// skip failed games and continue, iterate over a [`PgnParser`] instead.
///
/// # Examples
///
/// ```
/// use scidtopgn::{parse_pgn, GameResult};
///
/// let games = parse_pgn(
///     "[White \"Anand\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n\n\
///      [White \"Kramnik\"]\n\n1. d4 *\n",
/// )?;
/// assert_eq!(games.len(), 2);
/// assert_eq!(games[0].white, "Anand");
/// assert_eq!(games[0].result, GameResult::White);
/// assert_eq!(games[1].white, "Kramnik");
/// # Ok::<(), scidtopgn::Error>(())
/// ```
pub fn parse_pgn(pgn: &str) -> Result<Vec<Game>> {
    PgnParser::new(pgn).collect()
}

/// Parses the first game in `pgn`, as [`PgnParser::parse_game`] does. Text
/// before the game's tags, or a game without tags, is read as moves.
///
/// # Errors
///
/// The same as [`PgnParser::parse_game`]. The error isn't wrapped in
/// [`Error::PgnGame`].
///
/// # Examples
///
/// ```
/// use scidtopgn::parse_single_game;
///
/// let game = parse_single_game("1. e4 e5 2. Nf3 {The main line} Nc6 *")?;
/// let moves: Vec<_> = game
///     .moves
///     .iter()
///     .filter(|node| node.move_data.is_some())
///     .map(|node| node.san.as_str())
///     .collect();
/// assert_eq!(moves, ["e4", "e5", "Nf3", "Nc6"]);
/// assert!(game.warnings.is_empty());
/// # Ok::<(), scidtopgn::Error>(())
/// ```
pub fn parse_single_game(pgn: &str) -> Result<Game> {
    let mut parser = PgnParser::new(pgn);
    parser.parse_game()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_game() {
        let pgn = r#"[Event "Test"]
[Site "Test Site"]
[Date "2024.01.01"]
[Round "1"]
[White "Player1"]
[Black "Player2"]
[Result "1-0"]

1. e4 e5 2. Nf3 Nc6 1-0
"#;

        let game = parse_single_game(pgn).unwrap();
        assert_eq!(game.event, "Test");
        assert_eq!(game.white, "Player1");
        assert_eq!(game.black, "Player2");
        assert_eq!(game.result, GameResult::White);
        assert_eq!(game.num_half_moves, 4);
    }

    #[test]
    fn test_parse_result() {
        assert_eq!(parse_result("1-0"), GameResult::White);
        assert_eq!(parse_result("0-1"), GameResult::Black);
        assert_eq!(parse_result("1/2-1/2"), GameResult::Draw);
        assert_eq!(parse_result("*"), GameResult::None);
    }

    fn position(fen: &str) -> ScidPosition {
        ScidPosition::from_setup_position(crate::position::chess_from_fen(fen).unwrap()).unwrap()
    }

    /// The SAN of `text` read in `position`, and its warning, if any.
    fn read(text: &str, position: &ScidPosition) -> (String, Option<PgnWarningKind>) {
        let parsed = parse_move(text, position).unwrap_or_else(|e| panic!("{text}: {e}"));
        // A castle without the castling right isn't legal in `position`
        // itself, so play it to get its SAN.
        let mut position = position.clone();
        let san = position.play(parsed.mv).unwrap().san.to_string();
        (san, parsed.warning)
    }

    fn san(text: &str, position: &ScidPosition) -> String {
        let (san, warning) = read(text, position);
        assert_eq!(warning, None, "{text}");
        san
    }

    #[test]
    fn test_promotion_notations() {
        let pos = position("1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
        for (token, expected) in [
            ("a8Q", "a8=Q"),
            ("axb8N", "axb8=N"),
            ("a8=R", "a8=R"),
            ("a8q", "a8=Q"),
            ("a8=n", "a8=N"),
            ("a8b", "a8=B"),
            ("a8", "a8=Q"),
            ("axb8", "axb8=Q"),
            ("a7a8q", "a8=Q"),
            ("a7a8b", "a8=B"),
            ("a7b8=N", "axb8=N"),
            ("ab=Q", "axb8=Q"),
            ("abQ", "axb8=Q"),
            ("abn", "axb8=N"),
            ("ab", "axb8=Q"),
            ("axb", "axb8=Q"),
        ] {
            assert_eq!(san(token, &pos), expected, "{token}");
        }
        // SCID requires the piece in coordinates too.
        assert!(parse_move("a7a8", &pos).is_err());
    }

    #[test]
    fn test_pawn_capture_without_rank() {
        let pos = position("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1");
        assert_eq!(san("ed", &pos), "exd5");
        assert_eq!(san("exd", &pos), "exd5");
        assert_eq!(san("e:d", &pos), "exd5");
        assert!(parse_move("ef", &pos).is_err());
        // En passant.
        let pos = position("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2");
        assert_eq!(san("ed", &pos), "exd6");
        // Two captures fit. SCID would play exd4.
        let pos = position("4k3/8/3n4/4P3/3n4/4P3/8/4K3 w - - 0 1");
        let err = parse_move("ed", &pos).unwrap_err();
        assert_eq!(err.to_string(), SanError::AmbiguousSan.to_string());
    }

    #[test]
    fn test_coordinates_and_separators() {
        let pos = ScidPosition::standard();
        assert_eq!(san("e2e4", &pos), "e4");
        assert_eq!(san("g1f3", &pos), "Nf3");
        assert_eq!(san("e2-e4", &pos), "e4");
        assert_eq!(san("Ng1-f3", &pos), "Nf3");
        assert_eq!(san("Ng1f3", &pos), "Nf3");
        assert!(parse_move("e2e5", &pos).is_err());
        let pos = position("4k3/8/8/3p4/4P3/5N2/8/4K3 w - - 0 1");
        assert_eq!(san("e:d5", &pos), "exd5");
        assert_eq!(san("e4xd5", &pos), "exd5");
        assert_eq!(san("e4:d5", &pos), "exd5");
    }

    #[test]
    fn test_castling_notations() {
        let pos = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        for (token, expected) in [
            ("O-O", "O-O"),
            ("0-0", "O-O"),
            ("o-o", "O-O"),
            ("OO", "O-O"),
            ("00", "O-O"),
            ("O-O-O", "O-O-O"),
            ("0-0-0", "O-O-O"),
            ("OOO", "O-O-O"),
            ("000", "O-O-O"),
            ("Kg1", "O-O"),
            ("Kc1", "O-O-O"),
            ("Ke1g1", "O-O"),
            ("e1g1", "O-O"),
            ("e1c1", "O-O-O"),
        ] {
            assert_eq!(san(token, &pos), expected, "{token}");
        }
        assert!(parse_move("O", &pos).is_err());
        assert!(parse_move("O-O-O-O", &pos).is_err());
    }

    #[test]
    fn test_castling_without_the_castling_right() {
        let pos = position("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
        for (token, expected) in [("O-O", "O-O"), ("0-0-0", "O-O-O")] {
            let (san, warning) = read(token, &pos);
            assert_eq!(san, expected);
            assert_eq!(
                warning,
                Some(PgnWarningKind::CastlingWithoutRight {
                    text: token.to_string()
                })
            );
        }
        // SCID plays only castling tokens without the castling right.
        assert!(parse_move("Kg1", &pos).is_err());
        assert!(parse_move("e1g1", &pos).is_err());
        // No rook.
        let pos = position("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
        assert!(parse_move("O-O", &pos).is_err());
        assert!(parse_move("O-O-O", &pos).is_err());
    }

    #[test]
    fn test_kingside_read_as_queenside() {
        let pos = position("r3k2r/8/8/8/8/8/8/R3K1NR w KQkq - 0 1");
        let (san, warning) = read("O-O", &pos);
        assert_eq!(san, "O-O-O");
        assert_eq!(
            warning,
            Some(PgnWarningKind::KingsideReadAsQueenside {
                text: "O-O".to_string()
            })
        );
        // SCID doesn't read `O-O-O` as `O-O`.
        let pos = position("r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1");
        assert!(parse_move("O-O-O", &pos).is_err());
    }

    #[test]
    fn test_classify_token() {
        let mv = |text: &str, suffix: &str| MoveToken::Move {
            text: text.to_string(),
            suffix: suffix.to_string(),
        };
        assert_eq!(classify_token("12."), MoveToken::Ignored);
        assert_eq!(classify_token("12"), MoveToken::Ignored);
        assert_eq!(classify_token("..."), MoveToken::Ignored);
        assert_eq!(classify_token("+"), MoveToken::Ignored);
        assert_eq!(classify_token("e.p."), MoveToken::Ignored);
        assert_eq!(classify_token("ep"), MoveToken::Ignored);
        assert_eq!(classify_token("12.e4"), mv("e4", ""));
        assert_eq!(classify_token("3...Nf6!?"), mv("Nf6", "!?"));
        assert_eq!(classify_token("00"), mv("00", ""));
        assert_eq!(classify_token("O-O-+"), mv("O-O", "-+"));
        assert_eq!(classify_token("e4=+"), mv("e4", "=+"));
        assert_eq!(classify_token("e8=Q+"), mv("e8=Q", "+"));
        assert_eq!(classify_token("Nf3="), mv("Nf3", "="));
        assert_eq!(classify_token("e2-e4"), mv("e2-e4", ""));
        assert_eq!(classify_token("e4-/+"), mv("e4", "-/+"));
        assert_eq!(classify_token("e4--+"), mv("e4", "--+"));
        assert_eq!(classify_token("e4->"), mv("e4", "->"));
        assert_eq!(classify_token("e4-"), mv("e4-", ""));
        assert_eq!(classify_token("O-O-O"), mv("O-O-O", ""));
        assert_eq!(classify_token("e4~"), mv("e4", "~"));
        assert_eq!(classify_token("exd6ep"), mv("exd6", ""));
        assert_eq!(classify_token("exd6e.p.+"), mv("exd6", "+"));
        assert_eq!(classify_token("--"), mv("--", ""));
        assert_eq!(classify_token("Z0!"), mv("Z0", "!"));
        assert_eq!(classify_token("null?"), mv("null", "?"));
        assert_eq!(classify_token("--+"), MoveToken::Nags(vec![21]));
        assert_eq!(classify_token("--!"), mv("--", "!"));
        for word in ["nullify", "Z0x", "--x"] {
            assert_eq!(
                classify_token(word),
                MoveToken::Unknown(word.to_string()),
                "{word}"
            );
        }
        assert_eq!(classify_token("1-0"), MoveToken::Result(GameResult::White));
        assert_eq!(classify_token("0:1"), MoveToken::Result(GameResult::Black));
        assert_eq!(classify_token("1/2"), MoveToken::Result(GameResult::Draw));
        assert_eq!(
            classify_token("1/2:1/2"),
            MoveToken::Result(GameResult::Draw)
        );
        assert_eq!(classify_token("N"), MoveToken::Nags(vec![146]));
        assert_eq!(classify_token("D"), MoveToken::Nags(vec![201]));
        assert_eq!(classify_token("R"), MoveToken::Nags(vec![144]));
        assert_eq!(classify_token("+-"), MoveToken::Nags(vec![18]));
        assert_eq!(classify_token("!!+-"), MoveToken::Nags(vec![3, 18]));
        for unknown in ["zz", "/\\", "Diagram", "B", "nf3", "-", "\u{b1}"] {
            assert_eq!(
                classify_token(unknown),
                MoveToken::Unknown(unknown.to_string()),
                "{unknown}"
            );
        }
    }

    /// The moves and each node's NAGs of a game with `movetext`.
    fn moves_and_nags(movetext: &str) -> (Vec<String>, Vec<Vec<u8>>) {
        let game = parse_single_game(&format!("[Event \"x\"]\n\n{movetext}\n")).unwrap();
        assert!(game.warnings.is_empty(), "{movetext}: {:?}", game.warnings);
        let sans = game.moves.iter().map(|node| node.san.clone()).collect();
        let nags = game.moves.iter().map(|node| node.nags.clone()).collect();
        (sans, nags)
    }

    #[test]
    fn test_every_symbol_matches_its_nag_attached_or_separate() {
        for (symbol, nag) in SYMBOL_NAGS {
            let expected = moves_and_nags(&format!("1. e4 ${nag} e5 2. Nf3 ${nag} *"));
            for movetext in [
                format!("1. e4{symbol} e5 2. Nf3{symbol} *"),
                format!("1. e4 {symbol} e5 2. Nf3 {symbol} *"),
            ] {
                assert_eq!(moves_and_nags(&movetext), expected, "{movetext}");
            }
        }
        for (symbol, nag) in [("N", 146), ("D", 201), ("R", 144)] {
            assert_eq!(
                moves_and_nags(&format!("1. e4 {symbol} e5 *")),
                moves_and_nags(&format!("1. e4 ${nag} e5 *")),
                "{symbol}"
            );
        }
    }

    #[test]
    fn test_parse_symbols() {
        assert_eq!(parse_symbols(""), (vec![], ""));
        assert_eq!(parse_symbols("!?"), (vec![5], ""));
        assert_eq!(parse_symbols("+!"), (vec![1], ""));
        assert_eq!(parse_symbols("#!"), (vec![1], ""));
        assert_eq!(parse_symbols("++"), (vec![], ""));
        assert_eq!(parse_symbols("+="), (vec![14], ""));
        assert_eq!(parse_symbols("+/-"), (vec![16], ""));
        assert_eq!(parse_symbols("+--"), (vec![20], ""));
        assert_eq!(parse_symbols("--+"), (vec![21], ""));
        assert_eq!(parse_symbols("!x"), (vec![1], "x"));
        for (symbol, nag) in SYMBOL_NAGS {
            assert_eq!(parse_symbols(symbol), (vec![nag], ""), "{symbol}");
        }
    }

    #[test]
    fn test_strip_move_number() {
        assert_eq!(strip_move_number("12."), "");
        assert_eq!(strip_move_number("12..."), "");
        assert_eq!(strip_move_number("12.e4"), "e4");
        assert_eq!(strip_move_number("3...Nf6"), "Nf6");
        assert_eq!(strip_move_number("0-0"), "0-0");
        assert_eq!(strip_move_number("e4"), "e4");
    }

    #[test]
    fn test_parse_move_normalization() {
        let pos = position("r3k2r/pppq1ppp/2n2n2/3pp3/1b1PP3/2N2N2/PPPQ1PPP/R3K2R w KQkq - 0 1");
        assert_eq!(san("O-O", &pos), "O-O");
        assert_eq!(san("Pa3", &pos), "a3");
        assert_eq!(san("Nxe5", &pos), "Nxe5");
        assert_eq!(san("Ne5", &pos), "Nxe5");
        assert_eq!(san("dxe5", &pos), "dxe5");
        assert_eq!(san("Nxg5", &pos), "Ng5");
        assert_eq!(san("Z0", &pos), "--");
        assert_eq!(san("null", &pos), "--");
        assert!(parse_move("Nd6", &pos).is_err());
        assert!(parse_move("Qe2e3", &pos).is_err());
        assert!(parse_move("Xe4", &pos).is_err());
    }

    #[test]
    fn test_castling_rights_text() {
        assert_eq!(
            castling_rights_text(Bitboard::from(Square::A8) | Square::H1 | Square::A1),
            "KQq"
        );
        assert_eq!(castling_rights_text(Bitboard::from(Square::B1)), "B");
    }

    #[test]
    fn test_warning_display() {
        let warning = PgnWarning {
            game: 3,
            line: 12,
            kind: PgnWarningKind::CastlingWithoutRight {
                text: "O-O".to_string(),
            },
        };
        assert_eq!(
            warning.to_string(),
            "PGN game 3, line 12: \"O-O\" castles without the castling right"
        );
    }

    #[test]
    fn test_windows_1252_char() {
        // ASCII and 0xA0-0xFF are the same as in Latin-1.
        for byte in (0x00..=0x7F).chain(0xA0..=0xFF) {
            assert_eq!(windows_1252_char(byte), char::from(byte), "{byte:#04x}");
        }
        for (byte, c) in [
            (0x80, '€'),
            (0x8A, 'Š'),
            (0x93, '\u{201C}'),
            (0x96, '–'),
            (0x9F, 'Ÿ'),
        ] {
            assert_eq!(windows_1252_char(byte), c, "{byte:#04x}");
        }
        // The undefined bytes are C1 control characters, as in WHATWG.
        for byte in [0x81, 0x8D, 0x8F, 0x90, 0x9D] {
            assert_eq!(windows_1252_char(byte), char::from(byte), "{byte:#04x}");
        }
    }

    /// A reader of `count` copies of `game`, made as they are read.
    struct Repeated {
        game: &'static [u8],
        count: usize,
        pos: usize,
    }

    impl Read for Repeated {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let mut n = 0;
            while n < buf.len() && self.pos < self.game.len() * self.count {
                buf[n] = self.game[self.pos % self.game.len()];
                n += 1;
                self.pos += 1;
            }
            Ok(n)
        }
    }

    #[test]
    fn test_window_holds_only_the_games_being_read() {
        let game = b"[Event \"A\"]\n\n1. e4 {\xE9} e5 *\n\n";
        let count = 100_000;
        let mut parser = PgnParser::from_reader(Repeated {
            game,
            count,
            pos: 0,
        });
        let mut largest = 0;
        let mut games = 0;
        while let Some(result) = parser.next() {
            assert_eq!(result.unwrap().warnings.len(), 1);
            largest = largest.max(parser.input.chars().len());
            assert!(parser.input.not_utf8().len() <= parser.input.chars().len());
            games += 1;
        }
        assert_eq!(games, count);
        // The input is about 3 MB. The window holds at most two reads' worth.
        assert!(largest <= 2 * 64 * 1024, "{largest}");
    }
}
