---
title: "Worked binary decoding examples"
description: "A game of tests/data/one followed through the index entry, the names, and the record."
permalink: format/examples/index.html
eleventyNavigation:
    key: "Worked binary decoding examples"
    parent: "SCID database format"
    order: 6
---
`tests/data/one` is a database of one game. `xxd tests/data/one.si4` shows these bytes.

**1. The index header** is 182 bytes. Its version is `01 90` = 400, and bytes 14–16 are `00 00 01`: one game.

**2. The entry** is at offset 182 (0xb6):

```text
offset  bytes                      field
+0      00 00 00 00                record offset 0
+4      00 a8                      record length, low bits: 168
+6      00                         length's high bit 0, no custom flags
+7      00 00                      no flags
+9      00  00 00  00 01           White ID 0, Black ID 1
+14     00  00 00  00 00  00 00    event ID 0, site ID 0, round ID 0
+21     30 00                      result 3 = 1/2-1/2, no NAGs, comments, or variations
+23     45 b3                      ECO 17,843 = B36f
+25     98 ff cd 93                date 2022.12.19, event date 2022.12.15
+29     09 44  09 73               Elo 2372 and 2419, type 0
+33     9c  29 72 87               stored line 156; 2R 2B 1N 7P against 2R 2B 7P
+37     25  09 b5 c1 d4 ae 70 00 00 00   37 half-moves; 9 pawns have left their home squares
```

B36f: 17,843 − 1 = 136 × 131 + 26, so `B36`, and 26 = 1 + 5 × 5, so `f`.

**3. The names.** [`one.sn4`](/format/sn4/header/#name-records) has player 0 "Hossain, Enam", player 1 "Murshed, N", event 0 "47th ch-Bangahbandhu 2022", site 0 "Dhaka BAN", and round 0 "5.6".

**4. The record** is bytes 0 to 167 of `one.sg4`. Its [tags](/format/sg4/tags/#tags) end at 0x7e, its flags byte at 0x7f is 0, and its [moves](/format/sg4/moves/) start at 0x80, with two two-byte queen moves. The last byte, at 0xa7, is `0f`: the game ends, with no comments.

A capture that renumbers pieces and a game with variations and comments are worked through in [Piece numbering and position tracking](/format/sg4/piece-numbering/#changes).
