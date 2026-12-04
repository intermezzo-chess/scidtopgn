---
title: "Format limits and validation rules"
description: "The largest values the format holds, which limits are SCID's, and what a reader should check."
permalink: format/limits/index.html
eleventyNavigation:
    key: "Format limits and validation rules"
    parent: "SCID database format"
    order: 5
---
| What | Limit | Comes from |
| --- | --- | --- |
| Games | 16,777,214 | SCID's limit. The 3-byte count holds one more |
| Players, events, sites, rounds | 1,048,575, 524,287, 524,287, 262,143 | SCID's limit, from the [width of an ID](/format/si4/entries/#name-ids) |
| Name | 255 bytes | 1-byte length |
| Record | 131,071 bytes | 17-bit length, and the [block](/format/sg4/records/) |
| Record offset | 4,294,967,295 | 4 bytes |
| Tag name | 240 bytes | [Higher bytes are codes](/format/sg4/tags/#tags) |
| Tag value | 255 bytes | 1-byte length. SCID 4.26 [can't read 255 safely](/format/sg4/tags/#tags) |
| Tag names of a game | 40 | Besides tags with fields of their own. SCID's limit: a later tag with one of those names replaces its value, and a 41st name overruns 4.26's array, which [crashed the builds tried](/format/sg4/tags/#tags). The record can have more. scidtopgn reads them, but doesn't write them |
| Year in the index | 2047 | 11 bits |
| Event date in the index | 3 years from the game's year | [3 bits](/format/si4/dates/) |
| Rating | 4,095 | 12 bits. SCID reads more than 4,000 as 4,000, and its PGN import stores at most that |
| Half-moves | Stored modulo 1,024 | 10 bits. The record can have more |
| Counts of variations, comments, and NAGs | 50 | [4-bit codes](/format/si4/entries/#result-and-counts). The record can have more |
| NAGs of a move | 7 | SCID's limit. The record can have more |
| Pieces of a side | 16 | 4-bit piece number |
| Depth of variations | None | scidtopgn [limits it](/compatibility/differences/#deliberate-differences) |

A reader of files it didn't write should check:

1. **Index:** the magic, version 400, and that the file has 182 + 47 × games bytes. SCID ignores more.
2. **Names:** the magic, that each record fits in the file, the [prefix, length, and ID](/format/sn4/front-coding/), and the order if it looks names up by it.
3. **Entries:** that each name ID is below its section's count, the length isn't 0, the record is inside the game file, and it doesn't cross a block.
4. **Records:** that each part ends inside the record, each piece number exists, each value fits its piece, each destination is on the board, each variation follows a move, and each comment has its NUL. Legality needs the rules of chess.

A checked field isn't always right: [derived fields](/format/si4/search-fields/), counts, and frequencies can be recomputed and compared.
