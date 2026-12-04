//! [`Game`], a chess game with its tags and its tree of moves, and how it is
//! decoded from a SCID game record.

use std::collections::HashMap;

use shakmaty::{Chess, Color, Position};

use crate::bytebuf::ByteBuffer;
use crate::common::{GameResult, RatingType};
use crate::error::{CorruptGameKind, Error, Result};
use crate::mov::{
    decode_move, GameMove, ENCODE_COMMENT, ENCODE_END_GAME, ENCODE_END_MARKER, ENCODE_NAG,
    ENCODE_START_MARKER,
};
use crate::pgn::PgnWarning;
use crate::position::{chess_from_fen, fen, ScidPosition};
use crate::Date;

/// The most tag names a game record can hold besides those of the tags with
/// fields of their own, as in SCID, which crashes reading a record with
/// more. PGN import drops a tag with a new name past it, with a
/// [`PgnWarningKind::TooManyTags`](crate::PgnWarningKind::TooManyTags)
/// warning, and [`Database::add_game`](crate::Database::add_game) rejects a
/// game with more.
pub const MAX_TAGS: usize = 40;
/// The longest tag name a game record stores, in bytes. Bytes above it in a
/// record's tags stand for common tags or the event date.
pub(crate) const MAX_TAG_LEN: u8 = 240;
/// The longest tag value a game record stores, in bytes. SCID's PGN parser
/// reads no longer tag name or value.
pub(crate) const MAX_TAG_VALUE_LEN: usize = 255;
/// The size of SCID's array of a move's NAGs. SCID ends the array with a 0,
/// so a move keeps at most `MAX_NAGS - 1` NAGs, and never NAG 0, which means
/// no annotation.
pub(crate) const MAX_NAGS: usize = 8;
/// The deepest a variation can be nested, counting a variation of the main
/// line as 1. Reading and writing a game recurse once per level, so deeper
/// nesting could overflow the stack.
pub(crate) const MAX_VARIATION_DEPTH: u32 = 100;

/// For [`Game::decode`]: read only the moves, NAGs, and variations.
#[cfg(test)]
pub(crate) const GAME_DECODE_NONE: u8 = 0;
/// For [`Game::decode`]: also read the tags stored in the record.
pub(crate) const GAME_DECODE_TAGS: u8 = 1;
/// For [`Game::decode`]: also read the comments.
pub(crate) const GAME_DECODE_COMMENTS: u8 = 2;
/// For [`Game::decode`]: read everything.
pub(crate) const GAME_DECODE_ALL: u8 = 3;

static COMMON_TAGS: [&str; 14] = [
    "WhiteCountry",
    "BlackCountry",
    "Annotator",
    "PlyCount",
    "EventDate",
    "Opening",
    "Variation",
    "Setup",
    "Source",
    "SetUp",
    "",
    "",
    "",
    "",
];

/// The code a game record stores in place of tag `name`, if it is one of
/// SCID's common tags: 241 for `WhiteCountry`, up to 250 for `SetUp`.
pub(crate) fn common_tag_code(name: &str) -> Option<u8> {
    COMMON_TAGS
        .iter()
        .position(|common| !common.is_empty() && *common == name)
        .map(|i| MAX_TAG_LEN + 1 + i as u8)
}

/// What [`Game::add_nag`] did with a NAG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddedNag {
    /// The NAG was added to the move.
    Kept,
    /// The NAG was dropped because it is 0 or comes before a line's first
    /// move, which SCID drops without a message.
    Ignored,
    /// The NAG was dropped because the move already has `MAX_NAGS - 1`.
    MoveFull,
}

/// What kind of node a [`MoveNode`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Marker {
    /// A move.
    #[default]
    NoMarker,
    /// The start of the main line or of a variation, before its first move.
    StartMarker,
    /// The end of a variation. This crate ends a line where `next` is
    /// `None` and doesn't create these nodes, but treats them as an end.
    EndMarker,
    /// The end of the game. Like [`EndMarker`](Self::EndMarker), this crate
    /// treats it as an end but doesn't create it.
    EndGame,
}

/// A node in a game's tree of moves: a move, or the start of a line.
///
/// See [`Game::moves`] for how nodes link together.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct MoveNode {
    /// The move, or `None` for a marker node.
    pub move_data: Option<GameMove>,
    /// The move in SAN, generated from the position before it.
    pub san: String,
    /// The comment after the move. On a start marker, the comment before
    /// the line's first move.
    pub comment: Option<String>,
    /// The move's NAGs, such as 1 for `!`. See [`nag_to_symbol`]. A game is
    /// stored and exported with only the first 7 that aren't 0, the NAGs
    /// SCID keeps: 0 means no annotation.
    pub nags: Vec<u8>,
    /// The index of the previous node in the line.
    pub prev: Option<usize>,
    /// The index of the next node in the line, or `None` at its end.
    pub next: Option<usize>,
    /// On a move, the index of the start marker of its first variation. On a
    /// start marker, the index of the start marker of the next variation of
    /// the same move.
    pub var_child: Option<usize>,
    /// On a variation's start marker, the index of the move it is an
    /// alternative to.
    pub var_parent: Option<usize>,
    /// What kind of node this is.
    pub marker: Marker,
    /// The number of variations of this move.
    pub num_variations: u8,
}

impl Default for MoveNode {
    fn default() -> Self {
        Self::new()
    }
}

impl MoveNode {
    /// Makes an empty move node, with no move.
    pub fn new() -> Self {
        MoveNode {
            move_data: None,
            san: String::new(),
            comment: None,
            nags: Vec::new(),
            prev: None,
            next: None,
            var_child: None,
            var_parent: None,
            marker: Marker::NoMarker,
            num_variations: 0,
        }
    }

    /// Returns whether the node's move is a null move.
    pub fn is_null_move(&self) -> bool {
        self.move_data == Some(GameMove::Null)
    }

    /// Returns the NAGs a game is stored and exported with: the first
    /// `MAX_NAGS - 1` of [`nags`](Self::nags) that aren't 0, the NAGs SCID
    /// can hold. [`nags`](Self::nags) can have others when set directly.
    pub(crate) fn stored_nags(&self) -> impl Iterator<Item = u8> + '_ {
        self.nags
            .iter()
            .copied()
            .filter(|&nag| nag != 0)
            .take(MAX_NAGS - 1)
    }
}

/// A PGN tag that [`Game`] has no field for.
#[derive(Debug, Clone)]
pub struct Tag {
    /// The tag's name, such as `Annotator`.
    pub name: String,
    /// The tag's value.
    pub value: String,
}

