---
title: "Overview, scope, and terminology"
description: "The SCID vs. PC 4.26 database format, index version 400: what these pages cover, their terms, and how numbers and text are stored."
permalink: format/index.html
eleventyNavigation:
    key: "SCID database format"
    order: 4
---
A SCID database is three files with the same base name. These pages say how they fit together, and each file has its own section:

- [Index file (.si4)](/format/si4/): the index file, `.si4`
- [Name file (.sn4)](/format/sn4/): the name file, `.sn4`
- [Game file (.sg4)](/format/sg4/): the game file, `.sg4`

These pages describe the files, not scidtopgn. Where scidtopgn behaves differently from SCID, they link to [Compatibility](/compatibility/).

These documents describe **index version 400 as SCID vs. PC 4.26 reads and writes it**. That is the only version they were checked against:

- Other releases of SCID vs. PC weren't checked. Version 400 is the number of the file format, not of the program: many releases share it.
- The original SCID is a different program. Whether its version-400 files are the same wasn't checked.
- Older index versions, such as 300 (`.si3`), and SCID's later `.si5` format aren't described.

| Term | Meaning |
| --- | --- |
| SCID | SCID vs. PC 4.26, unless it says otherwise |
| Record | A game's bytes in the game file |
| Entry | A game's 47 bytes in the index file |
| Main line | A game's moves outside variations |
| Half-move | One side's move |
| NAG | Numeric annotation glyph: a number for an annotation, such as 1 for `!` |
| FEN | The notation for a position |
| `pgnscid` | SCID vs. PC's program that imports PGN into a new database |
| SCID's behavior | What SCID 4.26 does with a file. It isn't a rule of the format |

**Numbers.** Every integer in the three files is unsigned and big-endian: its most significant byte comes first. Widths are 1 to 4 bytes. `0x` and bytes in `code` are hexadecimal. Bit 0 is the least significant. Offsets and lengths count bytes.

**Text** is bytes. No file records an encoding.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Byte order, index | [`MFile::ReadTwoBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/mfile.cpp#l305), [`MFile::ReadThreeBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/mfile.cpp#l325), [`MFile::ReadFourBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/mfile.cpp#l349) | Every probe database | [`read_u32_be`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Byte order, names | [`readTwoBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.h#l293), [`readThreeBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.h#l318), [`readFourBytes`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.h#l344) | Every probe database | [`read_three_bytes`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs) |
| Byte order, games: only the 3-byte event date | [`date`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4740) | Probe `compactdate` | [`decode_tags`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
