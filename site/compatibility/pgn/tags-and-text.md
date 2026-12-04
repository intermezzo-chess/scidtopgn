---
title: "Tags, names, ratings, and text handling"
description: "Results, start positions, text between games, comments, tag values, player names, and ratings, compared with SCID vs. PC 4.26."
permalink: compatibility/pgn/tags-and-text/index.html
eleventyNavigation:
    key: "Tags, names, ratings, and text handling"
    parent: "PGN compatibility"
    order: 2
---
## Results and the start position

| # | Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- | --- |
| 26a to 26d | Other result notation | `1:0`, `0:1`, `1/2`, `1/2:1/2` | Results | Results | Same |
| 27a | Result after the moves differs from the `Result` tag | `[Result "1-0"]`, moves end `0-1` | Uses `0-1` and logs `Result did not match the header result` | Uses `0-1`, with a warning | Same |
| 27b | `*` after the moves with a `Result` tag | `[Result "1-0"]`, moves end `*` | Uses `*` and logs the mismatch | Uses `*`, with a warning | Same |
| 27c | Result after the moves with no `Result` tag | moves end `1-0` | Uses `1-0` and logs the mismatch | Uses `1-0`, without a warning | **Differs** (warning) |
| 27d | `*` after the moves with an unrecognized `Result` tag | `[Result "1-0 (time)"]`, moves end `*` | Reads the tag as `1-0`, uses `*`, and logs the mismatch | Uses `*`, without a warning, since it reads the tag as `*` | **Differs** (warning) |
| 28a | No result before the next game | `1. e4 e5` followed by `[Event ...]` | Logs `PGN header '[' seen inside game (result missing ?)`, and stores the game with the `Result` tag's result | Imports the game with the `Result` tag's result, with a warning | Same |
| 28b | No result at the end of the input | `1. e4 e5` at the end of the file | Logs `End of input reached in game (result missing ?)`, and stores the game with the `Result` tag's result | Imports the game with the `Result` tag's result, with a warning | Same |
| 28c | No result after the moves and no `Result` tag | `1. e4 e5` followed by `[Event ...]` | Stores the game with the result `*`, with a message as in #28a | Imports the game with the result `*`, with a warning | Same |
| 29 | A move that can't be read | `2. Nf6` | Keeps `1. e4 e5 {Error reading move: Nf6}` | Skips the game and reports it | **Differs** |
| 30 | `[SetUp "1"]` without `FEN` | | Standard start, without a warning | Standard start, without a warning | Same |
| 31a | `FEN` castling rights that don't fit | `4k3/8/8/8/8/8/8/4K3 w KQkq -` | Keeps `KQkq` | Drops them, with a warning | **Differs** |
| 31b | `FEN` en passant square that doesn't fit | `4k3/8/8/8/8/8/8/4K3 w - e3` | Keeps `e3` | Drops it, with a warning | **Differs** |
| 31c | `FEN` en passant square with no capture possible | `4k3/8/8/8/4P3/8/8/4K3 b - e3` | Keeps `e3` | Keeps it while reading, but exports the `FEN` without it, without a warning | **Differs** |
| 32 | `Variant` tag other than standard chess | `[Variant "Chess960"]` | Reads the moves as standard chess | Rejects the game | **Differs** |

A `FEN` tag sets the start position with or without `SetUp`, in both products.

**#27c: no `Result` tag.** *What changes:* no warning. *Why:* without a `Result` tag there is nothing to contradict, so the result after the moves is simply the game's result.

**#27d: an unrecognized `Result` tag.** *What changes:* no warning when the moves end with `*`. *Why:* SCID reads a `Result` tag by its first characters, so `1-0 (time)` is `1-0`. `scidtopgn` reads only the four PGN results, and `½-½` as `1/2-1/2`, so it treats the tag as `*`, which agrees with the moves. Reading tags like SCID does is listed in [Known differences outside these cases](#known-differences-outside-these-cases).