/// A chess game: its tags, its moves with their variations and annotations,
/// and the position it starts from.
///
/// A game comes from [`Database::get_game`](crate::Database::get_game) or
/// from the PGN parser, and [`to_pgn`](Self::to_pgn) writes it as PGN.
///
/// The moves are a tree stored in [`moves`](Self::moves). See that field for
/// how to walk it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Game {
    /// The `White` tag, or `?`.
    pub white: String,
    /// The `Black` tag, or `?`.
    pub black: String,
    /// The `Event` tag, or `?`.
    pub event: String,
    /// The `Site` tag, or `?`.
    pub site: String,
    /// The `Round` tag, or `?`.
    pub round: String,
    /// The `Date` tag.
    pub date: Date,
    /// The `EventDate` tag, if any.
    ///
    /// A database stores it only in the game's index entry, which holds an
    /// event date within 3 years of the game's year. As in SCID,
    /// [`Database::add_game`](crate::Database::add_game) and
    /// [`Database::update_game`](crate::Database::update_game) drop any
    /// other: one with an unknown year, one more than 3 years from the
    /// game's year, or any when the game's year is unknown.
    pub event_date: Option<Date>,
    /// The result.
    pub result: GameResult,
    /// White's rating, if any, from the `WhiteElo` tag or another of
    /// White's [rating tags](RatingType).
    pub white_elo: Option<u16>,
    /// Black's rating, if any, from the `BlackElo` tag or another of
    /// Black's [rating tags](RatingType).
    pub black_elo: Option<u16>,
    /// The kind of White's rating. Export writes the rating as `White`
    /// followed by its name, such as `WhiteUSCF`.
    pub white_rating_type: RatingType,
    /// The kind of Black's rating, as for
    /// [`white_rating_type`](Self::white_rating_type).
    pub black_rating_type: RatingType,
    /// The `ECO` tag, such as `B36f`, if any.
    pub eco: Option<String>,
    /// Every node of the move tree, in no particular order.
    ///
    /// [`first_move`](Self::first_move) is the index of the main line's
    /// start marker, a node with no move. Each node's
    /// [`next`](MoveNode::next) is the index of the node after it in its
    /// line, up to a node whose `next` is `None`. A move's variations are
    /// alternatives to it, played from the position before it: its
    /// [`var_child`](MoveNode::var_child) is the start marker of its first
    /// variation, and each variation's start marker links to the next
    /// variation of the same move by its own `var_child`.
    pub moves: Vec<MoveNode>,
    /// The index in [`moves`](Self::moves) of the main line's start marker,
    /// or `None` if the game has no move tree.
    pub first_move: Option<usize>,
    /// The index in [`moves`](Self::moves) of the node that new moves,
    /// variations, and annotations are added after while a game is built.
    pub(crate) current_move: Option<usize>,
    /// The tags that have no field of their own, in the order they were
    /// read. PGN import keeps tags of at most [`MAX_TAGS`] names. A game
    /// read from a database keeps every tag of its record, even past
    /// `MAX_TAGS`, but a game with more than `MAX_TAGS` names can't be
    /// stored.
    pub tags: Vec<Tag>,
    /// The position the game starts from, or `None` for the standard
    /// starting position.
    pub start_position: Option<Chess>,
    /// The number of half-moves in the main line, up to 65,535.
    pub num_half_moves: u16,
    /// Problems found while reading the game from PGN that didn't stop it
    /// from being read. Empty for a game read from a SCID database.
    pub warnings: Vec<PgnWarning>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// Makes a game with no moves, whose name tags are `?`.
    pub fn new() -> Self {
        Game {
            white: "?".to_string(),
            black: "?".to_string(),
            event: "?".to_string(),
            site: "?".to_string(),
            round: "?".to_string(),
            date: Date::ZERO,
            event_date: None,
            result: GameResult::None,
            white_elo: None,
            black_elo: None,
            white_rating_type: RatingType::Elo,
            black_rating_type: RatingType::Elo,
            eco: None,
            moves: Vec::new(),
            first_move: None,
            current_move: None,
            tags: Vec::new(),
            start_position: None,
            num_half_moves: 0,
            warnings: Vec::new(),
        }
    }

    /// Resets the game to [`Game::new`]'s.
    pub fn clear(&mut self) {
        self.white = "?".to_string();
        self.black = "?".to_string();
        self.event = "?".to_string();
        self.site = "?".to_string();
        self.round = "?".to_string();
        self.date = Date::ZERO;
        self.event_date = None;
        self.result = GameResult::None;
        self.white_elo = None;
        self.black_elo = None;
        self.white_rating_type = RatingType::Elo;
        self.black_rating_type = RatingType::Elo;
        self.eco = None;
        self.moves.clear();
        self.first_move = None;
        self.current_move = None;
        self.tags.clear();
        self.start_position = None;
        self.num_half_moves = 0;
        self.warnings.clear();
    }

    /// Sets tag `name` to `value`, replacing its value if it is already
    /// present, and adding the tag otherwise. It doesn't check
    /// [`MAX_TAGS`]: a game with tags of more names can't be stored.
    pub fn add_tag(&mut self, name: &str, value: &str) {
        for tag in &mut self.tags {
            if tag.name == name {
                tag.value = value.to_string();
                return;
            }
        }
        self.tags.push(Tag {
            name: name.to_string(),
            value: value.to_string(),
        });
    }

    /// Returns the value of tag `name` from [`tags`](Self::tags), if present.
    pub fn find_tag(&self, name: &str) -> Option<&String> {
        self.tags.iter().find(|t| t.name == name).map(|t| &t.value)
    }

    /// Reads the start of a game record: its tags, without keeping them,
    /// and its starting position.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CorruptGame`] if the record is damaged.
    pub(crate) fn decode_start(&mut self, buf: &mut ByteBuffer) -> Result<()> {
        self.decode_tags(buf, false)?;
        self.decode_start_position(buf)?;
        Ok(())
    }

    /// Reads the game flags and, if the game doesn't start from the standard
    /// position, its starting FEN. Returns the starting position.
    fn decode_start_position(&mut self, buf: &mut ByteBuffer) -> Result<ScidPosition> {
        let flags = buf.get_byte()?;
        if flags & 1 == 0 {
            self.start_position = None;
            return Ok(ScidPosition::standard());
        }

        let offset = buf.position();
        let fen = buf.get_terminated_string()?;
        let invalid = |error: Error| {
            // Keep the reason, which `InvalidFen` gives as its source.
            let reason = match std::error::Error::source(&error) {
                Some(source) => source.to_string(),
                None => error.to_string(),
            };
            Error::CorruptGame {
                offset,
                kind: CorruptGameKind::InvalidStartPosition {
                    fen: fen.clone(),
                    reason,
                },
            }
        };
        let chess = chess_from_fen(&fen).map_err(invalid)?;
        let position = ScidPosition::from_setup_position(chess.clone()).map_err(invalid)?;
        self.start_position = Some(chess);
        Ok(position)
    }

    /// The starting position with SCID's piece numbering.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFen`] if `start_position` has more than 16
    /// pieces of one color.
    pub(crate) fn initial_position(&self) -> Result<ScidPosition> {
        match &self.start_position {
            Some(chess) => ScidPosition::from_setup_position(chess.clone()),
            None => Ok(ScidPosition::standard()),
        }
    }

    /// Reads the tags at the start of a game record, adding them to
    /// [`tags`](Self::tags) if `store_tags` is set. The event date is read
    /// either way.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CorruptGame`] if the record is damaged.
    pub(crate) fn decode_tags(&mut self, buf: &mut ByteBuffer, store_tags: bool) -> Result<()> {
        // Each name's index in `tags`. A record has no limit on its tags, so
        // looking a name up in `tags` for each tag would take quadratic time.
        let mut indexes: HashMap<String, usize> = HashMap::new();
        if store_tags {
            for (i, tag) in self.tags.iter().enumerate() {
                indexes.entry(tag.name.clone()).or_insert(i);
            }
        }
        let mut store = |tags: &mut Vec<Tag>, name: &str, value: String| {
            if let Some(&i) = indexes.get(name) {
                tags[i].value = value;
            } else {
                indexes.insert(name.to_string(), tags.len());
                tags.push(Tag {
                    name: name.to_string(),
                    value,
                });
            }
        };
        let mut b = buf.get_byte()?;

        while b != 0 {
            if b == 255 {
                let mut date_bytes = [0u8; 3];
                date_bytes[0] = buf.get_byte()?;
                date_bytes[1] = buf.get_byte()?;
                date_bytes[2] = buf.get_byte()?;
                let date_val = ((date_bytes[0] as u32) << 16)
                    | ((date_bytes[1] as u32) << 8)
                    | (date_bytes[2] as u32);
                self.event_date = Some(Date::from_raw(date_val));
            } else if b > MAX_TAG_LEN {
                // Every code above MAX_TAG_LEN has a value, as in SCID. The
                // spare codes after SetUp have no name, so their values are
                // dropped.
                let val_len = buf.get_byte()?;
                let value = buf.get_fixed_string(val_len as usize)?;
                let tag_idx = (b - MAX_TAG_LEN - 1) as usize;
                if tag_idx < COMMON_TAGS.len() {
                    let tag_name = COMMON_TAGS[tag_idx];
                    if !tag_name.is_empty() {
                        if tag_name == "EventDate" {
                            self.event_date = Some(Date::from_string(&value));
                        }
                        if store_tags {
                            store(&mut self.tags, tag_name, value);
                        }
                    }
                }
            } else {
                let tag_name = buf.get_fixed_string(b as usize)?;
                let val_len = buf.get_byte()?;
                let value = buf.get_fixed_string(val_len as usize)?;
                if store_tags {
                    store(&mut self.tags, &tag_name, value);
                }
            }
            b = buf.get_byte()?;
        }

        Ok(())
    }

    /// Replaces the game with the one in the game record `buf`. `flags`
    /// combines the `GAME_DECODE_*` constants to choose what to read.
    ///
    /// A record holds the starting position, the moves, the comments, and
    /// the tags other than the names.
    /// [`Database::get_game`](crate::Database::get_game) also fills in the
    /// names, date, result, ratings, and ECO code from the index.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CorruptGame`] if the record is damaged, and
    /// [`Error::VariationTooDeep`] or [`Error::TooManyVariations`] if its
    /// variations exceed what this crate reads.
    pub(crate) fn decode(&mut self, buf: &mut ByteBuffer, flags: u8) -> Result<()> {
        self.clear();

        if flags & GAME_DECODE_TAGS != 0 {
            self.decode_tags(buf, true)?;
        } else {
            self.skip_tags(buf)?;
        }

        let position = self.decode_start_position(buf)?;

        let start_node_idx = self.add_marker_node(Marker::StartMarker, None);
        self.first_move = Some(start_node_idx);
        self.current_move = Some(start_node_idx);

        self.decode_variation(buf, flags, position, 0)?;

        if flags & GAME_DECODE_COMMENTS != 0 {
            self.decode_comments_recursive(buf, start_node_idx)?;
        }

        Ok(())
    }

    fn skip_tags(&mut self, buf: &mut ByteBuffer) -> Result<()> {
        let mut b = buf.get_byte()?;

        while b != 0 {
            if b == 255 {
                buf.skip(3)?;
            } else if b > MAX_TAG_LEN {
                let val_len = buf.get_byte()?;
                buf.skip(val_len as usize)?;
            } else {
                buf.skip(b as usize)?;
                let val_len = buf.get_byte()?;
                buf.skip(val_len as usize)?;
            }
            b = buf.get_byte()?;
        }

        Ok(())
    }

    fn add_marker_node(&mut self, marker: Marker, var_parent: Option<usize>) -> usize {
        let idx = self.moves.len();
        let mut node = MoveNode::new();
        node.marker = marker;
        node.var_parent = var_parent;
        self.moves.push(node);
        idx
    }

    /// Decodes a line of moves played from `position`, with its
    /// variations, up to the marker that ends it.
    fn decode_variation(
        &mut self,
        buf: &mut ByteBuffer,
        flags: u8,
        mut position: ScidPosition,
        level: u32,
    ) -> Result<()> {
        // The position before the last move, where its variations start.
        let mut before_last: Option<ScidPosition> = None;
        let mut b = buf.get_byte()?;
        // The offset of `b`, which was just read.
        let corrupt = |buf: &ByteBuffer, kind| Error::CorruptGame {
            offset: buf.position() - 1,
            kind,
        };

        while b != ENCODE_END_GAME && b != ENCODE_END_MARKER {
            match b {
                ENCODE_START_MARKER => {
                    let start = before_last
                        .clone()
                        .ok_or_else(|| corrupt(buf, CorruptGameKind::VariationBeforeMove))?;
                    if let Some(error) = self.variation_limit(level + 1) {
                        return Err(error);
                    }
                    let parent = self.current_move;
                    self.add_variation()?;
                    self.decode_variation(buf, flags, start, level + 1)?;
                    self.current_move = parent;
                }
                ENCODE_NAG => {
                    let nag = buf.get_byte()?;
                    self.add_nag(nag);
                }
                // The comment's text follows the moves; mark the move it
                // belongs to.
                ENCODE_COMMENT => {
                    if flags & GAME_DECODE_COMMENTS != 0 {
                        let current_idx = self
                            .current_move
                            .expect("decoding starts at the game's start marker");
                        self.moves[current_idx].comment = Some(String::new());
                    }
                }
                _ => {
                    let mv = decode_move(buf, &position, b)?;
                    before_last = Some(position.clone());
                    let san = position.play(mv)?;
                    self.append_move(mv, san.to_string(), level == 0);
                }
            }

            b = buf.get_byte()?;
        }

        if level == 0 && b != ENCODE_END_GAME {
            return Err(corrupt(buf, CorruptGameKind::UnmatchedEndMarker));
        }
        if level > 0 && b != ENCODE_END_MARKER {
            return Err(corrupt(buf, CorruptGameKind::UnclosedVariation));
        }

        Ok(())
    }

    /// Adds `mv` after the current move and makes it the current move.
    pub(crate) fn append_move(&mut self, mv: GameMove, san: String, main_line: bool) {
        let new_idx = self.moves.len();
        let mut node = MoveNode::new();
        node.move_data = Some(mv);
        node.san = san;

        if let Some(current_idx) = self.current_move {
            node.prev = Some(current_idx);
            self.moves[current_idx].next = Some(new_idx);
        }

        self.moves.push(node);
        self.current_move = Some(new_idx);
        if main_line {
            // A main line of null moves can be longer than the count holds.
            self.num_half_moves = self.num_half_moves.saturating_add(1);
        }
    }

    /// Adds a variation to the current move and makes its start marker the
    /// current move.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TooManyVariations`] if the current move already has
    /// 255 variations, the most SCID can read back.
    pub(crate) fn add_variation(&mut self) -> Result<()> {
        let current_idx = self
            .current_move
            .expect("a variation is added only after a move");
        if self.moves[current_idx].num_variations == u8::MAX {
            return Err(Error::TooManyVariations);
        }

        let var_parent = Some(current_idx);
        let start_idx = self.add_marker_node(Marker::StartMarker, var_parent);

        let var_child = self.moves[current_idx].var_child;
        self.moves[start_idx].var_parent = Some(current_idx);

        if let Some(mut last_var) = var_child {
            while let Some(next_var) = self.moves[last_var].var_child {
                last_var = next_var;
            }
            self.moves[last_var].var_child = Some(start_idx);
        } else {
            self.moves[current_idx].var_child = Some(start_idx);
        }

        self.moves[current_idx].num_variations += 1;
        self.current_move = Some(start_idx);

        Ok(())
    }

    /// Why a variation at nesting `depth` can't be added to the current move,
    /// or `None` if it can.
    pub(crate) fn variation_limit(&self, depth: u32) -> Option<Error> {
        if depth > MAX_VARIATION_DEPTH {
            return Some(Error::VariationTooDeep);
        }
        let current = self.current_move.map(|idx| &self.moves[idx]);
        if current.is_some_and(|node| node.num_variations == u8::MAX) {
            return Some(Error::TooManyVariations);
        }
        None
    }

    /// Adds `nag` to the current move, the move it follows.
    ///
    /// Like SCID, a NAG before the first move of the game or of a variation
    /// is dropped, as is NAG 0, which means no annotation. So is a NAG after
    /// the move's first `MAX_NAGS - 1`, which a PGN import warns about.
    pub(crate) fn add_nag(&mut self, nag: u8) -> AddedNag {
        let Some(node) = self.current_move.map(|idx| &mut self.moves[idx]) else {
            return AddedNag::Ignored;
        };
        if node.marker != Marker::NoMarker || nag == 0 {
            return AddedNag::Ignored;
        }
        if node.nags.len() >= MAX_NAGS - 1 {
            return AddedNag::MoveFull;
        }
        node.nags.push(nag);
        AddedNag::Kept
    }

    /// Adds `comment` to the current move, the move it follows, or to the
    /// start of the game or variation before its first move.
    ///
    /// Like SCID, a second comment is appended to the first, with a space
    /// between them unless the first is empty or ends in whitespace.
    pub(crate) fn append_comment(&mut self, comment: &str) {
        let comment = comment_up_to_nul(comment);
        let Some(idx) = self.current_move else {
            return;
        };
        match self.moves[idx].comment {
            Some(ref mut existing) => {
                if !existing.is_empty() && !existing.ends_with(|c: char| c.is_ascii_whitespace()) {
                    existing.push(' ');
                }
                existing.push_str(comment);
            }
            None => self.moves[idx].comment = Some(comment.to_string()),
        }
    }

    /// The start markers of the move at `idx`'s variations, in order. A
    /// start marker's `var_child` links to the next variation of the same
    /// move.
    pub(crate) fn variations(&self, idx: usize) -> impl Iterator<Item = usize> + '_ {
        let node = &self.moves[idx];
        let first = if node.marker == Marker::StartMarker {
            None
        } else {
            node.var_child
        };
        let valid = move |idx: &usize| *idx < self.moves.len();
        std::iter::successors(first.filter(valid), move |&start| {
            self.moves[start].var_child.filter(valid)
        })
    }

    fn decode_comments_recursive(&mut self, buf: &mut ByteBuffer, start_idx: usize) -> Result<()> {
        let mut current_idx = start_idx;

        loop {
            if current_idx >= self.moves.len() {
                break;
            }

            let marker = self.moves[current_idx].marker;
            if marker == Marker::EndMarker || marker == Marker::EndGame {
                break;
            }

            if self.moves[current_idx].comment.is_some() {
                let comment = buf.get_terminated_string()?;
                self.moves[current_idx].comment = Some(comment);
            }

            if self.moves[current_idx].num_variations > 0 {
                let mut var_idx = self.moves[current_idx].var_child;
                while let Some(vi) = var_idx {
                    self.decode_comments_recursive(buf, vi)?;
                    var_idx = self.moves[vi].var_child;
                }
            }

            current_idx = match self.moves[current_idx].next {
                Some(idx) => idx,
                None => break,
            };
        }

        Ok(())
    }

    // One parameter per Seven Tag Roster tag; grouping them would change the
    // public API.
    #[allow(clippy::too_many_arguments)]
    /// Sets the Seven Tag Roster tags.
    #[cfg(test)]
    pub(crate) fn load_standard_tags(
        &mut self,
        white: &str,
        black: &str,
        event: &str,
        site: &str,
        round: &str,
        date: Date,
        result: GameResult,
    ) {
        self.white = white.to_string();
        self.black = black.to_string();
        self.event = event.to_string();
        self.site = site.to_string();
        self.round = round.to_string();
        self.date = date;
        self.result = result;
    }

    /// Writes the game as PGN: its tags, then its moves with their
    /// variations, NAGs, and comments in lines of up to 80 characters, then
    /// the result on a line of its own. `"` and `\` in tag values are
    /// escaped as `\"` and `\\`.
    ///
    /// A tag value ends at its line, so each line feed in one, which a
    /// database can hold, is written as a space. A tag name ends at
    /// whitespace or `]`, so each of them in a name is written as `_`, and an
    /// empty name as `_`. Other characters, control characters included, are
    /// written as stored. The game's tags aren't changed.
    ///
    /// A brace comment can't hold `}`, and PGN has no escape for it, so each
    /// `{` in a comment is written as `(` and each `}` as `)`, as SCID vs.
    /// PC's PGN window writes them. The comment is read back with those
    /// replacements, and its text can't end it early. The stored comment
    /// isn't changed.
    ///
    /// # Examples
    ///
    /// ```
    /// use scidtopgn::parse_single_game;
    ///
    /// let game = parse_single_game(
    ///     "[White \"Anand\"]\n[Black \"Carlsen\"]\n\n1. e4 e5 (1... c5 {Sicilian}) 1/2-1/2",
    /// )?;
    /// assert_eq!(
    ///     game.to_pgn(),
    ///     "[Event \"?\"]\n\
    ///      [Site \"?\"]\n\
    ///      [Date \"????.??.??\"]\n\
    ///      [Round \"?\"]\n\
    ///      [White \"Anand\"]\n\
    ///      [Black \"Carlsen\"]\n\
    ///      [Result \"1/2-1/2\"]\n\
    ///      \n\
    ///      1. e4 e5 (1... c5 {Sicilian})\n\
    ///      1/2-1/2\n"
    /// );
    /// # Ok::<(), scidtopgn::Error>(())
    /// ```
    pub fn to_pgn(&self) -> String {
        let mut pgn = String::new();

        pgn.push_str(&tag_pair("Event", &self.event));
        pgn.push_str(&tag_pair("Site", &self.site));
        pgn.push_str(&tag_pair("Date", self.date));
        pgn.push_str(&tag_pair("Round", &self.round));
        pgn.push_str(&tag_pair("White", &self.white));
        pgn.push_str(&tag_pair("Black", &self.black));
        pgn.push_str(&tag_pair("Result", self.result));

        if let Some(ref title) = self.find_tag("WhiteTitle") {
            pgn.push_str(&tag_pair("WhiteTitle", title));
        }
        if let Some(ref title) = self.find_tag("BlackTitle") {
            pgn.push_str(&tag_pair("BlackTitle", title));
        }

        // As SCID does, each rating is written with its kind, such as
        // `WhiteUSCF`.
        let white_rating_tag = format!("White{}", self.white_rating_type.name());
        let black_rating_tag = format!("Black{}", self.black_rating_type.name());
        if let Some(elo) = self.white_elo {
            pgn.push_str(&tag_pair(&white_rating_tag, elo));
        }
        if let Some(elo) = self.black_elo {
            pgn.push_str(&tag_pair(&black_rating_tag, elo));
        }

        if let Some(ref eco) = self.eco {
            pgn.push_str(&tag_pair("ECO", eco));
        }

        if let Some(ref opening) = self.find_tag("Opening") {
            pgn.push_str(&tag_pair("Opening", opening));
        }
        if let Some(ref variation) = self.find_tag("Variation") {
            pgn.push_str(&tag_pair("Variation", variation));
        }

        if let Some(event_date) = self.event_date {
            pgn.push_str(&tag_pair("EventDate", event_date));
        }

        let excluded_tags = [
            "WhiteTitle",
            "BlackTitle",
            "ECO",
            "Opening",
            "Variation",
            "EventDate",
            "SetUp",
            "FEN",
        ];

        // A rating tag kept as an ordinary tag, such as a `WhiteElo` after
        // `WhiteUSCF`, is written, unless reading the PGN back would change
        // the player's rating with it: when it repeats the rating tag
        // written above, or when the player has no rating, so that it would
        // become one.
        let changes_rating = |name: &str| match crate::pgn::rating_tag(name) {
            Some((Color::White, _)) => self.white_elo.is_none() || name == white_rating_tag,
            Some((Color::Black, _)) => self.black_elo.is_none() || name == black_rating_tag,
            None => false,
        };
        for tag in &self.tags {
            if !excluded_tags.contains(&tag.name.as_str()) && !changes_rating(&tag.name) {
                pgn.push_str(&tag_pair(&tag.name, &tag.value));
            }
        }

        if let Some(ref start) = self.start_position {
            pgn.push_str("[SetUp \"1\"]\n");
            pgn.push_str(&tag_pair("FEN", fen(start)));
        }

        pgn.push('\n');

        if let Some(start_idx) = self.first_move {
            // A FEN's move number can be u32::MAX, so count plies in u64.
            let ply = match self.start_position {
                Some(ref start) => {
                    2 * (u64::from(start.fullmoves().get()) - 1)
                        + u64::from(start.turn() == Color::Black)
                }
                None => 0,
            };
            let mut tokens = Vec::new();
            self.line_tokens(start_idx, ply, &mut tokens);

            let mut current_line = String::new();
            for token in tokens {
                if current_line.len() + token.len() + 1 > 80 && !current_line.is_empty() {
                    pgn.push_str(&current_line);
                    pgn.push('\n');
                    current_line.clear();
                }
                if !current_line.is_empty() {
                    current_line.push(' ');
                }
                current_line.push_str(&token);
            }
            if !current_line.is_empty() {
                pgn.push_str(&current_line);
                pgn.push('\n');
            }
        }

        pgn.push_str(&self.result.to_string());
        pgn.push('\n');

        pgn
    }

    /// Appends the movetext of the line that starts at the start marker
    /// `start_idx` to `tokens`, with its comments, NAGs, and variations.
    /// `ply` is the half-move number of its first move, counting from 0.
    ///
    /// Each token is a move with its number, NAGs, and comment, so they stay
    /// on one line. A Black move is numbered when it starts a line or
    /// follows a comment or a variation, as the PGN export format requires.
    fn line_tokens(&self, start_idx: usize, mut ply: u64, tokens: &mut Vec<String>) {
        if let Some(ref comment) = self.moves[start_idx].comment {
            tokens.push(comment_token(comment));
        }

        let mut number_black_move = true;
        let mut idx = self.moves[start_idx].next;
        while let Some(i) = idx {
            let node = &self.moves[i];
            if matches!(node.marker, Marker::EndMarker | Marker::EndGame) {
                break;
            }

            let number = ply / 2 + 1;
            let mut token = if ply.is_multiple_of(2) {
                format!("{number}. ")
            } else if number_black_move {
                format!("{number}... ")
            } else {
                String::new()
            };
            token.push_str(&node.san);

            // The NAGs the game is stored with, which SCID would export.
            for nag in node.stored_nags() {
                token.push(' ');
                match nag_to_symbol(nag) {
                    "" => token.push_str(&format!("${nag}")),
                    symbol => token.push_str(symbol),
                }
            }

            if let Some(ref comment) = node.comment {
                token.push(' ');
                token.push_str(&comment_token(comment));
            }
            number_black_move = node.comment.is_some();
            tokens.push(token);

            for var_start in self.variations(i) {
                let first = tokens.len();
                self.line_tokens(var_start, ply, tokens);
                if first == tokens.len() {
                    tokens.push("()".to_string());
                } else {
                    tokens[first].insert(0, '(');
                    tokens
                        .last_mut()
                        .expect("the variation added a token")
                        .push(')');
                }
                number_black_move = true;
            }

            ply += 1;
            idx = node.next;
        }
    }
}

