---
title: "Dates and event dates"
description: "How a game's date and its event date are packed into the index entry."
permalink: format/si4/dates/index.html
eleventyNavigation:
    key: "Dates and event dates"
    parent: "Index file (.si4)"
    order: 3
---
Bytes 25–28 hold the event date in the top 12 bits and the game's date in the low 20.

```text
 31    29 28     25 24      20 19               9 8      5 4       0
┌────────┬─────────┬──────────┬──────────────────┬────────┬─────────┐
│ event  │ event   │ event    │ year             │ month  │ day     │
│ year   │ month   │ day      │                  │        │         │
│ 3      │ 4       │ 5        │ 11               │ 4      │ 5       │
└────────┴─────────┴──────────┴──────────────────┴────────┴─────────┘
```

**Date.** The year is 0 to 2047, the month 0 to 12, and the day 0 to 31. 0 means the part is unknown. The parts aren't checked against each other, so a date such as February 31 can be stored.

```text
date = year << 9 | month << 5 | day
2022.12.19 = 0xFCD93 = 1,035,667
```

**Event date.** The month and day are stored as they are. The year is stored as a 3-bit code relative to the game's year:

```text
code = event year - game year + 4        1 to 7, for -3 to +3 years
event year = game year + code - 4
```

Code 0 means that there is no event date. So an event date whose year is unknown or more than three years from the game's year can't be stored, and a writer stores 0 in all 12 bits. An event date's month and day can be unknown.

SCID computes `game year - 3` as an unsigned number, so it also stores no event date for a game whose year is unknown, 1, or 2.

`tests/data/one.si4`, offset 207 (entry offset 25):

```text
98 ff cd 93 = 1001 1000 1111 1111 1100 1101 1001 0011

event year code  100   = 4   2022 + 4 - 4 = 2022
event month     1100   = 12
event day      01111   = 15                        2022.12.15
year     11111100110   = 2022
month           1100   = 12
day            10011   = 19                        2022.12.19
```

**PGN import.** How PGN date text becomes these parts isn't part of the format. SCID's reader stores a year over 2047 as 0, a month over 12 as 0 with the day, and a day over 31 as 0. It compares each part after converting it to 32 bits, which wraps a large number around: where `unsigned long` has 64 bits, `4294967297.01.01` is stored as 0001.01.01.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Packing | [`DATE_MAKE`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/date.h#l44), [`YEAR_MAX`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/date.h#l42), [`GetDate`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l280) | Probe `dates` | [`Date`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/date.rs), [`get_date`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| Event date | [`IndexEntry::GetEventDate`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l120), [`IndexEntry::SetEventDate`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l137) | Probe `dates`: 2015 to 2025 for a game in 2020, and game years 0 to 3 | [`get_event_date`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs), [`set_event_date`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/index.rs) |
| PGN dates | [`date_EncodeFromString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/date.cpp#l63), [`strGetUnsigned`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l1089) | Probe `dates`; `pgnscid` run on parts of 2³² or more | [`from_string`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/date.rs). Differs: [dates that aren't all digits, months above 12, and parts of 2³² or more](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases) |
