---
title: "Three-file architecture and relationships"
description: "How the index, name, and game files refer to each other, and what a reader needs from each."
permalink: format/architecture/index.html
eleventyNavigation:
    key: "Three-file architecture and relationships"
    parent: "SCID database format"
    order: 1
---
```text
 .si4                              .sn4
┌──────────────────────┐          ┌──────────────────────────┐
│ header               │          │ header                   │
├──────────────────────┤          ├──────────────────────────┤
│ entry for game 1     │─ IDs ───▶│ players, events, sites,  │
│   name IDs           │          │ rounds: ID, frequency,   │
│   offset and length  │─┐        │ name                     │
│   date, result, ...  │ │        └──────────────────────────┘
├──────────────────────┤ │         .sg4
│ entry for game 2     │ │        ┌──────────────────────────┐
│ ...                  │ └───────▶│ record: tags, start      │
└──────────────────────┘          │ position, moves, comments│
                                  └──────────────────────────┘
```

- **The index comes first.** It says how many games there are and where each record is. A game's number is its entry's position.
- **Names** are found by ID. White and Black share the player section.
- **Records** are found by offset and length. A record alone doesn't give the names, date, result, ratings, or ECO code of its game, and an entry alone doesn't give the moves.
- **Finding games by their header** needs only the index and the names, for the fields those hold. Searching another tag, such as `Annotator`, needs the record too, which SCID's header search then reads ([`readGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l17680)). Decoding moves needs the record from its start, because a move's meaning depends on the position.

Nothing ties the three files together but these references: there is no shared identifier or checksum, so a file restored from another copy can't be detected reliably. A reference that doesn't fit can show it, and so can [derived fields](/format/limits/) that don't match the game, as when an index entry's home pawns don't match its record's moves. The separate files don't make it safe for two programs to write to a database at once.

SCID can also keep a `.stc` file, a cache of its opening tree, which isn't needed to read a database. See [Tree cache](/compatibility/preservation/#tree-cache).
