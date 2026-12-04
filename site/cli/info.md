---
title: "Inspect database information"
description: "Show the number of stored, deleted, and active games, the number of names of each kind, and the years of a database's games."
permalink: cli/info/index.html
eleventyNavigation:
    key: "Inspect database information"
    parent: "CLI"
    order: 4
---
```text
scidtopgn info [OPTIONS] DATABASE
```

```bash
scidtopgn info /path/to/database
```

```text
Total games: 5
Deleted games: 2
Active games: 3
Player names: 10
Event names: 3
Site names: 3
Round names: 5
Years of active games: 2022-2022
```

Total games counts every stored game, and Active games those export writes. The name counts are the names stored in the database's name file, which can include names used only by deleted games. The years come from active games with a known date, or are `unknown`. `info` reads only the index and name files, so it works even when some games are damaged. It accepts `--quiet` and `--log`.

## Arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `database` | - | Yes | - | Path to SCID database (without file extension) |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors. The output is still written to stdout |
| `--log` | - | No | - | Also append warnings and errors to this file. See [Log file](/cli/reporting/#log-file) |

`info` has no `--verbose`. Its output goes to stdout, and isn't written to the log. Warnings, such as of [names that aren't UTF-8](/cli/#names-that-aren-t-utf-8), go to stderr. If the database can't be opened, `info` prints an error and exits with status 1.

## Example

The `search` fixture, one of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data), has 24 games, 2 of them logically deleted:

```console
$ scidtopgn info search
Total games: 24
Deleted games: 2
Active games: 22
Player names: 20
Event names: 14
Site names: 11
Round names: 12
Years of active games: 1985-2023
```

To check that the games themselves can be read, use [`validate`](/cli/validate/), which reads every record. To count only the games that match a search, use [`--count` with search options](/cli/search/).