**#28: no result after the moves.** SCID's parser reports an error for such a game, but its importers store it with what was read. The reference converter skips it, and earlier versions of this document took that for SCID's behavior. `scidtopgn` prints a warning with the game's number and the result it used. A tag line indented with whitespace other than spaces and tabs, such as a vertical tab, still ends the game and starts the next one ([#157](https://github.com/intermezzo-chess/scidtopgn/issues/157)).

**#29: a move that can't be read.** *What changes:* SCID imports the start of the game and marks the bad move with a comment. `scidtopgn` imports none of the game, and reports the game number, its first line, and the move. With `--on-error abort`, the import stops. *Why:* [#26](https://github.com/intermezzo-chess/scidtopgn/issues/26) chose to report such games rather than store part of a game that looks complete.

**#31a, #31b: castling rights and en passant squares that don't fit.** *What changes:* the stored and exported `FEN` doesn't have them, and a warning says what was dropped. *Why:* shakmaty can't represent a position with castling rights for a rook that isn't there, or an en passant square no pawn just moved past. Keeping them could also make an illegal castle or en passant capture legal.

**#31c: en passant square with no capture possible.** *What changes:* the exported `FEN` has `-` instead of the en passant square. *Why:* `scidtopgn` writes an en passant square only when an en passant capture is legal, so the same position always has the same `FEN`. Nothing is lost: a square no capture can use doesn't affect the game. There is no warning, for that reason.

**#32: `Variant` tag.** *What changes:* games in other variants, such as Chess960, are skipped and reported instead of being read as standard chess. *Why:* reading them as standard chess gives wrong moves or fails partway through. Chess960 is [#14](https://github.com/intermezzo-chess/scidtopgn/issues/14). `Variant` values that mean standard chess are accepted: `Standard`, `Chess`, `Normal`, and Lichess's `From Position`.

**SCID's source:** [`PgnParser::ParseMoves`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1044), [`strGetResult`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l1141), [`Position::ReadFromFEN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2850), [`Position::PrintFEN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l3013); storing after an error, [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l191) and [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1672).

## Text before and between games

