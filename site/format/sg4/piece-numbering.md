---
title: "Piece numbering and position tracking"
description: "The piece numbers a move byte refers to, and how captures, promotions, and castling change them."
permalink: format/sg4/piece-numbering/index.html
eleventyNavigation:
    key: "Piece numbering and position tracking"
    parent: "Game file (.sg4)"
    order: 3
---
A move names its piece by number, so a reader has to track each side's numbered pieces through the game, and through each variation.

## Numbers in the standard position

| Number | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 to 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| White | Ke1 | Ra1 | Nb1 | Bc1 | Qd1 | Bf1 | Ng1 | Rh1 | Pawns a2 to h2 |
| Black | Ke8 | Ra8 | Nb8 | Bc8 | Qd8 | Bf8 | Ng8 | Rh8 | Pawns a7 to h7 |

## Numbers in a position from a FEN

Number each side's pieces from 0 in FEN order: a8 to h8, then a7 to h7, and so on to h1. When the king comes, give it number 0, and give its number to the piece that had 0. Each side has one king and at most 16 pieces.

```text
rank 8 of a FEN: r3k2r      as read      a8 rook 0, e8 king 1, h8 rook 2
                            the king     e8 king 0, a8 rook 1, h8 rook 2
```

## Changes

| Event | Change |
| --- | --- |
| Move | The piece keeps its number |
| Capture | The captured piece's number goes to the piece of its side with the **highest** number, and the side has one piece fewer. If the captured piece has the highest number, no other changes |
| En passant | The same, for the captured pawn, which isn't on the destination square |
| Promotion | The new piece keeps the pawn's number |
| Castling | The king and the rook keep their numbers |
| Null move | None |

```text
number   ...  10   11   ...  14   15            number   ...  10   11   ...  14
Black    ...  c7   d5   ...  g7   h7     →      Black    ...  c7   h7   ...  g7
              White captures on d5
```

A variation starts from the position **before** the move it replaces, with the numbers the pieces had then. A reader can copy the position before each move, or undo the move and its renumbering exactly, as SCID does.

A number at or above the side's number of pieces is invalid. SCID doesn't compare it with that number. Its list can still hold the square of a piece that was captured or renumbered, and SCID moves the piece that is on that square now. If the square is empty, or isn't on the board, it reports a decoding error.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Standard position | [`Position::StdStart`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l620) | Every probe game from it | [`standard`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/position.rs) |
| FEN | [`Position::AddPiece`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l700), [`AddPiece`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2898) | Probes `random` (200 games), `edge` | [`from_board`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/position.rs) |
| Changes | [`Position::DoSimpleMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l1804) | Probe `random`: 600 games with captures, en passant, promotions, and castling | [`PieceList`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/position.rs) |
| Variations | [`Game::AddVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l1036), [`Position::UndoSimpleMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l1956) | Probes `random`, `comments`, `edge` | [`decode_variation`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
| Invalid number | [`from`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4499), [`movingPiece`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4502) | Probes `stalepiece`, `staleempty` | [`decode_move`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs). Differs: [refused](/compatibility/#files-scid-refuses-or-misreads) |
