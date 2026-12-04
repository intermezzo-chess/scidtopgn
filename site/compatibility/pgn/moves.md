---
title: "Move notation, castling, and annotations"
description: "Each case of move, castling, and annotation notation, compared with SCID vs. PC 4.26."
permalink: compatibility/pgn/moves/index.html
eleventyNavigation:
    key: "Move notation, castling, and annotations"
    parent: "PGN compatibility"
    order: 1
---
## Already accepted by both

`scidtopgn` already read these the same way as SCID before #37, except for a null move while in check (A5b).

| # | Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- | --- |
| A1 | Castling with zeros or lowercase letters | `0-0`, `o-o` | `O-O` | `O-O` | Same |
| A2 | `P` before a pawn move | `Pe4` | `e4` | `e4` | Same |
| A3 | A missing or extra capture sign | `ed5`, `Nxc3` | `exd5`, `Nc3` | `exd5`, `Nc3` when only one move fits | Same |
| A4 | Pawn moves in coordinates | `e2e4` | `e4` | `e4` | Same |
| A5 | Null moves, when the side to move isn't in check | `--`, `Z0`, `null` | Null move | Null move | Same |
| A5b | A null move while in check | `1. --` from `k7/8/8/8/8/8/4r3/4K3 w - -` | Plays it | Rejects the move | **Differs** |
| A6 | Wrong check or mate signs | `Qh5+` | Corrected | Corrected | Same |
| A7 | Move numbers without dots | `1 e4 e5 2 Nf3` | Ignored | Ignored | Same |
| A8 | `++` for check | `Qh5++` | Corrected | Corrected | Same |

