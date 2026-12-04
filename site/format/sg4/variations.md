---
title: "Variations, comments, and annotations"
description: "The marker bytes for variations, NAGs, comments, and the end of the game, and where comment text is stored."
permalink: format/sg4/variations/index.html
eleventyNavigation:
    key: "Variations, comments, and annotations"
    parent: "Game file (.sg4)"
    order: 5
---
These bytes are king values that aren't moves, so they can't be confused with one:

| Byte | Meaning | What follows |
| --- | --- | --- |
| 11 `0b` | NAG of the line's last move before it | The NAG, 1 byte |
| 12 `0c` | The line's last move before it has a comment, or the line's start does if no move comes before it | Nothing: the text is after the moves |
| 13 `0d` | A variation starts | Its moves, ending with 14 |
| 14 `0e` | The variation ends | The next variation, or the line it belongs to |
| 15 `0f` | The game ends | The comments |

SCID writes a move, its NAGs, its comment marker, its variations, and then the next move of its line. A variation replaces **the move it follows**. Variations can have variations, and one can be empty of moves.

```text
                  ┌────────────── 2. Nf3 ──────────────┐
1. e4 e5 2. Nf3 ( 2. f4 exf4 ( 2... d5 3. exd5 Qxd5 ) 3. Nf3 ) ( 2. Nc3 ...
cf    cf 67    0d df    c0  0d bf      c0      4c    0e 67    0e 0d 28
                            └── replaces 2... exf4 ─┘
```

That is `tests/data/edge.sg4` from offset 2.

**NAGs.** A NAG is 1 to 255. What each means isn't part of the format; 1 to 6 are `!`, `?`, `!!`, `??`, `!?`, and `?!`.

**Comments** follow the end of the game, each ending with a NUL. There is one text for each move, or start of a line, that has at least one marker. A marker before the first move of a line is for the start of that line, and its text is the comment before the line's first move. No encoding is recorded. SCID's PGN import converts comments to UTF-8 when it converts [the game's other text](/format/sn4/encoding/) ([`PgnParser::ConvertComments`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1388)). `sc_base import file` doesn't if the file starts with a UTF-8 byte order mark ([`PgnParser::Reset`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l72)), and then stores their bytes as they are.

The texts are in the order of the game's tree, not of the markers in the bytes: the start of a line, then each of its moves in turn, and after each move its variations, each in the same way. A writer that puts a move's marker before its variations, as SCID does, gives the two the same order. A reader has to use the tree, because SCID also reads a marker after the variations, as for this record:

```text
00 00                           no tags, flags
cf                              1. e4
   0d bf 0c 0e                  (1. d4, with a marker)
0c                              a marker for 1. e4, after its variation
0f
"main" 00 "variation" 00        1. e4 {main} (1. d4 {variation})
```

`tests/data/annotated.sg4`, offset 0:

```text
00                              no tags
00                              flags
0c                              comment before the first move      "Intro"
cf 0b 01                        1. e4 $1
cf 0c                           1... e5                            "after e5"
67 0b 02                        2. Nf3 $2
   0d df 0b 05 0c               (2. f4 $5                          "gambit"
      c0 0d bf 0b 01 0c 0e      exf4 (2... d5 $1)                  "counter"
      67 0e                     3. Nf3)
   0d 28 0c 0e                  (2. Nc3)                           "quiet and solid"
22 0b 0e 0b 24                  2... Nc6 $14 $36
59 0b 01 0c                     3. Bb5 $1                          "Spanish"
   0d 0c 5a 52 0b 0a 0e         (comment, 3. Bc4 Bc5 $10)          "Or"
81 0f                           3... a6, end of the game
"Intro" 00 "after e5" 00 "gambit" 00 "counter" 00 "quiet and solid" 00 "Spanish" 00 "Or" 00
```

Illustrative pseudocode for a line. `fail` means that the record is damaged, and reading past the record's length fails too. A reader that recurses like this has to limit the depth, which the format doesn't:

```text
read_line(position, depth):
    before = none
    loop:
        b = read_uint(1)
        if b == 15 and depth == 0: return          the game ends
        if b == 14 and depth > 0: return           the variation ends
        if b == 14 or b == 15: fail
        if b == 11: add NAG read_uint(1) to the last move of this line, if any
        else if b == 12: note that the last move of this line, or its start, has a comment
        else if b == 13:
            if before is none: fail                a variation replaces a move
            read_line(copy of before, depth + 1)
        else:
            before = copy of position
            play the move that starts with b on position

after the outermost read_line: read_comments(the main line)

read_comments(line):
    for the start of the line, then each move of it in order:
        if it was noted as having a comment, once or more: read a text up to a NUL
        for each variation of the move, in order: read_comments(the variation)
```

**SCID's behavior.** SCID keeps a move's first 7 NAGs that aren't 0 and ignores the rest. It reads a NAG before a line's first move, and keeps it in memory for the line's start, but doesn't write it again ([`encodeVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4564)). It writes a move's NAGs and at most one marker before the move's variations, but reads them after the variations too, and reads repeated markers as one. SCID counts a move's variations in 1 byte, so it can hold 255.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Markers | [`ENCODE_NAG`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4460) | Every probe game | [`ENCODE_NAG`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/mov.rs) |
| Structure | [`encodeVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4564), [`Game::DecodeVariation`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4617) | Probes `random`, `comments`, `varfirst`, `emptyvar`, `endvar`, `noend` | [`encode_moves`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`decode_variation`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs). Differs: [variation limits](/compatibility/differences/#deliberate-differences) |
| NAG limit | [`Game::AddNag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l560), [`MAX_NAGS`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l132) | Probes `nag0`, `nag9`, `nagfirst`, `nagafter`, `comments` | [`add_nag`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
| Comments | [`encodeComments`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4802), [`decodeComments`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4831) | Probes `comments`, `annotated`, `twocomments`, `commentafter`, `commentorder`, `nocomment` | [`encode_comments`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`decode_comments_recursive`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
| Variations of one move | [`numVariations`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l147) | `pgnscid` run on 255 and 256 | [Refused above 255](/compatibility/pgn/#general-differences) |
