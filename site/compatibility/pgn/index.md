---
title: "PGN compatibility"
description: "How PGN import and export compare with SCID vs. PC 4.26: the summary of differences, the general rules, and the warnings."
permalink: compatibility/pgn/index.html
eleventyNavigation:
    key: "PGN compatibility"
    parent: "Compatibility"
    order: 4
---
This page and the pages below it list how `scidtopgn` reads PGN notation that isn't standard, and compares each case with SCID. It links to the code of SCID vs. PC 4.26 (SourceForge r3570, as [Sources and verification](/format/sources/) explains). It uses three PGN terms: SAN (standard algebraic notation) is how moves are written, such as `Nf3` or `exd5`. FEN is the notation for a position, used by the `FEN` tag to set a game's start position. A NAG (numeric annotation glyph) is an annotation written as `$n`, such as `$1` for a good move, or as a symbol, such as `!`. In this section, "SCID" means the PGN parser of SCID vs. PC 4.26, [`PgnParser::ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1224), which both of its importers use: `pgnscid`, and the import of the program itself, `sc_base import`. They differ from each other, and from the C++ reference converter in `scid-cpp/src/main.cpp`, in what they do around the parser:

| | `pgnscid` | `sc_base import` | Reference converter |
| --- | --- | --- | --- |
| A game for which the parser reports an error, such as one without a result | Stores it | Stores it | Skips it |
| Text before a game | Keeps it, unless run with an option | Ignores it | Keeps it |
| A `PlyCount` tag | Drops it | Keeps it | Keeps it |
| Text that isn't UTF-8 | Detects its encoding, and converts it, apart from the names of tags other than the seven standard ones | The same, but stores the bytes of a file that starts with a UTF-8 byte order mark | Stores its bytes |
| A UTF-8 byte order mark | Reads it and the rest of the line, such as a tag, as text before the game | Skips it, importing from a file | As `pgnscid` |
| The parser's messages | In a `.err` file | Returns them | Doesn't print them |
| Code | [`SetPreGameText`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l184), [`AddIgnoredTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l188), [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l191), [`PgnParser::Init`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l62) | [`PgnParser::Reset`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l72), [`IgnorePreGameText`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1669), [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1672) | [`main.cpp`](https://github.com/intermezzo-chess/scidtopgn/blob/main/scid-cpp/src/main.cpp) |

[`PgnParser::ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1224) calls [`PgnParser::DoCharsetConversion`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1350) when the detector finds an encoding other than UTF-8. The reference converter's copy of the sources has the same code, but replaces the detector and the converter with the stubs in [`charset.h`](https://github.com/intermezzo-chess/scidtopgn/blob/main/scid-cpp/scid/charset.h), whose detector always finds UTF-8, so nothing is converted. Its `pgnparse.cpp` differs from 4.26's only in which headers it includes, and its `position.cpp` is the same.

Each case is marked **Same** or **Differs** in its **Comparison** column. "Same" means `scidtopgn` reads the input and stores the game the way SCID does, apart from the [general differences](#general-differences). **It doesn't mean that the game comes back unchanged when `scidtopgn` exports it to PGN.** Export writes moves in canonical SAN and can drop parts of the game, as [Export and round trips](/compatibility/pgn/export/) explains. Each difference also says what changes for someone moving from SCID, and why `scidtopgn` behaves that way.

The case numbers match [#37](https://github.com/intermezzo-chess/scidtopgn/issues/37). Most cases are games in [`tests/data/notation.pgn`](https://github.com/intermezzo-chess/scidtopgn/blob/main/tests/data/notation.pgn), where each game's `Event` tag starts with the case number. Both programs' behavior was checked by running them on that file (see [How SCID's behavior was checked](/compatibility/testing/#how-scid-s-pgn-import-behavior-was-checked)).

## Summary of differences

`scidtopgn` reads input that SCID reads incorrectly or rejects:

- **#8d** `a8b`, a lowercase bishop promotion without `=`, is read as `a8=B`. SCID rejects the move.
- **#9** `a8=n` promotes to a knight. SCID promotes to a queen and warns.
- **#15** `00` and `000` are castling. SCID drops them as move numbers, without a message.
- **#22** A piece move with `-+` or `-/+` attached, such as `Bb5-+`, is read with its annotation. SCID drops the move, and usually fails at the next one.
- **#22c** `e4--+` and `e4->` are read with the symbol written, $21 and $41. SCID reads `e4--+` as $19 and fails at `e4->`.
- **#23** `e4~` is read with its annotation, `$13`. SCID fails at the move.
- A result inside a variation is skipped with a warning, and the whole game is imported. SCID ends the game at the result and reads the rest of the moves as text before the next game ([#60](https://github.com/intermezzo-chess/scidtopgn/issues/60)).
- `\"` and `\\` in a tag value are read as `"` and `\`, as the PGN standard specifies. SCID ends the value at its first `"`, and keeps `\\` as two backslashes (#60).
- A move right after a stray `]`, as in `]Bc5`, is read. SCID drops it (#60).
- A rating at the end of a player name is read even when SCID's tidying of the name's spacing changes its length, as in `Carlsen,Magnus (2850)`. SCID misses the rating then ([#43](https://github.com/intermezzo-chess/scidtopgn/issues/43)).

`scidtopgn` rejects or changes input where SCID guesses or produces a corrupt game:

- **A5b** A null move while in check is rejected. SCID plays it.
- **#2** A pawn capture without a rank that fits more than one capture is rejected as ambiguous. SCID plays the capture on the lowest rank.
- **#18** Castling with no rook on the board is rejected. SCID moves the king as if castling and produces a corrupt game.
- **#29** A game with a move that can't be read is skipped and reported. SCID keeps the game up to that move and adds an `{Error reading move: ...}` comment.
- **#31** Castling rights and en passant squares in a `FEN` that don't fit the position are dropped, with a warning. SCID keeps them. An en passant square where no capture is possible is dropped from the exported `FEN`, without a warning.
- **#32** A game with a `Variant` tag other than standard chess is rejected. SCID reads its moves as standard chess.
- A negative rating, such as `[WhiteElo "-5"]`, is no rating. SCID stores 4,000 (#43).

`scidtopgn` reports more:

- **#20** Playing `O-O` as `O-O-O` gives a warning. SCID doesn't warn.
- **#25** Every unknown symbol gives a warning, once the moves have started ([Warnings](#warnings)). SCID warns about most, but not about a word that starts with `D`, such as `Diagram`.
- **#27c** A result after the moves gives no warning when the game has no `Result` tag. SCID warns.
- **#27d** An unrecognized `Result` tag, such as `1-0 (time)`, gives a warning only when the result after the moves isn't `*`. SCID reads the tag as `1-0` and warns when the results differ.
- **#33** The CLI prints every warning, unless run with `--quiet`, and `--log` also writes them to a file. `pgnscid` writes them to a file, and the reference converter doesn't print them.
- A NAG after a move's first 7 is dropped with a warning. SCID drops it without a message ([#57](https://github.com/intermezzo-chess/scidtopgn/issues/57)).

PGN export:

- **#34** Each NAG is exported as the symbol SCID writes when both SCID and `scidtopgn` read it back as the same NAG, and as `$n` otherwise. SCID writes some NAGs as symbols it can't read back, such as `→` for $40.
- **#38** Variations, NAGs, and comments are exported where SCID exports them, with the spacing of the PGN standard's export format, such as `1. e4 ! (1. d4)`. SCID writes `1.e4! ( 1.d4 )`.
- `"` and `\` in tag values are exported as `\"` and `\\`, as the PGN standard specifies. SCID imports such a game, but reads `\\` as two backslashes and ends the value at `\"` (#60).

Text before and between games ([#41](https://github.com/intermezzo-chess/scidtopgn/issues/41)):

- Text before a game, including moves with no tags, is kept as the comment before the game's first move, as in `pgnscid`. SCID's own import ignores it. `;`, `%`, and `{...}` lines between games are skipped, where `pgnscid` keeps them in the text. A line starting with `[` that isn't a tag is reported as a failed game, where SCID logs an error and ignores it. A `[` after a result on the same line is text, where SCID reads it as a tag. See [Text before and between games](/compatibility/pgn/tags-and-text/#text-before-and-between-games).

**#28:** a game whose moves don't end with a result is imported with a warning, with the `Result` tag's result, or `*` without one. SCID's importers store it too, with a message in their log. The reference converter skips it. This isn't a difference from SCID, apart from [where the next game's tags are recognized](/compatibility/pgn/tags-and-text/#text-before-and-between-games) ([#157](https://github.com/intermezzo-chess/scidtopgn/issues/157)).

Other known differences, which these cases don't cover, are listed in [Known differences outside these cases](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases).

## General differences

These apply to every case below.

- **A move that can't be read.** SCID keeps the game up to that move and adds the comment `{Error reading move: ...}`. `scidtopgn` skips the game and reports which game and move failed (#29). When this section says that SCID rejects a move, SCID still keeps the game up to that move.
- **Warnings.** SCID's parser logs warnings. `pgnscid` writes them to a `.err` file, `sc_base import` returns them, and the reference converter doesn't print them. The CLI prints each warning, unless run with `--quiet`, and `--log` also writes them to a file (#33). See [Warnings](#warnings).
- **Canonical SAN.** `scidtopgn` stores and exports the SAN it generates, with `O-O`, `=` before a promotion piece, `x` for a capture, and check and mate signs only when they are correct. SCID does the same.
- **Where annotations attach (#38).** As in SCID, a NAG or comment attaches to the move it follows, in the main line and in variations. An annotation symbol attaches the same way as the `$n` NAG it stands for. Both products also handle these cases the same way:
  - A NAG or comment after a variation's `)` attaches to the move the variation replaces. In `1. e4 (1. d4) $1`, `$1` is on `1. e4`.
  - A comment before the first move of the game, or right after a variation's `(`, is kept at the start of the game or variation, and exported there.
  - Several comments after one move are joined into one, with a space between them unless the first is empty or ends in whitespace. `1. e4 {a} {b}` stores `a b`.
  - A `;` comment on a line between tags is ignored.
  - **A NAG before the first move of the game or of a variation is dropped, without a warning.** In `$1 1. e4 ($2 1. d4)`, neither NAG is kept. SCID keeps such a NAG in memory, but it neither saves it to the database nor exports it, so the result is the same.
  - `$0` means no annotation, and isn't stored.
  - **A move keeps at most 7 NAGs ([#57](https://github.com/intermezzo-chess/scidtopgn/issues/57)).** SCID holds a move's NAGs in an array of 8 that ends with a 0, so it keeps the first 7 and drops the rest. `scidtopgn` does the same, and warns about each NAG it drops. NAGs from `$n`, from symbols attached to the move or written on their own, and after a variation's `)` count toward one limit, in the order they appear. In `1. e4 $1 $2 $3 $4 $5 $6 $7 $8 $9`, `1. e4` keeps NAGs 1 to 7, with a warning each for `$8` and `$9`. `$0` isn't counted or warned about. A game read from a SCID database also keeps the first 7 NAGs of each move, without a warning, as SCID does. The library's `MoveNode::nags` documents the limit.
- **A `{...}` comment between tags.** `scidtopgn` ignores it and reads one game. SCID reads the tags before it as a game without moves, logs `PGN header '[' seen inside game`, and starts another game at the next tag, so the tags are split between two games. SCID's importers store both, and the reference converter skips the first.
- **Variation limits ([issue 4](https://github.com/intermezzo-chess/scidtopgn/issues/4)).** A game with variations nested more than 100 levels deep, or with more than 255 variations of one move, is rejected with an error, whether it is read from PGN or from a SCID database. Reading and writing a game recurse once per level of nesting, so deeper nesting could overflow the stack. SCID has no limit on nesting. It counts a move's variations in a byte, which wraps: of 256 variations it keeps none, and of 257, one.
- **Tag and name lengths ([#53](https://github.com/intermezzo-chess/scidtopgn/issues/53), [#82](https://github.com/intermezzo-chess/scidtopgn/issues/82)).** As in SCID, a tag whose name or value is longer than 255 bytes is dropped, whatever tag it is, and the rest of the game is imported. A dropped `White`, `Black`, `Event`, `Site`, or `Round` tag leaves `?`, and a dropped duplicate leaves the earlier value. SCID logs `Error reading tag`, and `scidtopgn` warns. A tag name longer than 240 bytes is cut to 240, as SCID cuts it. SCID cuts it when it reads the tag ([`Game::AddPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l763)), and `scidtopgn` when it stores the game. So two tags with the same long name are one tag in `scidtopgn`, with the later value, and two in SCID's record, which SCID reads back as one, with the later value. A tag value of exactly 255 bytes is kept, as in SCID, which [misreads it](/compatibility/#files-scid-refuses-or-misreads), and `scidtopgn` warns about each tag line that sets one, even if a later tag with the same name replaces it ([#150](https://github.com/intermezzo-chess/scidtopgn/issues/150)). It doesn't warn about a value stored as a name or in the index, such as `Event`, `White`, or `Date`, which SCID doesn't read with that buffer. Lengths count the bytes of the UTF-8 that is stored, after escapes are read, and after text that isn't UTF-8 is converted (`test_a_tag_value_of_255_bytes_is_kept_with_a_warning` and `test_a_value_255_bytes_after_conversion_warns` in `crates/scidtopgn/tests/test_pgn.rs`). Two things differ from SCID:
  - Both convert text that isn't UTF-8, which takes more bytes, but SCID checks the length before converting it ([`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312)), and `scidtopgn` after. `scidtopgn` drops a tag whose converted value is over 255 bytes. SCID keeps it. SCID doesn't convert the name of a tag other than the seven standard ones, and `scidtopgn` does. It means to cut a name to 255 bytes ([`NameBase::AddName`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l357)), which can leave part of a character, but doesn't terminate the cut name, so it can [stay longer](/format/sn4/encoding/). Another value is written with a length that has wrapped around ([`encodeTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4694)). Its remaining bytes are then read as more of the record ([`Game::DecodeTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4729)), which fails, or gives other tags without an error. From an `Annotator` of 200 Latin-1 `é`s, `pgnscid` 4.26 wrote a record that SCID can't decode. From one of 254 bytes that became 256, it wrote a record that SCID decodes with an empty `Annotator` and a tag that wasn't in the PGN.
  - A cut that would split a character ends before that character. SCID cuts in the middle of it.
  - A player name is [tidied](/compatibility/pgn/tags-and-text/#player-names-and-ratings), which adds a space after a comma that has none, so it is checked again once tidied and without its rating. A name over 255 bytes then is dropped in the same way. SCID writes the tidied name into its 256-byte buffer without checking its length (#43).
- **Tags of a game ([#155](https://github.com/intermezzo-chess/scidtopgn/issues/155)).** As in SCID, a game keeps tags of at most 40 names besides those with fields of their own: the seven standard tags, `ECO`, `EventDate`, `FEN`, and each player's first rating tag with a rating. A tag with one of those 40 names replaces its value, however many tags come before it. `scidtopgn` drops each tag with a new name after them, and warns about it. `pgnscid` 4.26 crashes at it: SCID checks the limit only with an assertion, which its normal build leaves out ([`Game::AddPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l763)). Import compares whole names, so two names that differ only after their first 240 bytes count as two, though they are stored as one.

**SCID's source:** tags and their lengths, [`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312); where annotations attach, [`PgnParser::ParseMoves`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1044), [`Game::AddVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l1036), and [`Game::AddNag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l560); what is stored, [`encodeVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4564); variations of a move, [`numVariations`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l147); comments between tags, [`PgnParser::ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1224).

## Warnings

A warning doesn't stop a game from being imported. The CLI prints each warning to stderr, in both `--on-error` modes, unless run with `--quiet`. With `--log`, it also writes each to that file. It prints them as `Warning: PGN game <number>, line <line>: <message>`. A game with warnings isn't counted as skipped, and warnings don't change the exit status. In the library, a game's warnings are in `Game::warnings`, as `PgnWarning` values with the game number, the line, and a `PgnWarningKind`.

A game that fails to parse is reported by its error only, without its warnings.

| Warning | When | Case |
| --- | --- | --- |
| `skipped unknown text "zz"` | Text in the moves that isn't a move, an annotation symbol, or a result, such as `zz`, `Diagram`, `B` on its own, or `nf3`. Also text after the annotation symbols attached to a move, as in `e4!x`, and each `}` or `]` outside a comment — before the first move as well as after one. Other characters skipped before the first move, such as `!` or `.`, stay silent: they are annotation symbols or move-number punctuation, not stray closers. | #12, #25, #60, #158 |
| `skipped result "1-0" inside a variation` | A result inside a variation, at any depth. The game goes on. | #60 |
| `"O-O" castles without the castling right` | Castling after the king or rook has moved and returned, or when the `FEN` gives no castling right. | #16 |
| `read "O-O" as O-O-O because only queenside castling is legal` | `O-O` when only queenside castling is legal. | #20 |
| `dropped castling rights "KQkq" from the FEN because they don't fit the position` | Castling rights in the `FEN` without the king or rook on its original square. | #31 |
| `dropped en passant square e3 from the FEN because no pawn could have just moved past it` | An en passant square in the `FEN` that no pawn could have just moved past. | #31 |
| `the result 0-1 after the moves replaces the Result tag 1-0` | The result after the moves differs from the `Result` tag. A tag `scidtopgn` doesn't recognize, such as `1-0 (time)`, counts as `*`, so it gives this warning only when the moves end with another result. | #27 |
| `the moves don't end with a result, so the Result tag 1-0 is used` | The moves end at the next game's tags, or at the end of the input, without a result. | #28a, #28b |
| `the moves don't end with a result, and there is no Result tag` | The same, in a game with no `Result` tag. The game's result is `*`. | #28c |
| `dropped tag "Annotator" because its value is 300 bytes, more than 255` | A tag whose value is longer than 255 bytes, or a player name longer than 255 bytes once tidied and without its rating. The tag is dropped. SCID drops it too, except for a name that only [tidying](#general-differences) or conversion makes too long. | #53, #43 |
| `dropped a tag because its name is 300 bytes, more than 255` | A tag whose name is longer than 255 bytes. The tag is dropped, as in SCID. | #53 |
| `read rating "4500" in tag "WhiteElo" as 4000, the highest rating SCID stores` | A rating above 4,000 in a rating tag, or at the end of a player name, for which the warning names the `White` or `Black` tag. 4,000 is used, as in SCID. | #43 |
| `kept tag "Custom" with a value of 255 bytes, which SCID vs. PC 4.26 can misread` | A tag stored with a value of exactly 255 bytes, the most the format holds. The tag is kept, and `pgnscid` writes the same record without a message, but SCID vs. PC 4.26 overruns a buffer when it reads the value back, and can lose the tag's name. Given for each tag line with such a value, even one a later tag with the same name replaces. Not given for a value stored as a name or in the index, such as `Event` or `White`, nor by `Database::add_game` or `Database::update_game`. See [Files SCID refuses or misreads](/compatibility/#files-scid-refuses-or-misreads). | #150 |
| `dropped tag "Extra40" because a game keeps at most 40 tags besides those SCID stores in its index` | A tag with a new name once the game has tags of 40 names besides those with fields of their own. The tag is dropped. A tag with one of those names still replaces its value, without a warning. `pgnscid` crashes at such a tag. See [General differences](#general-differences). | #155 |
| `dropped NAG $8 because a move keeps at most 7` | A NAG after the first 7 on a move. The NAG is dropped, as in SCID, which drops it without a message. | #57 |
| `read text that isn't UTF-8 as Windows-1252` | The game's text, including text before it that is kept as its first comment, has bytes that aren't valid UTF-8. Those bytes are read as Windows-1252. Given once per game, on the first line with such bytes. In the library, only `PgnParser::from_bytes` and `PgnParser::from_reader` read such input; the CLI uses `from_reader`. | #42 |

**SCID's source:** [`PgnParser::LogError`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l181).
