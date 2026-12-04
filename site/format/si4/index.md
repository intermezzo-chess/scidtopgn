---
title: "Index file (.si4)"
description: "The index file: a header, then one 47-byte entry per game."
permalink: format/si4/index.html
eleventyNavigation:
    key: "Index file (.si4)"
    parent: "SCID database format"
    order: 2
---
The index file holds a header with the database's settings, then one fixed-size entry for each game. An entry locates the game's record in the [game file](/format/sg4/), gives the IDs of its names in the [name file](/format/sn4/), and holds its date, result, ratings, ECO code, flags, and the fields SCID's searches use.

[Overview, scope, and terminology](/format/) states which version this describes, its terms, and [how each rule was checked](/format/sources/). Every integer is unsigned and big-endian. "SCID" means SCID vs. PC 4.26.

```text
offset 0                                     182                229
┌───────────────────────────────────────────┬──────────────────┬─────┬──────────────────┐
│ header, 182 bytes                         │ game 1, 47 bytes │ ... │ game N, 47 bytes │
└───────────────────────────────────────────┴──────────────────┴─────┴──────────────────┘
```

Game *n*, counted from 1, has its entry at offset 182 + 47 × (*n* − 1).
