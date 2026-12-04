---
title: "Blocks, offsets, and record boundaries"
description: "How records are laid out in blocks of the game file, and where each one starts and ends."
permalink: format/sg4/records/index.html
eleventyNavigation:
    key: "Blocks, offsets, and record boundaries"
    parent: "Game file (.sg4)"
    order: 1
---
```text
offset 0                                131072                   262144
┌──────────┬──────────┬──────┬─────────┬──────────┬─────────────┬───────────
│ record   │ record   │ ...  │ zeros   │ record   │ zeros       │ record ...
└──────────┴──────────┴──────┴─────────┴──────────┴─────────────┴───────────
└────────────── block 0 ───────────────┘└────── block 1 ───────┘└─ last block, which ends
                                                                   after its last record
```

- The file is divided into blocks of 131,072 bytes. The last block can be shorter.
- A record is wholly inside one block. A writer that can't fit a record in the rest of the last block fills the block with zeros and starts the record at the next one.
- An [index entry](/format/si4/entries/) gives a record's offset, in 32 bits, and its length, 1 to 131,071 bytes. Nothing in the game file marks where a record starts, and records can be in any order.
- Bytes that no entry refers to are unused: the padding, and the old record of a game that was replaced. They stay until the database is compacted.

**A record's length has to come from the index.** A record can't be found by scanning for a byte: 0 and 15, which end its parts, can also be part of a string, a NAG, or a flag, and comments come after the end of the moves.

**SCID's behavior.** SCID reads a record only if its first and last bytes are in the same block, and reports the game as corrupt otherwise. A record of length 0 is corrupt too. Bytes after the last comment inside a record's length are ignored.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Blocks and padding | [`GF_BLOCKSIZE`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/gfile.h#l25), [`GFile::AddGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/gfile.cpp#l265), [`GFile::Flush`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/gfile.cpp#l169) | Probe `blocks`: 8 records in 5 blocks, with the padding checked | [`add_game`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/gfile.rs) |
| Reading a record | [`GFile::ReadGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/gfile.cpp#l240) | Probes `cross`, `zero`, `truncated`, `after` | [`read_game`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/gfile.rs). Differs: [reads a record that crosses a block](/compatibility/#files-scid-refuses-or-misreads) |
| Replaced records | [`gfile->AddGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l8877) | [`update-*` scenarios](/compatibility/testing/#scenarios) | [The same](/compatibility/preservation/#update) |
