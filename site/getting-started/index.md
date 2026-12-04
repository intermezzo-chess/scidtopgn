---
title: "Overview"
description: "Who scidtopgn is for, the ways to use it, and how this site is organized."
permalink: getting-started/index.html
eleventyNavigation:
    key: "Getting started"
    order: 1
---
scidtopgn reads and writes the databases of SCID vs. PC 4: an index file (`.si4`), a name file (`.sn4`), and a game file (`.sg4`), with index format version 400. It is tested with SCID vs. PC 4.26. Other SCID programs and formats, such as the original SCID's `.si5` databases, aren't supported; [Overview and tested implementations](/compatibility/) says exactly what is.

## Ways to use it

- **Convert or search from the command line.** The `scidtopgn` command exports games as PGN, imports PGN, shows what a database holds, checks that every game can be read, and merges databases. Start with the [CLI quick start](/getting-started/cli-quick-start/), then see the [CLI](/cli/) section for each command.
- **Embed it in a Rust program.** The `scidtopgn` crate opens, creates, reads, searches, and changes databases, and parses and writes PGN. Start with the [Rust library quick start](/getting-started/library-quick-start/), then the [Rust library](/library/) guides and the [API reference](/api/scidtopgn/).
- **Write your own reader.** The [SCID database format](/format/) section describes each file byte by byte, separates the format's rules from scidtopgn's choices, and has [worked examples](/format/examples/).
- **Check interoperability with SCID.** The [Compatibility](/compatibility/) section has the [compatibility matrix](/compatibility/matrix/), what each operation [keeps and changes](/compatibility/preservation/), the [deliberate differences](/compatibility/differences/), and [how it is tested](/compatibility/testing/).

Before changing a database you care about, read [Working safely with database files](/getting-started/safety/).

## Finding your way

The menu lists each section and its pages. Search, at the top of each page, looks for words in the pages' text; the page finder looks for page titles. Each page has a table of contents for its sections, and each heading has a link to itself.

This site documents the `main` branch, and each page says which commit it was built from, so it can describe changes that aren't released yet. The [release notes](https://github.com/intermezzo-chess/scidtopgn/releases) list what each release changed. To report a mistake or improve a page, use its edit link, or [open an issue](https://github.com/intermezzo-chess/scidtopgn/issues).
