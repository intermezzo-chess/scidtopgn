---
title: "Header, sections, IDs, and frequencies"
description: "The 36-byte name header, the four sections, and the widths of name IDs and frequencies."
permalink: format/sn4/header/index.html
eleventyNavigation:
    key: "Header, sections, IDs, and frequencies"
    parent: "Name file (.sn4)"
    order: 1
---
```text
 0               8          12     15     18     21     24     27     30     33     36
┌───────────────┬──────────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┐
│ magic         │timestamp │player│event │site  │round │player│event │site  │round │
│ 8             │ 4        │count │count │count │count │max   │max   │max   │max   │
└───────────────┴──────────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┘
                             3 bytes each: number of names, then maximum frequency
```

| Offset | Bytes | Field | Values |
| --- | --- | --- | --- |
| 0 | 8 | Magic | `Scid.sn` and a NUL: `53 63 69 64 2e 73 6e 00` |
| 8 | 4 | Timestamp | Not used. `pgnscid` writes 0 |
| 12 | 3 | Number of players | 0 to 1,048,575 |
| 15 | 3 | Number of events | 0 to 524,287 |
| 18 | 3 | Number of sites | 0 to 524,287 |
| 21 | 3 | Number of rounds | 0 to 262,143 |
| 24 | 3 | Maximum player frequency | 0 to 16,777,215 |
| 27 | 3 | Maximum event frequency | 0 to 16,777,215 |
| 30 | 3 | Maximum site frequency | 0 to 16,777,215 |
| 33 | 3 | Maximum round frequency | 0 to 16,777,215 |
| **Total** | **36** | | |

There is no version field. The index file's version covers all three files.

## Name records

```text
┌─────────┬───────────┬────────┬───────────────┬─────────────────┐
│ ID      │ frequency │ length │ prefix length │ suffix          │
│ 2 or 3  │ 1, 2 or 3 │ 1      │ 1, not in the │ length − prefix │
│         │           │        │ first record  │ length          │
└─────────┴───────────┴────────┴───────────────┴─────────────────┘
```

| Field | Bytes | Decided by |
| --- | --- | --- |
| ID | 2 if the section has fewer than 65,536 names, otherwise 3 | The section's number of names |
| Frequency | 1 if the section's maximum frequency is at most 255, 2 if it is at most 65,535, otherwise 3 | The header's maximum frequency, even if no name in the section has it |
| Length | 1 | The whole name's length in bytes, 0 to 255 |
| Prefix length | 1, or 0 in the first record of each section | How many bytes to take from the start of the previous name |
| Suffix | Length minus prefix length | The rest of the name's bytes |

A section with fewer than 256 names still has 2-byte IDs: only frequencies can take 1 byte.

| Names in the section | ID bytes | | Maximum frequency | Frequency bytes |
| --- | --- | --- | --- | --- |
| 255 | 2 | | 255 | 1 |
| 256 | 2 | | 256 | 2 |
| 65,535 | 2 | | 65,535 | 2 |
| 65,536 | 3 | | 65,536 | 3 |

`tests/data/one.sn4`, the whole file:

```text
0x00  53 63 69 64 2e 73 6e 00                          magic
0x08  00 00 00 00                                      timestamp
0x0c  00 00 02  00 00 01  00 00 01  00 00 01           2 players, 1 event, 1 site, 1 round
0x18  00 00 01  00 00 01  00 00 01  00 00 01           maximum frequencies
      ID     freq len prefix
0x24  00 00  01   0d         "Hossain, Enam"           first player: no prefix length
0x35  00 01  01   0a  00     "Murshed, N"
0x44  00 00  01   19         "47th ch-Bangahbandhu 2022"
0x61  00 00  01   09         "Dhaka BAN"
0x6e  00 00  01   03         "5.6"
```

**IDs** number a section's names from 0. Each is less than the number of names, and no two are the same. They don't follow the order of the records: SCID gives a name the next ID when it is added, and a new name's record can come anywhere. `tests/data/five.sn4` lists its players with IDs 2, 9, 0, 6, 7, 3, 1, 5, 8, 4.

**Frequencies** count the uses of a name by index entries, counting deleted games, and counting a player twice for a game against itself. A name no game uses can stay, with frequency 0.

**SCID's behavior.** SCID doesn't rely on the stored frequencies: it counts them again when it opens a database, unless a fast open is requested. The maximum frequency rises with a name's frequency, but SCID doesn't lower it when that frequency falls. SCID doesn't check that a frequency fits in 3 bytes: it writes the frequency and the maximum modulo 16,777,216, but chooses the records' width by the maximum before that. If what is left of the maximum gives another width, reading the file can fail, or misinterpret its data: `NameBase::ReadNameFile` returned a name other than the one written, without an error (`limits`), and SCID saved a game of a player against themselves to a database of 8,388,607 such games without an error, and then crashed when it opened the database. If it gives 3 bytes, the file is read, with the wrong frequency: after adding 32,769 such games, both were 65,536. scidtopgn instead [recounts references before writing and rejects a final count above the limit](/compatibility/preservation/#name-frequencies-and-the-storage-limit).

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Header layout | [`NameBase::WriteHeader`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l74), [`NameBase::OpenNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l99) | Probe `fixtures`, every probe database | [`read_sn4`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs), [`write_sn4`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs) |
| Record layout | [`NameBase::ReadNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l149), [`NameBase::WriteNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l259) | Every probe database | The same functions |
| ID width | [`numNames`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l182), [`numNames`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l282) | Probes `names255`, `names256`, `names65535`, `names65536`, `names66000` | The same functions |
| Frequency width | [`maxFrequency`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l191), [`maxFrequency`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l289) | The same probes, with those numbers as frequencies; `maxfreq` for a maximum no name has | The same functions |
| IDs | [`numNames`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l384) | Every probe database | [`add_name`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs). Differs: [names can get new IDs](/compatibility/preservation/#names-that-aren-t-utf-8) |
| Most names | [`NAME_MAX_ID`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.h#l46), [`NAME_MAX_ID`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l361) | Probe `limits` | [`max_id`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs) |
| Frequencies | [`NameBase::IncFrequency`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.h#l254), [`recalcNameFrequencies`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l310), [`fastOpen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1047) | Probes `names*`, `limits`, `frequency`; opening `tests/data/castling`, whose frequencies are 0, with and without `-fast` | [`increment_frequency`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs). Differs: [counts before writing and checks the limit](/compatibility/preservation/#name-frequencies-and-the-storage-limit) |
| Timestamp | [`SetTimeStamp`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l256) | Every probe database has 0 | Kept as stored |
