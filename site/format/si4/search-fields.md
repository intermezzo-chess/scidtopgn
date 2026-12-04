---
title: "Search fields and derived game metadata"
description: "The fields SCID derives from a game's moves for its searches: final material, stored-line code, half-moves, and home pawns."
permalink: format/si4/search-fields/index.html
eleventyNavigation:
    key: "Search fields and derived game metadata"
    parent: "Index file (.si4)"
    order: 4
---
SCID computes these fields from the main line when it stores a game, and its searches use them to skip games. For a game with a starting position, it doesn't compute the promotion flags, final material, and half-moves again, but keeps the values it worked out as the moves were added ([`NonStandardStart`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l1388)). So they can be out of date: removing a game's moves with `sc_game truncate` and saving it left its index with the flags, material, and half-moves of the moves removed. Nothing in the game file depends on them.

## Final material and stored-line code

```text
 31      24 23 22 21 20 19 18 17 16 15     12 11 10 9  8 7  6 5  4 3      0
┌──────────┬─────┬─────┬─────┬─────┬─────────┬─────┬────┬────┬────┬────────┐
│ stored   │ WQ  │ WR  │ WB  │ WN  │ WP      │ BQ  │ BR │ BB │ BN │ BP     │
│ line     │     │     │     │     │         │     │    │    │    │        │
└──────────┴─────┴─────┴─────┴─────┴─────────┴─────┴────┴────┴────┴────────┘
```

The low 24 bits count the pieces at the end of the main line. Queens, rooks, bishops, and knights count at most 3 each, and a higher count is stored as 3. Pawns have 4 bits.

The top 8 bits are the code of a stored line: one of 254 openings in SCID's source, numbered from 1. It is the longest line whose moves all start the game, comparing from- and to-squares, and the first of those with the same length. 0 means that no line matches or that the record has a starting position, even if it is the standard one.

In `tests/data/one.si4`, offset 215, `9c 29 72 87` is stored line 156, and 2 rooks, 2 bishops, 1 knight, and 7 pawns against 2 rooks, 2 bishops, and 7 pawns.

## Half-moves and home pawns

```text
 byte 37            byte 38                        byte 39           bytes 40-46
                      7  6     5 ... 0               7..4    3..0
┌──────────────┐   ┌────────┬──────────────────┐  ┌───────┬───────┐ ┌─────────────┐
│ half-moves   │   │ bits   │ number of        │  │ 1st   │ 2nd   │ │ 3rd to 16th │
│ bits 7-0     │   │ 9-8    │ pawns listed     │  │ pawn  │ pawn  │ │ pawn        │
└──────────────┘   └────────┴──────────────────┘  └───────┴───────┘ └─────────────┘
```

**Half-moves** are the moves of the main line, stored modulo 1,024. 1,025 half-moves are stored as 1.

**Home pawns** list the pawns in the order they leave their starting squares, by moving or by being captured. Each has 4 bits, and unused ones are 0:

| Value | 15 | 14 | 13 | 12 | 11 | 10 | 9 | 8 | 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pawn | a2 | b2 | c2 | d2 | e2 | f2 | g2 | h2 | a7 | b7 | c7 | d7 | e7 | f7 | g7 | h7 |

A game whose record has a starting position, even the standard one, lists none, and its promotion flags and half-moves are still set from its moves, as they were added.

In `tests/data/one.si4`, offset 219, `25 09 b5 c1 d4 ae 70` is 37 half-moves and 9 pawns: e2, c7, d2, g7, c2, d7, f2, b2, a7. In `tests/data/derived.si4`, offset 219, `2e 43` is 0x12E = 302 half-moves and 3 pawns.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Material | [`SHIFT_WQ`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/matsig.h#l47), [`matsig_Make`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/matsig.cpp#l92) | Every probe game, derived again from its moves | [`material_sig`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Stored lines | [`storedLineText`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/stored.cpp#l49), [`storedLineCode`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4930), [`NonStandardStart`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4931) | All 254 lines, each imported by `pgnscid`; `tests/data/stored` | [`code`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/stored_line.rs) |
| Half-moves | [`NumHalfMoves`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l218), [`NumHalfMoves`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l279) | Probe `moves`: 0 to 2,049 | [`MAX_HALF_MOVES`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Home pawns | [`Game::MakeHomePawnList`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l1379), [`NonStandardStart`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l1388), [`Position::GetHPSig`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l536) | Every probe game, derived again from its moves | [`HomePawnList`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
