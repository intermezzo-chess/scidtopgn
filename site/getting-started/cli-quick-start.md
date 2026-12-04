---
title: "CLI quick start"
description: "Export a SCID database to PGN, import PGN into a new database, and check the result."
permalink: getting-started/cli-quick-start/index.html
eleventyNavigation:
    key: "CLI quick start"
    parent: "Getting started"
    order: 2
---
These examples use `five`, a database of five games that is one of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). To follow along, copy `five.si4`, `five.sn4`, and `five.sg4` into an empty directory, or use a copy of a database of your own.

```bash
# dump a SCID database to PGN
scidtopgn /path/to/database

# save it to a file
scidtopgn /path/to/database -o output.pgn

# go the other direction — PGN into a fresh SCID database
scidtopgn import games.pgn -o mydb
```

Specify database paths *without* extensions — use `mydb`, not `mydb.si4`.

With a subcommand, put options after it: `scidtopgn export mydb --games 1-5`, not `scidtopgn --games 1-5 export mydb`. Options before a subcommand are rejected, and the error shows the corrected command when it can.

## Export a database to PGN

Name the database, without an extension, to write its games as PGN to standard output. `-o` writes them to a file instead:

```console
$ scidtopgn five -o games.pgn
$ scidtopgn five --count
5 games
```

`games.pgn` now holds the five games, each with its tags, moves, comments, and variations. `scidtopgn` doesn't replace a file that already exists unless the `export` subcommand is given `--overwrite`; see [Export games](/cli/export/).

## Import PGN into a new database

`import` reads a PGN file, or standard input with `-`, and writes the games to the database `-o` names:

```console
$ scidtopgn import games.pgn -o mydb
$ scidtopgn info mydb
Total games: 5
Deleted games: 0
Active games: 5
Player names: 10
Event names: 3
Site names: 3
Round names: 5
Years of active games: 2022-2022
```

The new database is `mydb.si4`, `mydb.sn4`, and `mydb.sg4`, and SCID vs. PC can open it. Running the same import again appends the five games a second time, because import appends to a database that exists. `--overwrite` replaces it instead; see [Import PGN and append games](/cli/import/) before using either on a database you want to keep.

## Check a database

`validate` reads every game and reports each one it can't, and what would make SCID refuse the database:

```console
$ scidtopgn validate mydb
5 games checked, 0 damaged, 0 name problems
```

## Next steps

- [CLI overview](/cli/): the conventions every command shares.
- [Search games by their headers](/cli/search/): export only the games that match.
- [Working safely with database files](/getting-started/safety/): backups, appending, and replacing.
