---
title: "Overview and command conventions"
description: "The scidtopgn command: its five subcommands, database paths, where output and messages go, and exit statuses."
permalink: cli/index.html
eleventyNavigation:
    key: "CLI"
    order: 2
---
The `scidtopgn` command converts between SCID databases and PGN. It has five subcommands:

| Command | What it does | Page |
|---------|--------------|------|
| `export` | Writes a database's games as PGN, all of them or those that match a search | [Export games](/cli/export/), [Search games by their headers](/cli/search/) |
| `import` | Reads PGN into a new database, or appends it to one | [Import PGN and append games](/cli/import/) |
| `info` | Shows the number of games and names in a database | [Inspect database information](/cli/info/) |
| `validate` | Reads every game and reports each one that can't be read, and what makes SCID refuse the database | [Validate a database](/cli/validate/) |
| `merge` | Copies the games of databases into a new one, without converting them | [Merge databases](/cli/merge/) |

`scidtopgn --help` lists them, and `scidtopgn COMMAND --help` gives each one's options. `scidtopgn --version` prints the version.

## Usage

```text
scidtopgn [OPTIONS] DATABASE           export, the default
scidtopgn export [OPTIONS] DATABASE
scidtopgn import [OPTIONS] --output DATABASE PGN_FILE
scidtopgn info [OPTIONS] DATABASE
scidtopgn validate [OPTIONS] DATABASE
scidtopgn merge [OPTIONS] --output DATABASE DATABASE...
```

A database without a subcommand is exported, so `scidtopgn mydb` is the same as `scidtopgn export mydb`, apart from `--overwrite`, which only the `export` subcommand accepts. Without a database or a subcommand, `scidtopgn` prints an error and exits with status 1.

## Conventions

- **Database paths have no extension.** Specify database paths *without* extensions — use `mydb`, not `mydb.si4`. The command finds `mydb.si4`, `mydb.sn4`, and `mydb.sg4`, as [Working safely with database files](/getting-started/safety/) describes.
- **Options come after the subcommand.** With a subcommand, put options after it: `scidtopgn export mydb --games 1-5`, not `scidtopgn --games 1-5 export mydb`. Options before a subcommand are rejected, and the error shows the corrected command when it can.
- **Results go to standard output.** PGN without `-o`, the `--count` line, and `info`'s output are written to stdout. Warnings, errors, progress, and summaries go to stderr, and with `--log` to a log file too. `validate` writes its report to stderr, and nothing to stdout.
- **Standard input.** `import -` reads PGN from stdin. No other command reads stdin.
- **Messages.** `--verbose` adds progress and a summary, `--quiet` writes nothing to stderr, and `--log` keeps a copy of the messages in a file. [Logging, warnings, and exit statuses](/cli/reporting/) describes how they combine.

## Exit statuses

| Status | Meaning |
|--------|---------|
| 0 | The command succeeded. Warnings, such as of a skipped PGN game, don't change it |
| 1 | The command failed, for example because a file couldn't be opened or written, or a log couldn't be written to. For `validate`, at least one game is damaged or there is a name problem |
| 2 | The arguments are wrong, such as an unknown option, a missing value, or options before a subcommand, and nothing was run. For `validate`, also that the check couldn't finish |

[Logging, warnings, and exit statuses](/cli/reporting/) gives the details, including when import's status 1 doesn't mean no games were imported.

## Names that aren't UTF-8

The C++ reference converter stores the player, event, site, and round names of a Latin-1 or Windows-1252 PGN file as they are, and other programs may too, so a name file can hold names that aren't valid UTF-8. Export, append, `info`, `validate`, and `merge` read the bytes of such a name that aren't valid UTF-8 as Windows-1252, as import reads PGN, and print a warning for each name, such as `read player name "Müller, Hans" that isn't UTF-8 as Windows-1252`.

**Appending to such a database rewrites its names as UTF-8**, as scidtopgn stores the names of PGN it imports. If a name was stored both ways, for example `Müller, Hans` once as Latin-1 and once as UTF-8, the two become one name, and the names get new IDs, because SCID can't open a name file that holds the same name twice. Every game keeps its names. Export, `info`, and `validate` don't change the database, and `merge` doesn't change its sources.

The `latin1` fixture holds such names:

```console
$ scidtopgn info latin1
Warning: read player name "Müller, Hans" that isn't UTF-8 as Windows-1252
Warning: read player name "Peña, José" that isn't UTF-8 as Windows-1252
Warning: read player name "Šimek, Jan" that isn't UTF-8 as Windows-1252
Warning: read event name "Événement" that isn't UTF-8 as Windows-1252
Warning: read site name "Zürich" that isn't UTF-8 as Windows-1252
Total games: 2
Deleted games: 0
Active games: 2
Player names: 4
Event names: 1
Site names: 1
Round names: 2
Years of active games: 2024-2024
```

## Large databases

Each command holds the database's index and names in memory, about 60 bytes for each game: about 275 MB for the 4.9 million games of Caissabase. Its time grows with the number of games. On an Apple M1 Max, for Caissabase:

| Command | Time | Memory |
|---------|------|--------|
| `info`, or a header search | under 1 second | 280 MB |
| `validate` | 2.5 minutes | 280 MB |
| Export every game | 3 minutes | 280 MB |
| Append 10,000 games | 1.5 seconds | 580 MB |
| Import all of it as one 3.5 GB PGN file | 4.5 minutes | 340 MB |

Import stores each game as it reads it, so it holds only the game it is reading, apart from the database's index and names, from a PGN file or from stdin. [docs/BENCHMARK_RESULTS_2026-11-17.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK_RESULTS_2026-11-17.md) has the measurements.
