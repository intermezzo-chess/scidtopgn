---
title: "Export games"
description: "Write a database's games as PGN, to stdout or a file: game selection, deleted games, counting, and overwriting."
permalink: cli/export/index.html
eleventyNavigation:
    key: "Export games"
    parent: "CLI"
    order: 1
---
```text
scidtopgn [OPTIONS] DATABASE
scidtopgn export [OPTIONS] DATABASE
```

```bash
scidtopgn /path/to/database              # stdout
scidtopgn /path/to/database -o out.pgn   # to file
scidtopgn /path/to/database --count      # just tell me how many games are stored
scidtopgn /path/to/database --games 10-20  # only games 10 to 20
scidtopgn /path/to/database --white carlsen --eco B20..B99  # only games that match a search
scidtopgn export /path/to/database       # explicit subcommand, same thing
```

Export skips games that SCID has logically deleted. `--count` counts every stored game, deleted or not, so it can be more than the number of games exported. `scidtopgn info` shows both numbers.

`--games` takes game numbers, counting from 1, and ranges that include both ends, separated by commas, such as `1-5,8,12-14`. The games are exported in database order, each once, and deleted games in the selection are still skipped. A number past the last stored game is an error, and no output is written.

## Export arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `database` | - | Yes | - | Path to SCID database (without file extension) |
| `--output` | `-o` | No | stdout | Output file path |
| `--count` | - | No | - | Print the number of stored games, including logically deleted games, and exit. With [search options](/cli/search/), the number of games that match |
| `--games` | - | No | all | Export only these games, such as `10-20` or `1-5,8`. With search options, a game must also match them. Can't be combined with `--count` |
| `--overwrite` | - | No | - | Overwrite the output file if it already exists |
| `--verbose` | `-v` | No | - | Show progress at each 10% of the PGN file read, or, from stdin, the number of games read once a second, and a summary |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings and errors to this file, and with `--verbose` progress and a summary. See [Log file](/cli/reporting/#log-file) |

The [search options](/cli/search/) select games by their headers.

`--overwrite` is an option of the `export` subcommand only. Without the subcommand, as in `scidtopgn mydb -o out.pgn --overwrite`, it is rejected as an unexpected argument.

## Examples

These use copies of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). `five` has five games:

```console
$ scidtopgn five -o games.pgn
$ scidtopgn five -o games.pgn; echo "exit status $?"
Error: Output file 'games.pgn' exists. Use --overwrite to replace.
exit status 1
$ scidtopgn export five -o games.pgn --overwrite
$ scidtopgn five --games 2-3 -o two.pgn
$ grep -c '^\[Event ' two.pgn
2
$ scidtopgn five --games 9; echo "exit status $?"
Error: --games: no game 9 in the database, which has 5 games
exit status 1
```

`search` has 24 games, of which 2 are logically deleted. `--count` counts them, and export skips them:

```console
$ scidtopgn search --count
24 games
$ scidtopgn search | grep -c '^\[Event '
22
```

## Output

Without `-o`, the PGN goes to stdout, so it can be piped to another program or redirected. With `-o`, it is written to the file, which `export` doesn't replace unless `--overwrite` is given. Each game is written with its tags, moves, comments, variations, and annotations; [Export behavior and round trips](/compatibility/pgn/export/) says exactly how.

If a game can't be read, export stops with an error naming the game, its number counting from 1, and what is wrong, and exits with status 1. The games before it have been written. To find every damaged game, run [`validate`](/cli/validate/).

For a large database, export's time grows with the number of games, and its memory with the size of the index and names; see [Large databases](/cli/#large-databases).
