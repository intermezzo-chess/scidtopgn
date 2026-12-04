---
title: "Game entries and packed fields"
description: "The 47-byte game entry: record offset and length, flags, name IDs, result and counts, ECO code, and ratings."
permalink: format/si4/entries/index.html
eleventyNavigation:
    key: "Game entries and packed fields"
    parent: "Index file (.si4)"
    order: 2
---
```text
 0       4     6   7     9    10    12    14    15    17    19    21
┌───────┬─────┬───┬─────┬────┬─────┬─────┬─────┬─────┬─────┬─────┐
│offset │len  │len│flags│W B │W    │B    │E S R│E    │S    │R    │
│       │low  │hi │     │high│low  │low  │high │low  │low  │low  │
│ 4     │ 2   │ 1 │ 2   │ 1  │ 2   │ 2   │ 1   │ 2   │ 2   │ 2   │
└───────┴─────┴───┴─────┴────┴─────┴─────┴─────┴─────┴─────┴─────┘
 21    23    25      29    31    33       37   38                 47
┌─────┬─────┬───────┬─────┬─────┬────────┬────┬──────────────────┐
│count│ECO  │dates  │W    │B    │material│half│home pawns and    │
│+ res│     │       │Elo  │Elo  │+ line  │move│half-move high    │
│ 2   │ 2   │ 4     │ 2   │ 2   │ 4      │ 1  │ 9                │
└─────┴─────┴───────┴─────┴─────┴────────┴────┴──────────────────┘
```