/// `comment` as a brace comment, with each `{` written as `(` and each `}`
/// as `)`, as SCID vs. PC's `sc_game pgn -stripbraces` writes them
/// (`strConvertBraces` in `misc.cpp`). A `}` would end the comment, and the
/// rest would be read as moves or a result.
fn comment_token(comment: &str) -> String {
    let text = comment.replace('{', "(").replace('}', ")");
    format!("{{{text}}}")
}

/// The comment up to its first NUL byte. A comment ends at a NUL, as in
/// SCID, so text after one is never stored.
pub(crate) fn comment_up_to_nul(comment: &str) -> &str {
    comment.split('\0').next().unwrap_or("")
}

/// A tag pair on its own line, with `"` and `\` in the value escaped as the
/// PGN standard requires. SCID doesn't read these escapes: it reads `\\` as
/// two backslashes and ends the value at `\"`.
///
/// A database can hold names and values that a tag pair can't, so that
/// reading them back would skip the game (#153). Each line feed in the value
/// is written as a space: a value ends at its line, and PGN has no escape for
/// a line feed. A tag name ends at whitespace or `]`, so each of them in the
/// name is written as `_`, and an empty name as `_`.
fn tag_pair(name: &str, value: impl std::fmt::Display) -> String {
    let value = value
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ");
    let name = if name.is_empty() {
        "_".to_string()
    } else {
        name.replace(|c: char| c.is_whitespace() || c == ']', "_")
    };
    format!("[{name} \"{value}\"]\n")
}

