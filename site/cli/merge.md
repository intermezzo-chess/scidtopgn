---
title: "Merge databases"
description: "Copy the games of several databases, deleted ones too, into a new database without converting them to PGN."
permalink: cli/merge/index.html
eleventyNavigation:
    key: "Merge databases"
    parent: "CLI"
    order: 6
---
```text
scidtopgn merge [OPTIONS] --output DATABASE DATABASE...
```

```bash
scidtopgn merge db1 db2 db3 -o merged               # create merged
scidtopgn merge db1 db2 -o merged --overwrite       # replace merged
```

`merge` copies every game of the source databases into a new database, in the order the sources are given and each source's games in order, as SCID's `scmerge` does. It copies each game as stored, without converting it to PGN and back, so the merged games are the same as the sources' games, and logically deleted games are copied and stay deleted. Only the names are rewritten: the new database holds each name its games use, stored as UTF-8, with frequencies that count its games. Like `scmerge`, it gives the new database no description and no custom flag names.

The sources aren't changed, and can be read-only. If the output database exists, `merge` refuses unless you pass `--overwrite`, and an output database that is also a source is always an error. The new database is written beside the output path and moved into place only once it is complete, so if a source can't be opened or read, or the games don't fit in one SCID database, `merge` leaves no database behind and an existing one unchanged. Replacing a database also removes its SCID tree cache (`.stc`), which would be out of date. The new files keep the permissions of the files they replace, so a read-only file is replaced by a read-only one.

## Merge arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `databases` | - | Yes | - | One or more source database paths (without file extension) |
| `--output` | `-o` | Yes | - | Output database path (without file extension) |
| `--overwrite` | - | No | - | Replace the output database if it exists |
| `--verbose` | `-v` | No | - | Show progress at each 10% of each source's games |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors or the summary. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings, errors, and the summary to this file, and with `--verbose` progress. See [Log file](/cli/reporting/#log-file) |

## Examples

These use copies of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). `five` has five games and `search` 24, 2 of them deleted. The merged database has all 29, and the deleted games stay deleted:

```console
$ scidtopgn merge five search -o merged
Done. 29 games merged from 2 databases into merged.
$ scidtopgn info merged
Total games: 29
Deleted games: 2
Active games: 27
Player names: 30
Event names: 17
Site names: 14
Round names: 17
Years of active games: 1985-2023
$ scidtopgn merge five search -o merged; echo "exit status $?"
Error: Output database 'merged' exists. Use --overwrite to replace.
exit status 1
$ scidtopgn merge five merged -o merged --overwrite; echo "exit status $?"
Error: The output database 'merged' is also a source, 'merged'
exit status 1
```

## Names

The new database's name file holds the names its games use, and no others, so a name that no game of a source uses isn't copied. Names are stored as UTF-8, so a source whose names [aren't UTF-8](/cli/#names-that-aren-t-utf-8) gets a warning for each such name, and the merged database stores it converted. Names that are the same in two sources are stored once. The games keep their names; only the IDs that refer to them change.

[Data preservation by operation](/compatibility/preservation/) says exactly what a merge keeps, and the library's [`Database::copy_game`](/api/scidtopgn/struct.Database.html#method.copy_game) copies a game the same way.