| Offset | Bytes | Field |
| --- | --- | --- |
| 0 | 4 | Offset of the game's record in the game file |
| 4 | 2 | [Record length](#record-length-and-custom-flags), low 16 bits |
| 6 | 1 | [Record length's high bit, and custom flags](#record-length-and-custom-flags) |
| 7 | 2 | [Flags](#flags) |
| 9 | 1 | [White and Black name IDs](#name-ids), high bits |
| 10 | 2 | White name ID, low 16 bits |
| 12 | 2 | Black name ID, low 16 bits |
| 14 | 1 | [Event, site, and round name IDs](#name-ids), high bits |
| 15 | 2 | Event name ID, low 16 bits |
| 17 | 2 | Site name ID, low 16 bits |
| 19 | 2 | Round name ID, low 16 bits |
| 21 | 2 | [Result, and counts of NAGs, comments, and variations](#result-and-counts) |
| 23 | 2 | [ECO code](#eco-code) |
| 25 | 4 | [Date and event date](/format/si4/dates/) |
| 29 | 2 | [White rating and its type](#ratings) |
| 31 | 2 | Black rating and its type |
| 33 | 4 | [Final material and stored-line code](/format/si4/search-fields/#final-material-and-stored-line-code) |
| 37 | 1 | [Half-moves](/format/si4/search-fields/#half-moves-and-home-pawns), low 8 bits |
| 38 | 9 | [Half-moves' high bits, and home pawns](/format/si4/search-fields/#half-moves-and-home-pawns) |
| **Total** | **47** | |

SCID's own structure holds the same fields in another order; the table gives the order in the file.

## Record length and custom flags

```text
 byte 6                            bytes 4-5
  7    6    5  4  3  2  1  0       15                              0
┌────┬────┬──────────────────┐    ┌─────────────────────────────────┐
│ L16│ –  │ custom 6 ... 1   │    │ L15 ... L0                      │
└────┴────┴──────────────────┘    └─────────────────────────────────┘
```

The record length is 17 bits: bit 7 of byte 6, then bytes 4 and 5. Its range is 1 to 131,071. Bits 5 to 0 of byte 6 are custom flags 6 to 1. SCID doesn't use bit 6, and keeps it.

```text
length = (byte6 & 0x80) << 9 | u16(bytes 4-5)
```

Two SCID limits differ from the 17 bits. SCID's encoder accepts a record of exactly 131,072 bytes, whose length is then stored as 0, so SCID can't read the game back. A record of 131,073 bytes or more is refused.

## Flags

| Bit | Mask | Meaning | SCID's letter |
| --- | --- | --- | --- |
| 0 | `0001` | Its record has a [starting position](/format/sg4/tags/#flags-and-starting-position) | |
| 1 | `0002` | Has a promotion in the main line | |
| 2 | `0004` | Has a promotion to a rook, bishop, or knight in the main line | |
| 3 | `0008` | Marked as deleted | `D` |
| 4 | `0010` | White opening | `W` |
| 5 | `0020` | Black opening | `B` |
| 6 | `0040` | Middlegame | `M` |
| 7 | `0080` | Endgame | `E` |
| 8 | `0100` | Novelty | `N` |
| 9 | `0200` | Pawn structure | `P` |
| 10 | `0400` | Tactics | `T` |
| 11 | `0800` | Kingside play | `K` |
| 12 | `1000` | Queenside play | `Q` |
| 13 | `2000` | Brilliancy or good play | `!` |
| 14 | `4000` | Blunder or bad play | `?` |
| 15 | `8000` | User-defined | `U` |

SCID derives bits 0 to 2 from the game, and the rest are set by the user. Bit 0 doesn't depend on which position it is: a PGN `FEN` tag sets it, even if the FEN is of the standard position. It can also be set without a starting position: when SCID imports a PGN `ScidFlags` tag, each character that isn't a flag's letter, such as `x`, sets bit 0. Custom flags 1 to 6, letters `1` to `6`, are in [byte 6](#record-length-and-custom-flags).

## Name IDs

```text
 byte 9                          byte 14
  7  6  5  4    3  2  1  0        7  6  5   4  3  2   1  0
┌─────────────┬─────────────┐   ┌─────────┬─────────┬───────┐
│ White 19-16 │ Black 19-16 │   │ event   │ site    │ round │
│             │             │   │ 18-16   │ 18-16   │ 17-16 │
└─────────────┴─────────────┘   └─────────┴─────────┴───────┘
```

| ID | Bits | High bits | Low 16 bits | Most names of the kind |
| --- | --- | --- | --- | --- |
| White, Black (player) | 20 | Byte 9, bits 7–4 and 3–0 | Bytes 10–11 and 12–13 | 1,048,575 |
| Event | 19 | Byte 14, bits 7–5 | Bytes 15–16 | 524,287 |
| Site | 19 | Byte 14, bits 4–2 | Bytes 17–18 | 524,287 |
| Round | 18 | Byte 14, bits 1–0 | Bytes 19–20 | 262,143 |

An ID is valid if it is less than the number of names of its kind in the [name file](/format/sn4/header/). SCID refuses to open a database with an invalid one.

## Result and counts

```text
 15      12 11       8 7        4 3        0
┌──────────┬──────────┬──────────┬──────────┐
│ result   │ NAGs     │ comments │variations│
└──────────┴──────────┴──────────┴──────────┘
```

Results: 0 `*`, 1 `1-0`, 2 `0-1`, 3 `1/2-1/2`. SCID writes no other value.

Each count is a code, not the count itself. Variations at every depth are counted, and comments and NAGs in variations too.

| Count | 0 to 10 | 11–12 | 13–17 | 18–24 | 25–34 | 35–44 | 45 or more |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Code | The count | 10 | 11 | 12 | 13 | 14 | 15 |
| SCID reads | The count | 10 | 15 | 20 | 30 | 40 | 50 |

## ECO code

0 means none. Otherwise, for a code such as `B36f`, with letter *L* (`A` = 0 to `E` = 4), number *n* (0 to 99), and subcode:

```text
code = (L × 100 + n) × 131 + s + 1

s = 0                                    no subcode, as in B36
s = 1 + (letter - 'a') × 5               one letter, as in B36f
s = 1 + (letter - 'a') × 5 + digit       letter and digit 1 to 4, as in A00a1
```

`A00` is 1, `A00a` is 2, `A00a1` is 3, `A00z4` is 131, `A01` is 132, and `E99z4` is 65,500, the highest.

## Ratings

```text
 15      12 11                           0
┌──────────┬──────────────────────────────┐
│ type     │ rating                       │
└──────────┴──────────────────────────────┘
```

The rating has 12 bits, 0 to 4,095; 0 means none. SCID's PGN import stores at most 4,000, and SCID reads a higher stored rating as 4,000. Its other ways to save a game don't limit it: `sc_game tags set -whiteElo 4095` and `sc_game save` store 4,095. Types: 0 Elo, 1 Rating, 2 Rapid, 3 ICCF, 4 USCF, 5 DWZ, 6 ECF. SCID names no other type.

## Sources

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Entry layout | [`IndexEntry::Read`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l173), [`IndexEntry::Write`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l239), [`INDEX_ENTRY_SIZE`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l579) | Probe `fixtures`, every probe database | [`IndexEntry`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Record length | [`GetLength`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l263), [`SetLength`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l354) | Probes `long`, `blocks`, `size131071` | [`get_length`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Length 131,072 and over | [`MAX_GAME_LENGTH`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l28), [`MAX_GAME_LENGTH`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4961) | Probes `size131072`, `size131073` | Differs: [refuses both](/compatibility/differences/#limits-shared-with-scid) |
| Flags | [`IDX_FLAG_START`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l87), [`GetFlag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l295), [`IndexEntry::CharToFlag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l295), [`Game::SetStartFen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l737), [`SetStartFlag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4914), [`IndexEntry::SetFlagStr`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l327) | Probe `flags`, which sets each user flag; `tests/data/derived`; `pgnscid` run on a FEN of the standard position, and on `[ScidFlags "x"]` | [`get_flag`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs), [`get_custom_flag`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs). Differs: [`ScidFlags`](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases) |
| Name IDs | [`IndexEntry::GetWhite`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l484) to [`IndexEntry::GetRound`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l558), [`NAME_MAX_ID`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.h#l46) | Probes `names66000`, `limits` | [`get_white`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) to [`get_round`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Invalid ID | [`IndexEntry::Verify`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l95), [`VerifyFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1038) | Probe `badname` | Differs: [reads the name as `?`](/compatibility/#files-scid-refuses-or-misreads) |
| Counts and result | [`EncodeCount`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l329), [`DecodeCount`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l338), [`GetResult`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l286) | Probes `counts` (0 to 55 of each), `fixtures` | [`encode_count`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs), [`get_result`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| ECO code | [`eco_FromString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l71), [`eco_ToString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l113) | Probe `ratings` | [`eco_from_string`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Ratings | [`MAX_ELO`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l463) (import), [`sc_game_tags_set`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l9928) and [`SetWhiteElo`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l376) (no limit), [`MAX_ELO`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l205) (reading), [`MAX_ELO`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l46), [`ratingTypeNames`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l179) | Probes `ratings`, `elo4095` | [`MAX_ELO`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs), [`RatingType`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/common.rs) |
