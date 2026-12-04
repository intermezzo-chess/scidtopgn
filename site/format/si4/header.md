---
title: "File header and database metadata"
description: "The 182-byte index header: magic, version, base type, counts, auto-load game, description, and custom flag names."
permalink: format/si4/header/index.html
eleventyNavigation:
    key: "File header and database metadata"
    parent: "Index file (.si4)"
    order: 1
---
```text
 0               8    10       14     17     20                        128              182
┌───────────────┬─────┬────────┬──────┬──────┬─────────────────────────┬────────────────┐
│ magic         │ ver │ type   │games │ auto │ description             │ 6 custom flag  │
│ 8             │ 2   │ 4      │ 3    │ 3    │ 108                     │ names, 9 each  │
└───────────────┴─────┴────────┴──────┴──────┴─────────────────────────┴────────────────┘
```

| Offset | Bytes | Field | Values |
| --- | --- | --- | --- |
| 0 | 8 | Magic | `Scid.si` and a NUL: `53 63 69 64 2e 73 69 00` |
| 8 | 2 | Version | 400 (`01 90`) |
| 10 | 4 | Base type | A number for the kind of database, such as 1 in `tests/data/one.si4`; 0 if unset. SCID's interface chooses the number, and the file format doesn't interpret it |
| 14 | 3 | Number of games | 0 to 16,777,214, counting games marked as deleted |
| 17 | 3 | Auto-load game | 0 or 2: game 1. 1: none. Otherwise the game's number plus 1 |
| 20 | 108 | Description | At most 107 bytes and a NUL |
| 128 | 54 | Custom flag names | Six of 9 bytes, for custom flags 1 to 6: at most 8 bytes and a NUL each |
| **Total** | **182** | | |

A text field ends at its first NUL, and the bytes after that have no meaning. SCID doesn't clear all of them: a new header's fields start with only their first byte set, setting a description clears all but the field's last byte, which it clears only for a description of 107 bytes, and setting a custom flag's name clears its field. So they can hold unrelated data: in `tests/data/five.si4`, the description is empty but its last byte, at offset 127, is `65`, and the custom flag names hold pieces of a script. The format doesn't record a text encoding.

`tests/data/one.si4`, offset 0:

```text
53 63 69 64 2e 73 69 00   magic
01 90                     version 400
00 00 00 01               base type 1
00 00 01                  1 game
00 00 02                  auto-load game 1
00 00 ...                 no description
```

**SCID's behavior.** SCID 4.26 opens only version 400: it rejects a lower version as out of date and a higher one as too new. It doesn't check the file's size: extra bytes after the last entry are ignored.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Header layout | [`Index::WriteHeader`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l910), [`Index::Open`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l936) | Probes `fixtures`, `meta`, `empty` | [`IndexHeader`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Sizes and limits | [`INDEX_HEADER_SIZE`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l70), [`MAX_GAMES`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l36) and [`MAX_GAMES`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l1268), [`SCID_DESC_LENGTH`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l42), [`CUSTOM_FLAG_DESC_LENGTH`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l43) | Probes `fixtures`, `meta`; the maximum number of games, `limits` | [`INDEX_HEADER_SIZE`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs), [`MAX_GAMES`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Auto-load numbering | [`GetAutoLoad`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l675) | Probe `meta`: setting game 3 stores 4 | Kept as stored ([Append](/compatibility/preservation/#append)) |
| Text ends at a NUL, and what is cleared | [`Index::Init`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l822), [`Index::SetDescription`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l1237), [`SetCustomFlagDesc`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l669) | `tests/data/five.si4`, probe `meta` | Kept as stored |
| Version check | [`SCID_VERSION`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l977), [`SCID_VERSION`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/common.h#l53), [`SCID_OLDEST_VERSION`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/common.h#l54) | Probes `v300`, `v399`, `v401` | [`IndexHeader`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs): the same, and [other versions are rejected](/compatibility/#supported-format) |
