---
title: "Name file (.sn4)"
description: "The name file: player, event, site, and round names, each with an ID and a frequency."
permalink: format/sn4/index.html
eleventyNavigation:
    key: "Name file (.sn4)"
    parent: "SCID database format"
    order: 3
---
The name file holds the names of a database's players, events, sites, and rounds, each once. [Index entries](/format/si4/entries/#name-ids) refer to them by ID.

[Overview, scope, and terminology](/format/) states which version this describes, its terms, and [how each rule was checked](/format/sources/). Every integer is unsigned and big-endian. "SCID" means SCID vs. PC 4.26.

```text
offset 0          36
┌────────────────┬─────────┬────────┬───────┬────────┐
│ header, 36     │ players │ events │ sites │ rounds │   each section: its name records
└────────────────┴─────────┴────────┴───────┴────────┘
```

The sections follow each other without padding or offsets, so a reader has to read each record to find the next section.
