---
title: "scidtopgn"
description: "A Rust library and command-line tool that converts between SCID vs. PC databases and PGN."
permalink: index.html
layout: scidtopgn_page.liquid
templateEngineOverride: md
date: git Last Modified
eleventyNavigation:
    key: "Home"
    order: 0
---
scidtopgn is a Rust library and a command-line tool for SCID vs. PC 4 chess databases: the `.si4`, `.sn4`, and `.sg4` files of index format version 400. It exports a database's games as PGN, imports PGN into a new or existing database, and searches, merges, checks, and changes databases so that SCID vs. PC still reads them. It runs on Windows, macOS, and Linux.

scidtopgn isn't the SCID application. It doesn't show games or boards, and it doesn't offer SCID's position, material, or opening-tree searches. It converts between SCID databases and PGN, and changes a database's games, as SCID would.

![scidtopgn exporting and importing games in a terminal](/assets/scidtopgn.gif)

## Where to start

- **[Getting started](/getting-started/)**: what the project is for, [installation](/getting-started/installation/), and short walkthroughs of the [command-line tool](/getting-started/cli-quick-start/) and the [Rust library](/getting-started/library-quick-start/).
- **[CLI](/cli/)**: each command of `scidtopgn`, its options, its output, and its exit statuses.
- **[Rust library](/library/)**: guides to the `scidtopgn` crate, and its [API reference](/api/scidtopgn/).
- **[SCID database format](/format/)**: the binary layout of each of the three files, with worked examples, for anyone writing their own reader.
- **[Compatibility](/compatibility/)**: what is tested against SCID vs. PC 4.26, what each operation keeps, and where scidtopgn deliberately differs.

## About this site

This site documents the `main` branch, and each page says which commit it was built from. A release can differ from it: see the [release notes](https://github.com/intermezzo-chess/scidtopgn/releases) and the [API documentation on docs.rs](https://docs.rs/scidtopgn) for a release. Each page has a link to edit its source in the repository.

scidtopgn is licensed under the [GNU General Public License, version 3 or later](https://github.com/intermezzo-chess/scidtopgn/blob/main/LICENSE). Parts of the library are derived from [Scid](https://scid.sourceforge.net/) and [Scid vs. PC](https://scidvspc.sourceforge.net/) by Shane Hudson and others.