As in SCID, a game starts at its first tag line: a line whose first character other than whitespace is `[`. For SCID, whitespace is ASCII. `scidtopgn` also allows other Unicode whitespace before the first game's `[`, such as a no-break space, where SCID's importers don't read the line as a tag, and import no game from it. This is how the CLI and the `PgnParser` iterator read a file of games. `parse_single_game` and `PgnParser::parse_game` read one game, and read a game without tags, or text before the tags, as moves. Where a game without a result ends, and where reading resumes after a failed game, a tag line is recognized with any whitespace before its `[`, as text before a game does, so a game without a result ends at a tag line indented with a vertical tab or form feed, and the game it starts is imported ([#157](https://github.com/intermezzo-chess/scidtopgn/issues/157)). SCID stores both games as well. Everything before that line, from the start of the input or from the previous game's result, is text, and the text is kept as the comment before the game's first move. `pgnscid` keeps it too, unless it is told not to, and the **SCID** column below is what it does. SCID's own import, `sc_base import`, ignores all such text. These cases were added by [#41](https://github.com/intermezzo-chess/scidtopgn/issues/41).

| Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- |
| Text before the first game | `Downloaded from example.org.` above `[Event ...]` | Keeps it as the comment before the first move | Keeps it as the comment before the first move | Same |
| Text between games | `Round 2 starts here.` after a game's result, on the same line or below it | Keeps it as the comment before the next game's first move | Keeps it as the comment before the next game's first move | Same |
| Moves with no tags | `1. c4 c5 *` above `[Event ...]` | Keeps them as text, as above | Keeps them as text, as above | Same |
| Text or moves after the last game | `The end.` at the end of the input | Drops it, without a message | Drops it, without a message | Same |
| Text and a comment before the first move | `Notes` above the tags, then `{Intro} 1. e4` | Joins them with the line breaks left at the end of the text: none as in the example, so `Notes Intro`, and one if a blank line comes before the tags | `Notes Intro` | **Differs** |
| Blank lines and spaces around the text | Blank lines after the text, spaces at the end of a line | Drops blank lines before the text, and keeps the spaces and all but one line break at its end | Drops blank lines before and after the text, and the spaces at the end of each line and before text after a result | **Differs** |
| Long text | Text of 16,000 bytes or more | Keeps lines while the text stays under 16,000 bytes, and drops the others without a message. Reads a longer line in pieces | Keeps all of it | **Differs** |
| Comments between games | `; note`, `% note`, or `{note}` on its own line | Keeps each line in the text as written, with its `;`, `%`, or braces | Skips them | **Differs** |
| A line starting with `[` that isn't a tag | `[Note: see below]` above `[Event ...]` | Logs `Error reading tag` and reads the next tags into the same game | Reports a failed game, so the next game's number is one higher, and the next game's tags start that game ([#157](https://github.com/intermezzo-chess/scidtopgn/issues/157)) | **Differs** |
| A `[` after a result or a comment on the same line | `1-0 [Round 2 notes]` | Reads it as a tag. If it isn't one, logs `Error reading tag` | Keeps it as text, like other text after a result | **Differs** |

Lines inside the text, including blank lines, are joined by line breaks. Text that is only whitespace isn't stored. Text after a game that fails to parse is skipped with that game, so it isn't attached to the next game. Before #41, `scidtopgn` read text before a game as the moves of a game, which failed and was reported as an extra game. It also imported moves with no tags as a game, so a file of games without tags now imports no games, as in SCID.

**Text and a comment before the first move.** *What changes:* the text and the comment are always joined with a space, where SCID keeps the line breaks after the text but one. *Why:* `scidtopgn` joins every comment it stores in one place the same way, as [Where annotations attach](/compatibility/pgn/#general-differences) describes.

**Blank lines and spaces around the text.** *What changes:* the stored comment has no blank lines at its ends, and no spaces at the end of its lines. Spaces at the start of a line are kept, as in SCID. *Why:* they come from the layout of the file, not from the text.

**Long text.** *What changes:* text that SCID would cut short is kept in full. A `{` or `}` in it is exported as `(` or `)` ([Export and round trips](/compatibility/pgn/export/)). *Why:* SCID reads the text into buffers of `MAX_COMMENT_SIZE`, 16,000 bytes, in `pgnparse.cpp`. It adds a line if the text so far, with its line breaks, and the line are together under 16,000 bytes, and drops it otherwise. A line of more than 15,999 bytes is read in pieces, each treated as a line, which can split a UTF-8 character: from a line of 8,100 `é`s, `pgnscid` 4.26 stored only U+FFFD. `scidtopgn` reads the text without a fixed buffer, so it doesn't drop part of it without saying so.

**Comments between games.** *What changes:* they aren't kept in the text. *Why:* `;` and `{...}` are comments in PGN, and a `%` line is an escape for other programs. `scidtopgn` skipped them between games before #41 and still does. Reading a brace comment as a comment also keeps a line starting with `[` inside it from starting a game.

**A line starting with `[` that isn't a tag.** *What changes:* the line is reported as a failed game instead of being logged and ignored, and the next game is still imported. *Why:* a failed header ends at its malformed line when that line isn't a tag at all and no tag of the header has been read yet — the tag parser reads no tag out of it — so the first well-formed tag after it starts a new game. Once a tag has been read, a malformed line is part of the failed header however the tag parser reads it: word count or quote placement alone doesn't reopen its remaining tags as a new game. A line with one of the PGN standard's tag names is a broken tag however its value reads — with its quotes missing around a multiword value, or its opening quote glued to the name — even as the first tag, before any tag of the header has been read. A broken tag doesn't end the header: its remaining tag lines are the failed game's own, and are skipped with it. A broken tag after the header ended starts a broken header instead: its remaining tags and moves are skipped with the failed game. A tag line is recognized with any whitespace before its `[`, as text before a game does, so a game without a result also ends at a tag line indented with a vertical tab or form feed, instead of failing at the `[` and skipping to the end of the input. Before #157, recovery skipped every line starting with `[` after a failure in the tags, so the next game's tags went with the failed game, and a tag line indented with anything but spaces and tabs wasn't a tag line at all.

**A `[` after a result or a comment on the same line.** *What changes:* it is text, so `1-0 [Event "B"]` doesn't start a game, and `1-0 [Round 2 notes]` isn't reported as a failed game. *Why:* `scidtopgn` starts a game only at a tag line, as it does where a game without a result ends and where it resumes after a failed game. Before #41, `scidtopgn` read the `[` as a tag, as SCID does.

**SCID's source:** [`PgnParser::ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1224), [`PgnParser::GetLine`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l198), [`IgnorePreGameText`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1669).

## Comments, tag values, results in variations, and stray brackets

These cases were added by [#60](https://github.com/intermezzo-chess/scidtopgn/issues/60).

| Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- |
| Whitespace in a comment | `{  line one⏎   line two  }` | `line one line two` | `line one line two` | Same |
| `\"` in a tag value | `[Event "a \"b\" c"]` | `a \` | `a "b" c` | **Differs** |
| `\\` in a tag value | `[Site "x\\y"]` | `x\\y` | `x\y` | **Differs** |
| `\` before another character in a tag value | `[Site "C:\games"]` | `C:\games` | `C:\games` | Same |
| A tag value that ends with `\"` | `[Annotator "a \"]` | `a \` | Skips the game and reports `Unterminated string` | **Differs** |
| A result inside a variation | `1. e4 (1. d4 1-0) 1... e5 2. Nf3 *` | Ends the game with `1. e4 (1. d4) 1-0`, without saying that the result was inside a variation. `) 1... e5 2. Nf3 *` becomes the comment before the next game's first move. | Skips `1-0` with a warning, and imports `1. e4 (1. d4) e5 2. Nf3 *` | **Differs** |
| A result inside a variation that isn't closed | `1. e4 (1. d4 1-0` followed by `[Event ...]` | Keeps `1. e4 (1. d4) 1-0` | Skips the game and reports `Unexpected '['` | **Differs** |
| A long comment in the moves | 17,000 `a`s in braces | Keeps the first 15,999 bytes, without a message | Keeps all of it, up to the [record size](/compatibility/differences/#limits-shared-with-scid) | **Differs** |
| A `}` outside a comment | `1. e4 } e5` | Skips it and logs `"}" seen outside a comment`, once per game | Skips it, with a warning for each | Same |
| A `]` in the moves | `1. e4 ] e5` | Skips it and logs `Unexpected symbol: ]` | Skips it with a warning | Same |
| A move right after a `]` | `]Bc5` | Drops the move and logs `Unexpected symbol: ]Bc5` | Skips the `]`, with a warning once the moves have started, as [Warnings](/compatibility/pgn/#warnings) describes, and plays `Bc5` | **Differs** |
| A NUL byte in a comment | `1. e4 {a\0b} e5 {c} *` | Ends the comment at the NUL, so `e4` keeps `a` and `e5` keeps `c` | Ends the comment at the NUL, so `e4` keeps `a` and `e5` keeps `c`, with a warning | Same |

In a comment, each run of whitespace, including line breaks, becomes one space, and whitespace at the ends is dropped, as in SCID. Whitespace means what C's `isspace` matches: space, tab, line feed, carriage return, vertical tab, and form feed. Other characters, such as a no-break space, are kept. A NUL ends the comment, as in SCID, as **A NUL byte in a comment** below describes. A comment of only whitespace is empty, as `{}` is. This applies to comments in the moves and after the tags, not to [text before a game](#text-before-and-between-games), which keeps its line breaks. Before #60, `scidtopgn` kept a comment's whitespace as written.

**A NUL byte in a comment.** *What changes:* the comment ends at the NUL, and the text after it is dropped, with a warning. *Why:* PGN doesn't allow a NUL, and the record ends each comment with a NUL, so keeping the text after it would move every later comment one place when the game is read back. SCID ends the comment at the NUL. The same applies to text before a game, and no write stores a comment with a NUL, whether the game comes from PGN or from the library. Before #161, `scidtopgn` kept the NUL, so `1. e4 {a\0b} e5 {c} *` read back as `1. e4 {a} 1... e5 {b}` and lost `c`.

**`\"` and `\\` in a tag value.** *What changes:* `\"` is read as `"`, so the value doesn't end there, and `\\` is read as one backslash. *Why:* these are the PGN standard's escapes, and other PGN programs write them. SCID ends the value at its first `"`, so it cuts off `a "b" c` after `a \`. A `\` before any other character is kept, as in SCID, so a value such as `C:\games`, written without escapes, reads the same in both. Before #60, `scidtopgn` dropped that `\`.

**A tag value that ends with `\"`.** *What changes:* a game that SCID imports is skipped and reported. *Why:* under the PGN standard, `\"` doesn't end the value, so the value has no end. `scidtopgn` doesn't guess where it ends.

**A result inside a variation.** *What changes:* the game is imported in full, with the result after the main line, and a warning names the skipped result. *Why:* SCID ends the game at the first result at any depth. It drops the rest of the main line and keeps it as text before the next game, so both games change. A result can't end a variation, so skipping it loses nothing. Before #60, `scidtopgn` skipped the game with `Unterminated variation`.

**A result inside a variation that isn't closed.** *What changes:* the game is skipped and reported. *Why:* skipping the result leaves the variation open, so the game fails at the next game's tags as any unclosed variation does.

**A long comment in the moves.** *What changes:* a comment that SCID would cut short is kept in full. *Why:* SCID reads it into a buffer of `MAX_COMMENT_SIZE` bytes. `scidtopgn` has no fixed buffer.

**A move right after a `]`.** *What changes:* the move is played instead of dropped. *Why:* SCID reads the `]` and the text after it as one unknown symbol. `scidtopgn` reads a `]` on its own, as it reads a `}`, so the move after it is read either way. Since #158, a `]` or `}` before the first move warns too, as one after a move does; other characters skipped before the first move, such as `!` or `.`, stay silent, because they are annotation symbols or move-number punctuation, not stray closers.

**SCID's source:** [`PgnParser::GetComment`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l512), [`strSingleSpace`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l734), [`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312), [`PgnParser::ParseMoves`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1044), [`PgnParser::GetGameToken`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l785).

## Player names and ratings

These cases were added by [#43](https://github.com/intermezzo-chess/scidtopgn/issues/43). Before #43, `scidtopgn` stored player names as written, read a rating only from `WhiteElo` and `BlackElo`, and exported every rating as `WhiteElo` or `BlackElo`.

As SCID's `standardPlayerName` does, the value of a `White` or `Black` tag is tidied: spaces at the start are dropped, each comma that something other than a comma follows gets exactly one space after it, so `A,,B` is `A,, B`, and spaces and tabs at the end are dropped. Other characters, including other spaces, are kept. This gives the PGN standard's `Surname, Given name` form, so `Carlsen,Magnus` and `Carlsen, Magnus` are one player. Other tags aren't tidied.

Names that the tidying above leaves keep their control characters other than NUL, as in SCID ([#142](https://github.com/intermezzo-chess/scidtopgn/issues/142)): a control character inside a name, one at its start, and one at its end are stored as written, and export writes them as SCID does, apart from a line feed, which it writes as a space ([#153](https://github.com/intermezzo-chess/scidtopgn/issues/153)). The exception is a tab at the end, which that tidying drops with the trailing spaces: a `White` value of `A` followed by a tab is stored as `A`, and a name that is only a tab is stored as an empty string. A name whose remaining characters are all control characters is stored as written, and names that differ only by control characters stay different players. A NUL in a tag value is kept, where SCID drops the tag and logs `Error reading tag`, so the player is `?`. So is a carriage return, in any tag, where SCID ends the tag's line there ([`PgnParser::GetLine`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l198)), and drops it in the same way. A tag value in a PGN file can't contain a line feed, which is an error in both. This is the tidying of a `White` or `Black` tag read from a PGN file: names read from a stored `.sn4` name file are kept as the file stores them, with no filtering or trimming, as [Reading](/compatibility/#reading) describes. The same holds for `Event`, `Site`, and `Round` names, which import stores as written.

A rating is read from three places, as SCID's `ExtractPgnTag` reads it:

- **A rating tag**: `White` or `Black` followed by one of SCID's kinds of rating, `Elo`, `Rating`, `Rapid`, `ICCF`, `USCF`, `DWZ`, or `ECF`, such as `WhiteUSCF`. The name must match exactly.
- **`WhiteElo` and `BlackElo`**, which are rating tags of the kind `Elo`.
- **The end of a player name**: a space, `(`, four ASCII digits, and `)`, after at least one other character, as in `Carlsen, Magnus (2850)`. It is removed from the name, and spaces and tabs left at the end are dropped. Its kind is `Elo`.

The first rating tag with a rating sets the player's rating and its kind. Later rating tags are kept as ordinary tags. A rating in a name replaces any rating read before it. A tag's value is read as SCID's `strtoul` reads it: after any whitespace and a `+`, the digits up to the first other character. A value of 0, or with no digits, such as `?`, sets no rating, and the tag is dropped. A rating above 4,000 is stored as 4,000, with a warning. The index entry stores each rating's kind, and export writes the rating with it, such as `[WhiteUSCF "2400"]`, as SCID does. A rating tag kept as an ordinary tag is exported too, unless reading the export back would change the player's rating with it: when it has the same name as the player's exported rating tag, or when the player has no rating.

| Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- |
| Spacing in a player name | `Carlsen,Magnus`, ` Doe,John`, `Anand,  V` | `Carlsen, Magnus`, `Doe, John`, `Anand, V` | The same | Same |
| A space before a comma, or a final comma | `Doe , John`, `Carlsen,` | Kept | Kept | Same |
| Dutch name prefixes | `van der Wiel`, `Van Der Sterren`, `van Wely` | `Van der Wiel`, `Van der Sterren`, `Van Wely` | Kept as written | **Differs** |
| Rating in a player name | `Carlsen, Magnus (2850)` | `Carlsen, Magnus`, Elo 2850 | The same | Same |
| Names that don't end in a rating | `Smith (GM)`, `(123)`, `X (123)`, `(2850)`, `Y (２８５０)` | Kept as written | Kept as written | Same |
| `(0000)` in a name | `B (0000)` | `B`, with no rating | The same | Same |
| Rating in a name after tidying changes its length | `Carlsen,Magnus (2850)`, `Kasparov (2851) ` | `Carlsen, Magnus (2850)` and `Kasparov (2851)`, with no rating | `Carlsen, Magnus` and `Kasparov`, Elo 2850 and 2851 | **Differs** |
| Two spaces before a rating in a name | `Carlsen  (2850)` | `Carlsen ` with a space at the end, Elo 2850 | `Carlsen`, Elo 2850 | **Differs** |
| A rating tag | `[WhiteUSCF "2400"]` | USCF 2400, exported as `WhiteUSCF` | The same | Same |
| Rating tags SCID doesn't know | `[WhiteUscf "2400"]`, `[BlackFIDE "2400"]` | Ordinary tags | Ordinary tags | Same |
| A second rating tag | `[BlackUSCF "2400"]` then `[BlackElo "2500"]` | USCF 2400, and `BlackElo` as an ordinary tag | The same | Same |
| A rating tag after a rating in the name | `[White "Kasparov (2851)"]` then `[WhiteElo "2700"]` | Elo 2851, and `WhiteElo` as an ordinary tag, exported as a second `WhiteElo` | Elo 2851, and `WhiteElo` as an ordinary tag, which isn't exported | **Differs** |
| A rating tag before `(0000)` in the name | `[WhiteUSCF "2400"]`, `[WhiteElo "2500"]`, then `[White "A (0000)"]` | No rating, and `WhiteElo` as an ordinary tag, exported, so reading the export back gives Elo 2500 | No rating, and `WhiteElo` as an ordinary tag, which isn't exported | **Differs** |
| A rating in the name after a rating tag | `[WhiteElo "2700"]` then `[White "X (2600)"]` | Elo 2600 | Elo 2600 | Same |
| A value with no rating | `[WhiteDWZ "?"]` then `[WhiteRating "2100"]` | Drops `WhiteDWZ`, and reads 2100 as the rating | The same | Same |
| Text after the digits, or whitespace and `+` before them | `"2100x"`, `" +2400"` | 2100, 2400 | 2100, 2400 | Same |
| A rating above 4,000 | `[BlackICCF "4001"]`, `A (4500)` | 4,000, and logs `rating too large` | 4,000, with a warning | Same |
| A negative rating | `[WhiteElo "-5"]` | 4,000, and logs `rating too large` | No rating | **Differs** |
| A rating of 2³² or more | `[WhiteElo "4294967297"]` | Wraps around, here to 1 without a message, where `unsigned long` has 64 bits. Below | 4,000, with a warning | **Differs** |

**Dutch name prefixes.** *What changes:* a name starting with `van`, `Van Der`, `Van Den`, or `Van De` keeps its capital letters as written. *Why:* SCID's `standardDutchName` writes these prefixes as `Van der`, `Van den`, and `Van de`, so that one player isn't stored under several spellings. The PGN standard doesn't ask for it, and it changes how the file spells the name, so `scidtopgn` doesn't do it.

**Rating in a name after tidying changes its length.** *What changes:* the rating is read from the name, and the name is stored without it. *Why:* SCID tidies the name and then looks for the rating where it would end in the name's length before tidying. When tidying added or removed a space, it looks in the wrong place and keeps the rating in the name. `scidtopgn` looks for the rating in the tidied name.

**Two spaces before a rating in a name.** *What changes:* the stored name has no space at its end. *Why:* SCID tidies the name before removing the rating, so a space before the rating is left at the end. `scidtopgn` drops it, as tidying drops any other space at the end of a name.

**A rating tag after a rating in the name, and a rating tag before `(0000)` in the name.** *What changes:* the rating tag kept as an ordinary tag isn't exported. *Why:* SCID exports it. After a rating in the name, that gives the game two `WhiteElo` tags, which the PGN standard doesn't allow. When `(0000)` has cleared the rating, reading the export back makes the tag the player's rating. The tag is still stored with the game.

**A negative rating, and a rating of 2³² or more.** *What changes:* a negative rating is no rating, and a rating of 2³² or more is 4,000, with a warning. *Why:* SCID takes these steps:

1. `strtoul` reads the value as an `unsigned long`. A value too large for it, with or without a `-`, gives its largest number. Otherwise a `-` makes it wrap around.
2. Its low 32 bits are kept.
3. 0 is no rating, and more than 4,000 is stored as 4,000, with `rating too large` in the log.

With a 64-bit `unsigned long`, as on macOS, where these were run:

| Value | Low 32 bits | Stored |
| --- | --- | --- |
| `-5` | 4,294,967,291 | 4,000, logged |
| `-4294967295` | 1 | 1 |
| `-4294967296` | 0 | No rating |
| `-18446744073709551616` (too large) | 4,294,967,295 | 4,000, logged |
| `4294967296` (2³²) | 0 | No rating |
| `4294967297` | 1 | 1 |
| `4294971297` | 4,001 | 4,000, logged |
| `18446744073709551616` (2⁶⁴, too large) | 4,294,967,295 | 4,000, logged |

Where `unsigned long` has 32 bits, as on Windows, every value from 2³² on is too large, so SCID would store 4,000. This wasn't run. `scidtopgn` reads a negative value as no rating, and any value above 4,000 as 4,000.

**SCID's source:** [`standardPlayerName`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l269), [`standardDutchName`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l248), [`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312), [`strGetUnsigned`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l1089); export, [`Game::WritePGN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l3565).

## Known differences outside these cases

#37 doesn't change these. All were checked by importing the examples with `pgnscid` 4.26, and where it differs `sc_base import`, and with `scidtopgn` ([#145](https://github.com/intermezzo-chess/scidtopgn/issues/145)).

| Case | Example | SCID | scidtopgn |
| --- | --- | --- | --- |
| `Result` tag with more text | `[Result "1-0 (time)"]` | Reads `1-0` | Reads it as `*`. The result after the moves is used, with a warning only when that result isn't `*` (#27d). |
| A date part that isn't only digits | `2024x.05.06`, `20a0.01.01` | Reads the digits it starts with: 2024, 20 | The part is unknown |
| A date with another separator | `2020-05-06` | Reads the year, 2020 | Unknown |
| A month above 12 | `2020.13.01` | Month and day unknown | Month unknown, day 1 |
| A date part of 2³² or more | `4294967297.01.01` | Wraps around, here to the year 1, where `unsigned long` has 64 bits, as for [ratings](#player-names-and-ratings). Windows wasn't run | The part is unknown |
| An empty name tag | `[White ""]` | Ignores the tag, so the name is `?` or that of an earlier tag | Stores an empty name |
| Several tags on one line | `[Event "E"] [Site "S"]` | Reads the first, and ignores the rest of the line | Reads each |
| A `ScidFlags` tag | `[ScidFlags "DN1"]` | Sets the game's flags, here deleted, novelty, and custom flag 1, and doesn't store the tag. A character that isn't a flag's letter sets the [start flag](/format/si4/entries/#flags) | Stores it as an ordinary tag, and sets no flags |
| A `PlyCount` tag | `[PlyCount "2"]` | `pgnscid` drops it, and `sc_base import` keeps it | Keeps it |
| Text that isn't UTF-8 | A Latin-1 `é` in a tag | Detects an encoding for the game's text, and converts it to UTF-8, apart from the names of tags other than the seven standard ones, which it stores as they are ([`DoCharsetConversion`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1350)). The encoding found can be another one: `pgnscid` 4.26 converted a name of many Latin-1 `é`s to Hebrew letters. The reference converter stores the bytes | Reads each byte that isn't valid UTF-8 as Windows-1252, in tag names too, stores UTF-8, and warns (#42). Valid UTF-8 is unchanged, even on the same line, so a name written in Latin-1 and in UTF-8 is stored once. Latin-1 bytes that happen to be valid UTF-8, such as `Ã©`, are read as UTF-8, without a warning. The five bytes Windows-1252 leaves undefined are read as the control characters U+0081, U+008D, U+008F, U+0090, and U+009D. |

**SCID's source:** [`strGetResult`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l1141), [`date_EncodeFromString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/date.cpp#l63), [`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312); flags, [`SetFlagStr`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4918); encodings, [`PgnParser::DoCharsetConversion`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1350) and [`PgnParser::ConvertToUTF8`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1310).
