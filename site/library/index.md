---
title: "Overview and core types"
description: "The scidtopgn crate: its core types, how games are numbered, and a guide to the library pages."
permalink: library/index.html
eleventyNavigation:
    key: "Rust library"
    order: 3
---
The [`scidtopgn` crate](https://crates.io/crates/scidtopgn) reads and writes SCID vs. PC 4 databases, and converts between them and PGN. The command-line tool is built on it, so it can do everything the tool does, and more: change, delete, and undelete games, find twins, and compact a database.

## Core types

| Type | What it is |
|------|------------|
| [`Database`](/api/scidtopgn/struct.Database.html) | An open database: its index, names, and game file. Reads, adds, copies, replaces, deletes, and searches games, and writes the changes |
| [`Game`](/api/scidtopgn/struct.Game.html) | A game's tags, its moves with their variations and annotations, and its starting position. [`Game::to_pgn`](/api/scidtopgn/struct.Game.html#method.to_pgn) writes it as PGN |
| [`IndexEntry`](/api/scidtopgn/struct.IndexEntry.html) | A game's entry in the index file: its date, result, ratings, ECO code, flags, and name IDs, read without decoding the game |
| [`PgnParser`](/api/scidtopgn/struct.PgnParser.html) | Reads games from PGN text, bytes, or a reader, one at a time. [`parse_pgn`](/api/scidtopgn/fn.parse_pgn.html) and [`parse_single_game`](/api/scidtopgn/fn.parse_single_game.html) read them all at once |
| [`PgnWarning`](/api/scidtopgn/struct.PgnWarning.html) | A problem in a PGN game that didn't stop it from being read |
| [`HeaderSearch`](/api/scidtopgn/struct.HeaderSearch.html) | What [`Database::search_header`](/api/scidtopgn/struct.Database.html#method.search_header) looks for |
| [`TwinOptions`](/api/scidtopgn/struct.TwinOptions.html) | What makes two games twins for [`Database::delete_twins`](/api/scidtopgn/struct.Database.html#method.delete_twins) |
| [`Error`](/api/scidtopgn/enum.Error.html) | Every error the crate returns, through [`Result`](/api/scidtopgn/type.Result.html) |

Chess rules come from [`shakmaty`](https://crates.io/crates/shakmaty), which the crate re-exports as `scidtopgn::shakmaty`, so a game's starting position is a `shakmaty::Chess`.

**Games are numbered from 0** in the library, in the order they were added, and from 1 in error messages and in the command-line tool. A game that SCID has logically deleted keeps its number, and the methods that read games include it.

## The guides

- [Open and create databases](/library/open/)
- [Read games and metadata](/library/read/)
- [Parse PGN and handle parser warnings](/library/pgn/)
- [Create games and export PGN](/library/export/)
- [Add, copy, and update games](/library/write/)
- [Search game headers](/library/search/)
- [Delete, undelete, and identify twins](/library/delete/)
- [Compact games and names](/library/compact/)
- [Save, discard, and close](/library/save/)
- [Errors and damaged data](/library/errors/)
- [Threading and shared access](/library/threads/)
- [API reference](/library/api/), generated from the same commit as this site

Each example on these pages is compiled and run as a test of the crate, and works in a temporary directory made with the [`tempfile`](https://crates.io/crates/tempfile) crate.

## In brief

`update_game()` replaces a game and keeps its number; writing the change deletes SCID's tree cache (`.stc`), which would be out of date. `delete_game()` marks a game as logically deleted, as SCID does, and `undelete_game()` reverses it; the game's record and number stay until the database is compacted. `compact_games()` removes deleted games and replaced records and renumbers the games that are left, and `compact_names()` removes names that no game uses, as SCID's Compact commands do. `copy_game()` copies a game from another database as stored, without decoding it, as `merge` does. `delete_twins()` finds twin games, such as copies imported twice, and marks the copies SCID vs. PC's Delete Twin Games command would delete as logically deleted. `TwinOptions` selects what twins have in common and which twin to delete; its defaults are those of SCID's Delete Twin Games window. `search_header()` returns the games that match a `HeaderSearch`, as SCID vs. PC's header search selects them, reading only the index and names; its defaults are those of SCID's search window. Writing a database stores its names as UTF-8 and merges names that read the same, as described in [Names that aren't UTF-8](/cli/#names-that-aren-t-utf-8); `converted_names()` lists the names that weren't UTF-8 when read. `games()` and `get_game()` include games that SCID has logically deleted, unlike the CLI's export. The [API documentation](/api/scidtopgn/) shows how to skip them and covers the rest of the library. To build it locally, run `cargo doc -p scidtopgn --open`. From 1.0.0 on, the library follows semantic versioning; [Compatibility from 1.0](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/RELEASING.md#compatibility-from-10) says what counts as a breaking change, including for the minimum supported Rust version.
