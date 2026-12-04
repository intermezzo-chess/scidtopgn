---
title: "Piece-specific move encoding"
description: "How a move byte's value is read for each kind of piece, including two-byte queen moves and null moves."
permalink: format/sg4/moves/index.html
eleventyNavigation:
    key: "Piece-specific move encoding"
    parent: "Game file (.sg4)"
    order: 4
---
```text
  7        4 3        0
┌───────────┬──────────┐
│ piece     │ value    │      a second byte follows only for a diagonal queen move
│ number    │          │
└───────────┴──────────┘
```

Squares are numbered by rank from a1 = 0, b1 = 1, to h8 = 63: `square = rank × 8 + file`, both from 0. The value depends on the kind of piece that has the number now, so a promoted pawn's value is that of its new kind.

**King** (always number 0, so the byte is the value):

| Value | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11–15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| To − from | 0 | −9 | −8 | −7 | −1 | +1 | +7 | +8 | +9 | −2 | +2 | Not moves |
| Meaning | Null move | SW | S | SE | W | E | NW | N | NE | O-O-O | O-O | [Markers](/format/sg4/variations/) |

**Knight:**

| Value | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9–15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| To − from | Invalid | −17 | −15 | −10 | −6 | +6 | +10 | +15 | +17 | Invalid |

**Rook:** 0 to 7 is the destination's file, on the same rank. 8 to 15 is the destination's rank plus 8, on the same file.

**Bishop:** bits 0 to 2 are the destination's file. With *d* = destination file − from file, the destination is from + 9 × *d* if bit 3 is 0 (up-right or down-left), and from − 7 × *d* if it is 1 (up-left or down-right).

**Queen:** as a rook, except that a value equal to the queen's own file, 0 to 7, means a diagonal move. The next byte is then the destination plus 64, 64 to 127.

**Pawn:** White adds the difference, and Black subtracts it.

| Value | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Difference | 7 | 8 | 9 | 7 | 8 | 9 | 7 | 8 | 9 | 7 | 8 | 9 | 7 | 8 | 9 | 16 |
| Promotion | | | | Q | Q | Q | R | R | R | B | B | B | N | N | N | |

So value 0 captures toward the a-file for White and toward the h-file for Black. An en passant capture is a pawn capture onto an empty square.

`tests/data/one.sg4`, offset 0x80, the start of the moves. Each line gives the moving side's piece:

```text
cf     1. e4       piece 12, pawn e2, value 15: 12 + 16 = 28
af     1... c5     piece 10, pawn c7, value 15: 50 - 16 = 34
67     2. Nf3      piece 6, knight g1, value 7: 6 + 15 = 21
22     2... Nc6    piece 2, knight b8, value 2: 57 - 15 = 42
bf     3. d4       piece 11, pawn d2
a0     3... cxd4   piece 10, pawn c5, value 0: 34 - 7 = 27
                   White's number 11 goes to its number 15, the pawn h2
65     4. Nxd4     piece 6, knight f3, value 5: 21 + 6 = 27
                   Black's number 10 goes to its number 15, the pawn h7
...
43 60  11... Qa5   at 0x95: piece 4, queen d8, value 3, its own file: to 0x60 - 64 = 32, a5
40 4b  14... Qxd2+ at 0x9c: piece 4, queen a5, value 0, its own file: to 0x4b - 64 = 11, d2
```

The piece number is part of the byte, so 1. e4 is `cf` and 1. d4 is `bf`. `6f` isn't a pawn move: number 6 is a knight, for which 15 is invalid.

**Damaged records.** An invalid knight value, a second queen byte outside 64 to 127, or a bishop destination off the board makes SCID report a decoding error, and so do some [invalid numbers](/format/sg4/piece-numbering/#changes). The bytes `0b` to `0f` aren't moves of the king, but [markers](/format/sg4/variations/), and are read as such. SCID checks nothing else about a move. A king, knight, or pawn destination off the board is undefined, as SCID writes outside its board: in the probe's build, `61` at the start of a game is read as a knight's move from g1 to square 245. Any other move that isn't legal is played as it is written. `18` at the start of a game, a rook's move to its own square, is played as a move from a1 to a1.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Move byte | [`makeMoveByte`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4137), [`decodeMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4492) | Every probe game; `e4`, `d4` | [`encode_move`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs), [`decode_move`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| King | [`encodeKing`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4147), [`decodeKing`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4179) | Probe `random`; `castling`, `comments` | [`KING_SQDIFF`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Knight | [`encodeKnight`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4199), [`decodeKnight`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4224) | Probes `random`, `knight15` | [`KNIGHT_SQDIFF`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Rook | [`encodeRook`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4238), [`decodeRook`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4262) | Probe `random` | [`rook_destination`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Bishop | [`encodeBishop`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4277), [`decodeBishop`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4299) | Probe `random` | [`decode_move`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Queen | [`encodeQueen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4317), [`decodeQueen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4360) | Probes `random`, `queen` | [`decode_move`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Pawn | [`encodePawn`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4383), [`decodePawn`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4427) | Probe `random`, `edge` | [`PAWN_SQDIFF`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs), [`PAWN_PROMO`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Illegal moves | [`decodeMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4492) | Probes `illegal`, `knightoff` | Differs: [refused](/compatibility/#files-scid-refuses-or-misreads) |
