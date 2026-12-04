---
title: "Export behavior and round trips"
description: "How PGN export writes a game, what survives exporting and importing again, and how NAGs are exported."
permalink: compatibility/pgn/export/index.html
eleventyNavigation:
    key: "Export behavior and round trips"
    parent: "PGN compatibility"
    order: 3
---
The cases of the [other PGN pages](/compatibility/pgn/) compare how a game is imported and stored. Exporting the stored game to PGN is a separate step, and it doesn't always give back what was imported. Variations, NAGs, and comments are exported where they were imported (#38). These are the losses:

- **A NAG before the first move** of the game or of a variation is dropped on import, as in SCID. See [Where annotations attach](/compatibility/pgn/#general-differences).
- **Text after a NUL byte in a comment** is dropped on import, as in SCID (#161). The comment is stored and exported up to the NUL, with a warning on import. In the library, a move's `comment` can be set to text with a NUL, and the game is then stored with the comment up to the NUL.
- **A NAG after a move's first 7** is dropped on import, as in SCID (#57). In the library, a move's `nags` can be set directly to more than 7 NAGs, or to NAG 0. The game is then stored and exported with only the first 7 that aren't 0, the NAGs SCID can hold, and the index's NAG count counts only those, as SCID's encoder does. So SCID reads back each NAG `scidtopgn` stores.
- **The en passant square** of a `FEN` is exported only when an en passant capture is legal (#31c).
- **A rating tag kept as an ordinary tag** isn't exported when it has the same name as the player's rating tag, such as a second `WhiteElo`, or when the player has no rating (#43). See [Player names and ratings](/compatibility/pgn/tags-and-text/#player-names-and-ratings).
- **A new tag, once a game has 40 tags without a field of their own,** is dropped on import, with a warning. A tag with the name of one of those 40 still replaces its value ([#155](https://github.com/intermezzo-chess/scidtopgn/issues/155)). In the library, `Game::tags` can be set to tags of more names, but such a game can't be stored: `Database::add_game` and `update_game` return `Error::TooManyTags`. See [Limits shared with SCID](/compatibility/differences/#limits-shared-with-scid).
- **`{` and `}` in a comment** are exported as `(` and `)`, and read back that way. Text before a game can contain them, and SCID databases can hold them. A brace comment ends at its first `}`, and PGN has no escape for it: written as it is, a `}` would end the comment, and the rest would be skipped with a warning or read as moves or a result. Replacing `{` too keeps the parentheses paired, as SCID vs. PC's PGN window does (`sc_game pgn -stripbraces`). The stored comment isn't changed, and a comment without braces is exported as it is. SCID's file export writes the comment as it is, so the text after a `}` is lost when it is read back ([#152](https://github.com/intermezzo-chess/scidtopgn/issues/152)).
- **A line feed in a name or other tag value**, which PGN can't give but a database can hold, is exported as a space, and read back as one. A tag value ends at its line, and PGN has no escape for a line feed. Written as it is, it ended the value, and reading the export skipped the game up to the next tag line, or lost the whole game if the value was the last tag's. Other control characters are exported as they are. The stored value isn't changed. SCID's export writes the line feed as it is, and SCID's import drops the tag, or splits the game in two ([#153](https://github.com/intermezzo-chess/scidtopgn/issues/153)).
- **Whitespace and `]` in a tag name**, which PGN can't give but a database can hold, are each exported as `_`, and an empty tag name as `_`. A tag name ends at whitespace or `]`, so reading the export skipped the whole game. Other characters, such as `"` and `[`, are exported as they are. The stored name isn't changed. If the name written is the name of another of the game's tags, as `Bad Name` and `Bad_Name` are, import reads them as one tag, with the later value. SCID's export writes the name as it is. SCID's import reads a name with `]` back, reads a name with a space under its first word, and drops a tag whose name has a line feed ([#153](https://github.com/intermezzo-chess/scidtopgn/issues/153)).
- **Spaces at either end of a player name, and tabs at its end**, which PGN can't give but a database can hold, are dropped when the export is imported, by the [tidying of player names](/compatibility/pgn/tags-and-text/#player-names-and-ratings).
- **An ECO code that SCID doesn't know**, such as `BAD`, isn't stored, as in SCID. A game that was parsed and not stored still exports it.
- **A player name that still ends in a rating** once its rating is removed, such as `X (2850)` from `X (2850) (1234)`, is exported as it is. Reading it back removes ` (2850)` from the name and makes it the rating, as SCID also does with its own export (#43).

Tag values are exported with `"` written as `\"` and `\` as `\\`, as the PGN standard specifies, so `scidtopgn` reads a value with them back unchanged, apart from the losses above. SCID imports the exported game, with all its moves, but reads these escapes as written: `[Site "C:\\games"]` comes back from SCID as `C:\\games`, and `[Event "a \"b\" c"]` as `a \`. Before #60, `scidtopgn` wrote tag values without escapes, so it couldn't read back a value with `"`, and read `\` in one as an escape.

The moves themselves are exported as canonical SAN, so `ed` comes back as `exd5` and `0-0` as `O-O`. This is a change in notation, not a loss. The movetext has the spacing of the PGN standard's export format: a space after each move number, no space inside a variation's parentheses, and a move number before a Black move that starts a variation or follows a comment or a variation. The export isn't in that format in full:

- It writes some NAGs as symbols ([below](#how-nags-are-exported-34)), where the standard allows only `$n`.
- It writes the tags after the seven standard ones in an order of its own, such as ratings and ECO before other tags, where the standard sorts them by name.

Import reads both back. The standard allows tags in any order on import. Symbols other than `!`, `?`, `!!`, `??`, `!?`, and `?!`, such as `+=`, are extensions that SCID and `scidtopgn` read, and other programs may not.

For example, importing and exporting a game with these moves

```text
1. e4 e5 (1... c5 2. Nf3) 2. Nf3 $14 {Develops} Nc6 +-- 3. Bb5 *
```

gives this from `scidtopgn`:

```text
1. e4 e5 (1... c5 2. Nf3) 2. Nf3 += {Develops} 2... Nc6 +-- 3. Bb5
*
```

The reference converter gives this, with SCID's [`Game::WritePGN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l3565):

```text
1.e4 e5 ( 1...c5 2.Nf3 ) 2.Nf3 += {Develops} 2...Nc6 +-- 3.Bb5 *
```

**SCID's source:** [`Game::WritePGN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l3565), [`Game::WriteMoveList`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l3090), [`Game::WriteComment`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l3037), [`date_DecodeToString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/date.cpp#l23).

## How NAGs are exported (#34)

| | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- |
| A NAG with a symbol both read back | The symbol | The symbol | Same |
| Any other NAG | A symbol from `evalNagsRegular` in `scid-cpp/scid/nagtext.h`, such as `→` for $40, `forced` for $7, or `RR` for $145, or `$n` where it has none | `$n` | **Differs** |

The symbols both read back are `!` `?` `!!` `??` `!?` `?!` (NAGs 1 to 6), `=` (10), `~` (13), `+=` (14), `=+` (15), `+/-` (16), `-/+` (17), `+-` (18), `-+` (19), `+--` (20), `--+` (21), `=/&` (44), `R` (144), `N` (146), and `D` (201). Every NAG from 1 to 255 can be imported again from `scidtopgn`'s export.

**#34: NAGs without a symbol both read back.** *What changes:* `scidtopgn` writes `$40` where SCID writes `→`, for example. *Why:* many of SCID's symbols are Unicode or words that neither SCID nor `scidtopgn` reads, so a game exported with them loses those annotations when it is imported again. `$n` is the standard PGN form. Before #37, `scidtopgn` exported most NAGs, such as $20 and $41, as nothing, and others as Unicode symbols, such as `⩲`, that it couldn't import again.

**SCID's source:** [`evalNagsRegular`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/nagtext.h#l16), [`game_parseNag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l249).
