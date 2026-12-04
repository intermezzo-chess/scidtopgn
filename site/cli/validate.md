---
title: "Validate a database"
description: "Read every stored game, deleted ones too, report each one that can't be read and what makes SCID refuse the database, and exit with a status that says which."
permalink: cli/validate/index.html
eleventyNavigation:
    key: "Validate a database"
    parent: "CLI"
    order: 5
---
```text
scidtopgn validate [OPTIONS] DATABASE
```

```bash
scidtopgn validate /path/to/database
```

```text
Warning: player names "Carlsen, Magnus" and "Carlsen, Henrik" are out of order, so SCID can't open the database
Warning: SCID game 2: Damaged game data at byte 85: invalid move byte 0xc2 (e2f3 is illegal) in rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
Warning: SCID game 4: White player ID 9 has no name, so SCID can't open the database
Warning: SCID game 5 (deleted): Game data at byte 710, 166 bytes long, is past the end of the game file
5 games checked, 3 damaged, 1 name problem
```

`validate` reads every stored game, including the logically deleted games that export skips, and reports each one it can't read as a warning, with its number counting from 1 and what is wrong. It also reports what makes SCID vs. PC 4.26 refuse the database or a game, though scidtopgn reads it:

| Problem | SCID | Counts as |
|---------|------|-----------|
| Two neighbouring names of a kind that start with the same byte are out of order, or are the same name, which they are for SCID if they differ only after a NUL byte | Refuses to open the database | A name problem |
| A game's player, event, site, or round ID that no name has | Refuses to open the database | A damaged game |
| A game's record crosses a block of 131,072 bytes in the game file | Reports the game as corrupt | A damaged game |
| A name starts with a lower byte than the name stored before it | Opens the database, but can fail to find names in it | A warning only |

Names are compared as SCID compares them, as their bytes in the file: by first byte, then by bytes as signed numbers, on every platform. So a name stored once as Latin-1 and once as UTF-8 isn't stored twice. [Front coding and name ordering](/format/sn4/front-coding/#order) describes the order. A game with several problems has each reported, and counts once.

`validate` doesn't stop at the first damaged game, as export does, and it doesn't change the database. Export and merge read these games as before. A final line gives the number of games checked, the number damaged, and the number of name problems.

## Arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `database` | - | Yes | - | Path to SCID database (without file extension) |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even the report. Only the exit status shows the result |
| `--log` | - | No | - | Also append the report to this file. See [Log file](/cli/reporting/#log-file) |

## Output and exit status

The report is written to stderr and, with `--log`, to the log, so `--quiet` hides it. `validate` writes nothing to stdout. Its exit status is:

| Status | Meaning |
|--------|---------|
| 0 | Every game was read, none is damaged, and there are no name problems. Warnings, such as of names that aren't UTF-8, are allowed |
| 1 | Every game was read, and at least one is damaged or there is a name problem |
| 2 | The check couldn't finish, for example because the database couldn't be opened or the log couldn't be written |

## Examples

These use copies of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). `five` has no problems. Cutting its game file short damages the last two games:

```console
$ scidtopgn validate five
5 games checked, 0 damaged, 0 name problems
$ cp five.si4 broken.si4; cp five.sn4 broken.sn4; cp five.sg4 broken.sg4
$ truncate -s 600 broken.sg4
$ scidtopgn validate broken; echo "exit status $?"
Warning: SCID game 4: Game data at byte 516, 194 bytes long, is past the end of the game file
Warning: SCID game 5: Game data at byte 710, 166 bytes long, is past the end of the game file
5 games checked, 2 damaged, 0 name problems
exit status 1
$ scidtopgn validate missing; echo "exit status $?"
Error: Failed to open database 'missing'

Caused by:
    0: SCID index file (.si4)
    1: No such file or directory (os error 2)
exit status 2
```

Export stops at the first damaged game:

```console
$ scidtopgn broken -o broken.pgn; echo "exit status $?"
Error: SCID game 4

Caused by:
    Game data at byte 516, 194 bytes long, is past the end of the game file
exit status 1
```

## Limits

`validate` doesn't check that the index agrees with the game, for example on its result or ECO code, or the names' frequencies, and it doesn't repair anything. Writing the database, as append does, puts its names in order.

So a database that `validate` passes can still have an index entry that disagrees with its game, which SCID's searches would use. [Format limits and validation rules](/format/limits/) lists what the format requires, and the library's [`Database::game_problems`](/api/scidtopgn/struct.Database.html#method.game_problems) and [`Database::name_order_problems`](/api/scidtopgn/struct.Database.html#method.name_order_problems) give the same checks to a program.