**A5b: a null move while in check.** *What changes:* a game that SCID imports is skipped and reported. *Why:* after a null move in check, the side that moves next could capture the king, so the position can't continue as a game of chess. shakmaty can't represent it, and [#20](https://github.com/intermezzo-chess/scidtopgn/issues/20) chose to reject it.

**SCID's source:** [`PgnParser::GetGameToken`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l785), [`Position::ReadMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2335).

## Move notation

| # | Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- | --- |
| 1a, 1b | Pawn capture without a rank | `ed`, `exd` | `exd5` | `exd5` | Same |
| 1c | Pawn capture without a rank, en passant | `ed` | `exd6` | `exd6` | Same |
| 2 | Pawn capture without a rank that fits two captures | `ed` with pawns on e3 and e5 and pieces on d4 and d6 | Plays `exd4`, the lowest rank, without a warning | Rejects the move as ambiguous | **Differs** |
| 3 | `:` for a capture | `e:d5`, `Q:d5` | `exd5`, `Qxd5` | `exd5`, `Qxd5` | Same |
| 4 | Hyphen between squares | `e2-e4`, `Ng1-f3` | `e4`, `Nf3` | `e4`, `Nf3` | Same |
| 5 | Piece moves in coordinates | `g1f3` | `Nf3` | `Nf3` | Same |
| 6a, 6b | King moves two squares | `Kg1`, `e1g1` | `O-O` | `O-O` | Same |
| 6c | King moves two squares without the castling right | `Kg1` after `Ke2` and `Ke1` | Rejects the move | Rejects the move | Same |
| 7a, 7b | Promotion with no piece | `a8`, `axb8` | `a8=Q`, `axb8=Q` | `a8=Q`, `axb8=Q` | Same |
| 7c | Coordinate promotion with no piece | `a7a8` | Rejects the move | Rejects the move | Same |
| 8a, 8b, 8c, 8e | Lowercase promotion piece | `a8q`, `a7a8q`, `abn`, `a7a8b` | `a8=Q`, `a8=Q`, `axb8=N`, `a8=B` | Same moves | Same |
| 8d | Lowercase bishop promotion without `=` | `a8b` | Rejects the move | `a8=B` | **Differs** |
| 9 | Lowercase piece after `=` | `a8=n` | `a8=Q`, and warns `Invalid annotation symbol: =n` | `a8=N` | **Differs** |
| 10a, 10b | Capture-promotion without a rank | `ab=Q`, `abQ` | `axb8=Q` | `axb8=Q` | Same |
| 11a, 11b | En passant marker | `exd6ep`, `exd6 e.p.` | Ignores the marker | Ignores the marker | Same |
| 12 | Lowercase piece letter | `nf3` | Skips it and logs `Unexpected symbol: nf` | Skips it with a warning | Same |
| 13 | Lowercase `b` for a bishop | `bc4` | Rejects the move | Rejects the move | Same |

**#2: ambiguous pawn capture without a rank.** *What changes:* a game that SCID imports with SCID's guess is skipped and reported. *Why:* SCID tries each rank from 1 to 8 and plays the first capture that fits, which can be the wrong move. `scidtopgn` already rejects other ambiguous moves, such as a missing capture sign that fits two moves.

**#8d: `a8b`.** *What changes:* a game that SCID truncates at `a8b` is imported in full. *Why:* SCID reads the `b` as a file, since its reader allows a second file after a pawn's first. A pawn on the last rank must promote, so `a8b` can only mean `a8=B`. SCID already reads `a7a8b` as `a8=B`.

**#9: `a8=n`.** *What changes:* the pawn promotes to the piece written instead of a queen. *Why:* SCID only reads an uppercase letter after `=`. It reads `=n` as an unknown annotation, then promotes to a queen by default. `scidtopgn` reads lowercase promotion letters everywhere else, so it reads them after `=` too.

**SCID's source:** [`PgnParser::GetRestOfMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l633), [`PgnParser::GetRestOfPawnMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l681), [`Position::ReadMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2335), [`Position::ReadCoordMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2287).

## Castling

| # | Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- | --- |
| 14 | No dashes | `OO`, `OOO` | `O-O`, `O-O-O` | `O-O`, `O-O-O` | Same |
| 15 | Zeros and no dashes | `00`, `000` | Dropped as move numbers, without a message | `O-O`, `O-O-O` | **Differs** |
| 16a, 16b | After the king or rook has moved and returned | `4. Ke2 Ke7 5. Ke1 Ke8 6. O-O` | Castles and logs `illegal castling (O-O)` | Castles with a warning | Same |
| 16c | With no castling right in the `FEN` | `O-O-O` from `r3k2r/8/8/8/8/8/8/R3K2R w - -` | Castles and logs `illegal castling` | Castles with a warning | Same |
| 16d | Without the castling right, in a variation | `6. d3 (6. O-O)` | Castles and logs `illegal castling` | Castles with a warning | Same |
| 17 | Exporting a SCID database that contains #16 | | Exports `O-O` | Exports `O-O` | Same |
| 18a, 18b | No rook on the board | `O-O` from `4k3/8/8/8/8/8/8/4K3 w - -` | Moves the king to g1 as if castling and logs `illegal castling`. The game is corrupt. | Rejects the move | **Differs** |
| 19 | Through check | `O-O` with a rook on g8 | Rejects the move | Rejects the move | Same |
| 20a | `O-O` when only queenside castling is legal | `O-O` with a knight on g1 | Plays `O-O-O`, without a warning | Plays `O-O-O`, with a warning | **Differs** |
| 20b | `O-O-O` when only kingside castling is legal | `O-O-O` with a knight on b1 | Rejects the move | Rejects the move | Same |

Castling without the castling right (#16) still needs the king and rook on their original squares, the squares between them empty, and the king not in check or passing through an attacked square. Afterward, that side has no castling rights left, as after any castle. Like SCID, `scidtopgn` reads castling in this order:

- `O-O`: kingside, then queenside (#20), then kingside without the castling right (#16).
- `O-O-O`: queenside, then queenside without the castling right.

Only castling written with `O`, `o`, or `0` can castle without the castling right. Like SCID, `Kg1` and `e1g1` castle only when castling is legal (#6c).

Before #37, `scidtopgn` couldn't export a SCID database containing such a castle (#17). It failed with `invalid move byte 0x0a (e1g1 is illegal)`.

**#15: `00` and `000`.** *What changes:* a game written with `00` keeps its castling move. With SCID, the castle disappears, so the game usually fails at the next move. If the next move happens to be legal for the other side, the game is silently wrong. *Why:* SCID reads any token made only of digits as a move number before it checks for castling. `scidtopgn` reads `0-0`, `0-0-0`, `OO`, and `OOO` as castling, so it treats `00` and `000` the same way.

**#18: castling with no rook.** *What changes:* a game that SCID imports in a corrupt state is skipped and reported. *Why:* when SCID retries castling without the castling right, it checks the squares between the king and rook, but not that the rook is there. It moves the king, and the game can't continue correctly. `scidtopgn` lets shakmaty check castling with the right restored, which requires the rook.

**#20: `O-O` played as `O-O-O`.** *What changes:* a warning names the move. *Why:* SCID guesses that the writer meant queenside castling. `scidtopgn` follows SCID, but says so, because the guess changes the move that was written.

**SCID's source:** [`PgnParser::GetRestOfCastling`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l593), [`Position::ReadMove`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2335).

## Annotation symbols

`scidtopgn` reads the symbols SCID reads, with the NAGs from SCID's `game_parseNag`, whether the symbol is attached to the move or written separately.

| Symbols | NAG |
| --- | --- |
| `!` `?` `!!` `??` `!?` `?!` | 1, 2, 3, 4, 5, 6 |
| `=` | 10 |
| `~` | 13 |
| `+=` `+/=` | 14 |
| `=+` `=/+` | 15 |
| `+/-` `-/+` | 16, 17 |
| `+-` `-+` | 18, 19 |
| `+--` `--+` | 20, 21 |
| `+>` `->` | 40, 41 |
| `=/&` `~=` | 44 |
| `N` on its own | 146 (novelty) |
| `D` on its own | 201 (diagram) |
| `R` on its own | 144 (various moves) |

`--` is a null move and `o-o` is castling, as in SCID, although `game_parseNag` also lists them as symbols. `--+` is NAG 21, as in SCID. Before #37, `scidtopgn` read `--+` as a null move with a check sign. A null move can have symbols attached, as in `Z0!`, but a word that only starts like one, such as `nullify`, is skipped with a warning (#25c). Several symbols can follow a move, as in `e4!!+-`, which gives NAGs 3 and 18. Check and mate signs among them are ignored. Before #37, `scidtopgn` dropped these symbols without a message, or rejected the game when the symbol started with `=` or `-`.

| # | Case | Example | SCID | scidtopgn | Comparison |
| --- | --- | --- | --- | --- | --- |
| 21a | Attached to the move | `e4! e5? Nf3!! Nc6?? Bb5!? a6?!` | $1 to $6 | $1 to $6 | Same |
| 21b, 21c | After the move | `e4 += e5 =+`, `Bb5 +> a6 ->` | $14, $15, $40, $41 | $14, $15, $40, $41 | Same |
| 21d | After a mate sign | `Qxf7#!` | $1 | $1 | Same |
| 22a | Attached by `=` or `-` to a pawn move | `e4=+`, `Nf3=` | $15, $10 | $15, $10 | Same |
| 22a | Attached by `-` to a piece move | `Bb5-+`, `Ba4-/+` | Logs `Unexpected symbol: Bb5` and drops the move. The next move then usually fails. | `Bb5` with $19, `Ba4` with $17 | **Differs** |
| 22b | Several attached | `e4!!+-` | $3, $18 | $3, $18 | Same |
| 22c | `--+` or `->` attached | `e4--+`, `Nf3->` | `e4` with $19, the symbol after the first `-`. `Nf3->` logs `Unexpected symbol: Nf3` and drops the move. | `e4` with $21, `Nf3` with $41 | **Differs** |
| 23 | `~` attached | `e4~` | Logs `Unexpected symbol: e4`, drops the move, and then fails at the next move | `e4` with $13 | **Differs** |
| 24 | Letters on their own | `N`, `D`, `R` | $146, $201, $144 | $146, $201, $144 | Same |
| 25a | Unknown symbols | `zz`, `/\`, `Diagram` | Skips them; logs `Unexpected symbol` for `zz` and `/\` | Skips them with a warning for each | **Differs** (warning) |
| 25b | A piece letter on its own | `B` | Skips it and logs `Invalid annotation symbol: B` | Skips it with a warning | Same |
| 25c | A word that starts like a null move | `nullify` | Skips it and logs `Unexpected symbol: nullify` | Skips it with a warning | Same |

**#22: a piece move with `-+` attached.** *What changes:* the move and its annotation are kept, instead of a game that breaks after the move. *Why:* SCID splits `-+` and `-/+` from a pawn move but not from a piece move, where its reader rejects the whole token. `scidtopgn` splits them the same way for every move.

**#22c: `--+` or `->` attached.** *What changes:* `e4--+` keeps the symbol written, $21, instead of $19, and `Nf3->` keeps the move and $41 instead of breaking the game. *Why:* SCID ignores a `-` inside a move unless `+` or `/` follows it, so it drops the first `-` of `--+`, and its reader rejects the `>` of `->`. `scidtopgn` treats a `-` as part of the move only between squares, as in `e2-e4`, or at its end, so every symbol reads the same attached or separate.

**#23: `e4~`.** *What changes:* the game is imported with the annotation, instead of being cut at the next move. *Why:* SCID's reader doesn't allow `~` directly after a move. `scidtopgn` reads every symbol either attached or separate.

**#25: `Diagram`.** *What changes:* a warning names the skipped word. *Why:* SCID reads a word that starts with `D` as an annotation, finds no NAG for it, and drops it without a message. `scidtopgn` warns about any text it skips once the moves have started, as [Warnings](/compatibility/pgn/#warnings) describes.

**SCID's source:** [`PgnParser::GetGameToken`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l785), [`PgnParser::GetRestOfSuffix`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l537), [`game_parseNag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l249).