/// The symbol PGN export writes for `nag`, or `""` if it is written as
/// `$n`.
///
/// These are the symbols SCID's converter writes (`evalNagsRegular` in
/// `scid-cpp/scid/nagtext.h`) that both SCID and this crate read back as
/// the same NAG. SCID writes other NAGs as symbols it can't read back, such
/// as `→` for $40, so this crate writes them as `$n`.
pub fn nag_to_symbol(nag: u8) -> &'static str {
    match nag {
        1 => "!",
        2 => "?",
        3 => "!!",
        4 => "??",
        5 => "!?",
        6 => "?!",
        10 => "=",
        13 => "~",
        14 => "+=",
        15 => "=+",
        16 => "+/-",
        17 => "-/+",
        18 => "+-",
        19 => "-+",
        20 => "+--",
        21 => "--+",
        44 => "=/&",
        144 => "R",
        146 => "N",
        201 => "D",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use shakmaty::uci::UciMove;

    use super::*;
    use crate::mov::encode_move;
    use crate::pgn::PgnWarningKind;

    #[test]
    fn test_game_new() {
        let game = Game::new();
        assert_eq!(game.white, "?");
        assert_eq!(game.black, "?");
        assert_eq!(game.result, GameResult::None);
    }

    #[test]
    fn test_game_clear() {
        // A literal, so that a new field has to be added here.
        let mut game = Game {
            white: "White".to_string(),
            black: "Black".to_string(),
            event: "Event".to_string(),
            site: "Site".to_string(),
            round: "1".to_string(),
            date: Date::new(2022, 1, 2).unwrap(),
            event_date: Some(Date::new(2022, 1, 1).unwrap()),
            result: GameResult::Draw,
            white_elo: Some(2500),
            black_elo: Some(2400),
            white_rating_type: RatingType::Rapid,
            black_rating_type: RatingType::Uscf,
            eco: Some("B36f".to_string()),
            moves: vec![MoveNode::new()],
            first_move: Some(0),
            current_move: Some(0),
            tags: vec![Tag {
                name: "Annotator".to_string(),
                value: "Me".to_string(),
            }],
            start_position: Some(Chess::default()),
            num_half_moves: 1,
            warnings: vec![PgnWarning {
                game: 1,
                line: 1,
                kind: PgnWarningKind::UnknownText {
                    text: "zz".to_string(),
                },
            }],
        };
        let new_game = format!("{:?}", Game::new());

        game.clear();
        assert_eq!(format!("{game:?}"), new_game);

        game.clear();
        assert_eq!(format!("{game:?}"), new_game);
    }

    #[test]
    fn test_add_tag() {
        let mut game = Game::new();
        game.add_tag("Annotator", "Test");
        assert_eq!(game.tags.len(), 1);
        assert_eq!(game.find_tag("Annotator"), Some(&"Test".to_string()));

        // A tag added again replaces the value.
        game.add_tag("Annotator", "Other");
        assert_eq!(game.tags.len(), 1);
        assert_eq!(game.find_tag("Annotator"), Some(&"Other".to_string()));
    }

    #[test]
    fn test_add_tag_adds_past_max_tags() {
        // #155: the limit is checked by PGN import and when a game is stored,
        // so a tag past it isn't lost silently.
        let mut game = Game::new();
        for i in 0..=MAX_TAGS {
            game.add_tag(&format!("T{i:02}"), "v");
        }
        assert_eq!(game.tags.len(), MAX_TAGS + 1);
        game.add_tag("T40", "again");
        assert_eq!(game.tags.len(), MAX_TAGS + 1);
        assert_eq!(game.find_tag("T40"), Some(&"again".to_string()));
    }

    #[test]
    fn test_defaults() {
        let game = Game::default();
        assert_eq!(game.event, "?");
        assert!(game.moves.is_empty());

        let mut node = MoveNode::default();
        assert_eq!(node.marker, Marker::NoMarker);
        assert!(!node.is_null_move());
        node.move_data = Some(GameMove::Null);
        assert!(node.is_null_move());
    }

    #[test]
    fn test_annotations_without_a_current_move_are_dropped() {
        let mut game = Game::new();
        game.add_nag(1);
        game.append_comment("x");
        assert!(game.moves.is_empty());
    }

    /// 1.e4 from the standard starting position.
    const E4: u8 = 0xCF;

    /// A record with `tags`, the end of the tags, the standard start, 1.e4
    /// with a comment, the end of the game, and the comment's text.
    fn record_with_tags(tags: &[u8]) -> Vec<u8> {
        let mut record = tags.to_vec();
        record.extend([0, 0, E4, ENCODE_COMMENT, ENCODE_END_GAME]);
        record.extend(b"c\0");
        record
    }

    fn decode_record(record: &[u8], flags: u8) -> Game {
        let mut game = Game::new();
        game.decode(&mut ByteBuffer::from_slice(record), flags)
            .unwrap();
        game
    }

    /// The one-byte encoding of the king move `uci` from `position`, and the
    /// position after it.
    fn king_move(position: &ScidPosition, uci: &str) -> (u8, ScidPosition) {
        let mv = uci
            .parse::<UciMove>()
            .unwrap()
            .to_move(position.chess())
            .unwrap();
        let mut buf = ByteBuffer::new();
        encode_move(&mut buf, position, GameMove::Move(mv)).unwrap();
        let mut after = position.clone();
        after.play(GameMove::Move(mv)).unwrap();
        (buf.as_slice()[0], after)
    }

    #[test]
    fn test_decode_replaces_the_previous_game() {
        let start_fen = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";
        let start = ScidPosition::from_setup_position(chess_from_fen(start_fen).unwrap()).unwrap();
        let (kd2, _) = king_move(&start, "e1d2");
        let (ke2, after_ke2) = king_move(&start, "e1e2");
        let (ke7, _) = king_move(&after_ke2, "e8e7");

        // A FEN and tags, then 1.Ke2 with a NAG, a comment, and the variation
        // 1.Kd2, then 1...Ke7.
        let mut first = vec![243, 2];
        first.extend(b"Me");
        first.extend([245, 10]);
        first.extend(b"2022.01.02");
        first.extend([0, 1]);
        first.extend(start_fen.as_bytes());
        first.push(0);
        first.extend([
            ke2,
            ENCODE_NAG,
            1,
            ENCODE_COMMENT,
            ENCODE_START_MARKER,
            kd2,
            ENCODE_END_MARKER,
            ke7,
            ENCODE_END_GAME,
        ]);
        first.extend(b"c\0");
        // No tags, the standard start, and 1.e4.
        let second = [0, 0, E4, ENCODE_END_GAME];

        let mut game = Game::new();
        game.decode(&mut ByteBuffer::from_slice(&first), GAME_DECODE_ALL)
            .unwrap();
        assert_eq!(game.tags.len(), 2);
        assert_eq!(game.event_date, Some(Date::from_string("2022.01.02")));
        assert!(game.start_position.is_some());
        assert_eq!(game.num_half_moves, 2);
        let ke2_node = &game.moves[1];
        assert_eq!(ke2_node.san, "Ke2");
        assert_eq!(ke2_node.nags, [1]);
        assert_eq!(ke2_node.comment.as_deref(), Some("c"));
        assert_eq!(ke2_node.num_variations, 1);

        // Database::get_game fills these in from the index.
        game.white = "White".to_string();
        game.black = "Black".to_string();
        game.event = "Event".to_string();
        game.site = "Site".to_string();
        game.round = "1".to_string();
        game.date = Date::new(2022, 1, 2).unwrap();
        game.result = GameResult::Draw;
        game.white_elo = Some(2500);
        game.black_elo = Some(2400);
        game.white_rating_type = RatingType::Rapid;
        game.black_rating_type = RatingType::Uscf;
        game.eco = Some("B36f".to_string());

        game.decode(&mut ByteBuffer::from_slice(&second), GAME_DECODE_ALL)
            .unwrap();
        assert_eq!(
            format!("{game:?}"),
            format!("{:?}", decode_record(&second, GAME_DECODE_ALL))
        );
        let sans: Vec<_> = game.moves.iter().map(|node| node.san.as_str()).collect();
        assert_eq!(sans, ["", "e4"]);
        assert_eq!(game.num_half_moves, 1);
        assert!(game.tags.is_empty());
        assert_eq!(game.event_date, None);
        assert_eq!(game.start_position, None);
        assert!(game.moves[1].nags.is_empty());
        assert_eq!(game.moves[1].comment, None);
        assert_eq!(game.moves[1].num_variations, 0);
    }

    #[test]
    fn test_decode_common_tags() {
        // A common tag is one byte above MAX_TAG_LEN: 243 is Annotator and
        // 245 is EventDate. Other tags are stored by name.
        let mut tags = vec![243, 2];
        tags.extend(b"Me");
        tags.extend([245, 10]);
        tags.extend(b"2022.01.02");
        tags.extend([3]);
        tags.extend(b"Foo");
        tags.extend([2]);
        tags.extend(b"ba");
        let record = record_with_tags(&tags);

        let game = decode_record(&record, GAME_DECODE_ALL);
        let tags: Vec<_> = game
            .tags
            .iter()
            .map(|tag| (tag.name.as_str(), tag.value.as_str()))
            .collect();
        assert_eq!(
            tags,
            [
                ("Annotator", "Me"),
                ("EventDate", "2022.01.02"),
                ("Foo", "ba")
            ]
        );
        assert_eq!(game.event_date, Some(Date::from_string("2022.01.02")));
        assert_eq!(game.moves[1].san, "e4");
        assert_eq!(game.moves[1].comment.as_deref(), Some("c"));

        // Without GAME_DECODE_TAGS the tags are skipped, and the moves and
        // comments are the same.
        let game = decode_record(&record, GAME_DECODE_COMMENTS);
        assert!(game.tags.is_empty());
        assert_eq!(game.event_date, None);
        assert_eq!(game.moves[1].san, "e4");
        assert_eq!(game.moves[1].comment.as_deref(), Some("c"));
    }

    #[test]
    fn test_skip_tags_skips_the_compact_event_date() {
        // 255 is followed by the event date in three bytes.
        let raw = Date::new(2022, 1, 2).unwrap().raw();
        let [_, high, mid, low] = raw.to_be_bytes();
        let record = record_with_tags(&[255, high, mid, low]);

        let game = decode_record(&record, GAME_DECODE_ALL);
        assert_eq!(game.event_date, Some(Date::from_raw(raw)));
        assert!(game.tags.is_empty());

        let game = decode_record(&record, GAME_DECODE_COMMENTS);
        assert_eq!(game.event_date, None);
        assert_eq!(game.moves[1].san, "e4");
    }

    #[test]
    fn test_decode_keeps_every_tag_of_a_record() {
        // #155: a record with tags of 41 names, as the format probe
        // `manytags` writes, which SCID crashes reading. All are kept, and
        // exported. A later tag with an earlier name replaces its value.
        for count in [MAX_TAGS, MAX_TAGS + 1] {
            let mut tags = Vec::new();
            for i in 0..count {
                tags.push(3);
                tags.extend(format!("T{i:02}").bytes());
                tags.extend(b"\x01v");
            }
            tags.extend(b"\x03T00\x01w");
            let game = decode_record(&record_with_tags(&tags), GAME_DECODE_ALL);
            assert_eq!(game.tags.len(), count);
            assert_eq!(game.find_tag("T00"), Some(&"w".to_string()));
            let last = format!("T{:02}", count - 1);
            assert_eq!(game.find_tag(&last), Some(&"v".to_string()));
            assert_eq!(game.to_pgn().matches("\n[T").count(), count);
        }
    }

    #[test]
    fn test_decode_drops_spare_common_tags() {
        // 251 to 254 are spare common-tag codes. Each has a value, which is
        // read past and dropped, and the tags after them are kept.
        let mut tags = vec![251, 2];
        tags.extend(b"ab");
        tags.extend([252, 0, 253, 1]);
        tags.extend(b"x");
        tags.extend([243, 2]);
        tags.extend(b"Me");
        tags.extend([254, 2]);
        tags.extend(b"yz");
        let record = record_with_tags(&tags);

        let game = decode_record(&record, GAME_DECODE_ALL);
        assert_eq!(game.tags.len(), 1);
        assert_eq!(game.find_tag("Annotator"), Some(&"Me".to_string()));
        assert_eq!(game.event_date, None);
        assert_eq!(game.moves[1].san, "e4");
        assert_eq!(game.moves[1].comment.as_deref(), Some("c"));

        let game = decode_record(&record, GAME_DECODE_COMMENTS);
        assert!(game.tags.is_empty());
        assert_eq!(game.moves[1].san, "e4");
        assert_eq!(game.moves[1].comment.as_deref(), Some("c"));

        let mut game = Game::new();
        game.decode_start(&mut ByteBuffer::from_slice(&record))
            .unwrap();
        assert!(game.tags.is_empty());
        assert_eq!(game.start_position, None);

        // The record from issue #58: 251 with the value "ab", then 1.e4.
        let record = [251, 2, b'a', b'b', 0, 0, E4, ENCODE_END_GAME];
        for flags in [GAME_DECODE_ALL, GAME_DECODE_COMMENTS] {
            let game = decode_record(&record, flags);
            assert!(game.tags.is_empty());
            assert_eq!(game.moves[1].san, "e4");
        }
        let mut game = Game::new();
        game.decode_start(&mut ByteBuffer::from_slice(&record))
            .unwrap();
        assert!(game.tags.is_empty());
    }

    #[test]
    fn test_decode_reports_a_spare_common_tag_past_the_end() {
        // 251 says its value is 5 bytes, but the record ends after 1.
        let record = [251, 5, b'a'];
        for store_tags in [true, false] {
            let mut game = Game::new();
            let result = game.decode_tags(&mut ByteBuffer::from_slice(&record), store_tags);
            assert!(
                matches!(
                    result,
                    Err(Error::CorruptGame {
                        offset: 2,
                        kind: CorruptGameKind::UnexpectedEnd,
                    })
                ),
                "{result:?}"
            );
        }
    }

    #[test]
    fn test_decode_without_comments() {
        let record = record_with_tags(&[]);
        let game = decode_record(&record, GAME_DECODE_TAGS);
        assert_eq!(game.moves[1].san, "e4");
        assert_eq!(game.moves[1].comment, None);
    }

    #[test]
    fn test_decode_start_reads_the_start_position() {
        let mut tags = vec![245, 10];
        tags.extend(b"2022.01.02");
        let mut record = tags.clone();
        record.extend([0, 0]);
        let mut game = Game::new();
        game.decode_start(&mut ByteBuffer::from_slice(&record))
            .unwrap();
        assert_eq!(game.start_position, None);
        // The tags aren't stored, but the event date is read.
        assert!(game.tags.is_empty());
        assert_eq!(game.event_date, Some(Date::from_string("2022.01.02")));

        let fen = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";
        let mut record = tags;
        record.extend([0, 1]);
        record.extend(fen.as_bytes());
        record.push(0);
        let mut game = Game::new();
        game.decode_start(&mut ByteBuffer::from_slice(&record))
            .unwrap();
        assert_eq!(
            game.start_position.as_ref().map(super::fen),
            Some(fen.into())
        );
    }

    #[test]
    fn test_every_nag_survives_export_and_import() {
        for nag in 1..=u8::MAX {
            let mut game =
                crate::pgn::parse_single_game("[Event \"x\"]\n\n1. e4 e5 2. Nf3 *\n").unwrap();
            // The node after the start marker and e4 is e5.
            game.moves[2].nags = vec![nag];
            let pgn = game.to_pgn();
            assert!(pgn.is_ascii(), "${nag}: {pgn}");
            let reread = crate::pgn::parse_single_game(&pgn).unwrap();
            assert!(reread.warnings.is_empty(), "${nag}: {pgn}");
            assert_eq!(reread.moves[2].nags, [nag], "${nag}: {pgn}");
            let nags = reread
                .moves
                .iter()
                .map(|node| node.nags.len())
                .sum::<usize>();
            assert_eq!(nags, 1, "${nag}: {pgn}");
        }
    }

    #[test]
    fn test_nags_without_a_readable_symbol_are_written_as_numbers() {
        let mut game =
            crate::pgn::parse_single_game("[Event \"x\"]\n\n1. e4 e5 2. Nf3 *\n").unwrap();
        game.moves[2].nags = vec![14, 20, 40, 41, 45, 145, 0];
        let pgn = game.to_pgn();
        assert!(
            pgn.contains("1. e4 e5 += +-- $40 $41 $45 $145 2. Nf3"),
            "{pgn}"
        );
    }

    #[test]
    fn test_nag_to_symbol() {
        assert_eq!(nag_to_symbol(1), "!");
        assert_eq!(nag_to_symbol(2), "?");
        assert_eq!(nag_to_symbol(3), "!!");
        assert_eq!(nag_to_symbol(4), "??");
    }
}
