---
title: "Import PGN and append games"
description: "Read PGN into a new database or append it to one: overwriting, standard input, skipped games, warnings, and what a failed write leaves."
permalink: cli/import/index.html
eleventyNavigation:
    key: "Import PGN and append games"
    parent: "CLI"
    order: 3
---
```text
scidtopgn import [OPTIONS] --output DATABASE PGN_FILE
```

```bash
scidtopgn import games.pgn -o mydb               # create or append
scidtopgn import games.pgn -o mydb --overwrite    # start fresh
scidtopgn import - -o mydb                        # read from stdin
scidtopgn import games.pgn -o mydb --on-error=abort  # strict mode
```

By default, import appends to an existing database. Games that can't be read or stored, such as one whose record is longer than 131,071 bytes, get skipped with a warning unless you pass `--on-error=abort`. Then import stops at the first such game, and the database is left as it was, or isn't created. If the PGN file or stdin can't be read part way, import stops the same way, whichever `--on-error` you pass. A [name-frequency overflow](/compatibility/preservation/#name-frequencies-and-the-storage-limit) also stops import under either policy and discards the whole batch, including earlier accepted games.

Appending writes the name and index files in a temporary directory beside the database, and replaces the originals only once both are complete. If that fails, for example because the disk is full, the two files are as they were and the database reads the same games as before. Running the import again doesn't duplicate any game. The new games' records may stay at the end of the game file as unused bytes, which SCID's Compact games command removes.

This has some limits:

- The new files need disk space alongside the old ones, and the database's directory must be writable, even if its files are.
- A read-only or symbolically linked `.si4` or `.sn4` file makes the import fail when it writes the database, because replacing the file would ignore its protection or leave the file it links to out of date.
- Replacing the files breaks hard links to them. The new files keep the old files' permissions, but not their owner, access control lists, or extended attributes.
- A killed process can leave a directory named `.scidtopgn-compact-*` beside the database. If it holds no `old.*` files, it can be removed. If it does, which takes a kill during the few renames that swap the files in, or a failed rename that can't be undone, they are the original files, and a database file can be missing. Move them back over the database's files to open the database as it was.
- This doesn't protect against a power loss, or other programs writing to the database at the same time.

Import reads the same PGN notation as SCID, such as `0-0`, `ed` for `exd5`, `e2-e4`, or `N` for a novelty. Problems that don't stop a game from being imported, such as castling after the king has moved and returned, are printed as warnings. [PGN compatibility](/compatibility/pgn/) lists each notation and where `scidtopgn` differs from SCID.

## Import arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `pgn_file` | - | Yes | - | PGN file to import (use `-` for stdin) |
| `--output` | `-o` | Yes | - | Output database path (without file extension) |
| `--overwrite` | - | No | - | Overwrite existing database instead of appending. The new files keep the old files' permissions, so a read-only file is replaced by a read-only one. Also removes its SCID tree cache (`.stc`), which would be out of date |
| `--on-error` | - | No | `skip` | Error handling strategy: `skip` or `abort` |
| `--verbose` | `-v` | No | - | Show progress at each 10% of the PGN file read, or, from stdin, the number of games read once a second, and a summary |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors or skipped games. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings and errors to this file, and with `--verbose` progress and a summary. See [Log file](/cli/reporting/#log-file) |

With `--quiet` and the default `--on-error skip`, import doesn't report the games it skips for recoverable errors, and it still exits with status 0 if it otherwise succeeds. Fatal errors, including name-frequency overflow, still exit with status 1. Add `--log` to keep a record of them, or use `--on-error abort` to make a bad game an error.

## Examples

These use copies of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). `five.pgn` has five games. Importing it creates a database, and importing it again appends the same games:

```console
$ scidtopgn import five.pgn -o mydb
$ scidtopgn import five.pgn -o mydb --verbose 2>&1 | tail -n 1
Done. 5 games imported, 0 skipped. Database now has 10 games (was 5).
$ scidtopgn import five.pgn -o mydb --overwrite
$ scidtopgn mydb --count
5 games
```

A game with an illegal move is skipped with a warning, and the others are imported. With `--on-error abort`, nothing is:

```console
$ printf '[Event "A"]\n\n1. e4 e5 *\n\n[Event "B"]\n\n1. e4 Ke7 Ke2 *\n' > two.pgn
$ scidtopgn import two.pgn -o skipped; echo "exit status $?"
Warning: skipping PGN game 2, starting at line 5: Invalid move "Ke7" at line 7: illegal san
exit status 0
$ scidtopgn import two.pgn -o aborted --on-error abort; echo "exit status $?"
Error: PGN game 2, starting at line 5

Caused by:
    0: Invalid move "Ke7" at line 7
    1: illegal san
exit status 1
$ ls aborted.si4 2>/dev/null || echo "no database"
no database
```

## Text encoding

PGN is read as UTF-8. A file, or part of one, that isn't valid UTF-8, such as a Latin-1 file, is read as Windows-1252, and each game with such bytes gets a warning. A UTF-8 byte order mark at the start of the file is skipped. Names are stored as UTF-8, as SCID vs. PC stores them. [Tags, names, ratings, and text handling](/compatibility/pgn/tags-and-text/) gives the details, and [Names that aren't UTF-8](/cli/#names-that-aren-t-utf-8) what appending does to a database whose names aren't UTF-8.

## Limits

A game's record can be at most 131,071 bytes, and a tag value at most 255 bytes, as in SCID. A database can hold at most 16,777,214 games. A game that doesn't fit is skipped, or stops the import with `--on-error abort`. [Format limits and validation rules](/format/limits/) lists every limit.

## Trees and other files

A new database is written beside its path and moved into place only once every game is added, so a failed import leaves no database, or the one `--overwrite` would have replaced. Appending games keeps SCID's tree cache (`.stc`): SCID ignores results cached for another number of games. `--overwrite` removes it, because SCID would use it for the new database once that has as many games as the old one.
