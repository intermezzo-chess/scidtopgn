---
title: "Logging, warnings, and exit statuses"
description: "Where scidtopgn writes results and messages, how --verbose, --quiet, and --log combine, the log's format, and what each exit status means."
permalink: cli/reporting/index.html
eleventyNavigation:
    key: "Logging, warnings, and exit statuses"
    parent: "CLI"
    order: 7
---
Each command writes its results to stdout and its messages to stderr:

- **Results** are the PGN export writes without `-o`, the `--count` line, and `info`'s output. They go to stdout, whatever the options, and aren't logged.
- **Messages** are errors, warnings, and, with `--verbose`, progress and a summary. Some commands also print a short summary or note without `--verbose`, such as merge's last line or import's "Appending to existing database". They go to stderr, unless `--quiet` is given, and to the log, if `--log` is given. `validate`'s report is messages.
- **Mistakes in the arguments**, such as an unknown option or an option before a subcommand, are reported by the argument parser before the command runs. They always go to stderr, even with `--quiet`, aren't logged, and exit with status 2.

| Option | Commands | Effect |
|--------|----------|--------|
| `--verbose`, `-v` | export, import, merge | Adds progress and a summary to the messages |
| `--quiet`, `-q` | all | Writes no messages to stderr |
| `--log PATH` | all | Also appends the messages to a file |

`--verbose` chooses the messages, and `--quiet` and `--log` choose where they go. `--quiet` and `--verbose` together need `--log`.

## Quiet mode

With `--quiet`, a command writes nothing to stderr: no warnings, progress, or error messages. Only the exit status shows whether it failed. Its results are still written, such as PGN, the `--count` line, and `info`'s output. `validate` writes its report to stderr, so `--quiet` hides it. Mistakes in the arguments themselves, such as an unknown option, are still reported.

## Log file

With `--log <path>`, a command also writes its messages to a file, so a run keeps a record even when the terminal shows nothing:

```bash
scidtopgn import games.pgn -o mydb --quiet --log import.log
```

The log gets the messages stderr gets without `--quiet`: warnings and errors, and with `--verbose` progress and a summary too. `--verbose` chooses the messages, and `--quiet` and `--log` choose where they go. `--quiet` and `--verbose` together need `--log`, which then gets the progress while the terminal stays silent.

The file is created if missing, and each run appends to it. A run starts with a line giving the version and the arguments, so runs in one log can be told apart. Each message is one line starting with its level, without a timestamp:

```text
info: Running scidtopgn 0.1.0: import games.pgn -o mydb --quiet --log import.log
warning: PGN game 1, line 5: "O-O" castles without the castling right
warning: skipping PGN game 2, starting at line 7: Invalid move "Ke3" at line 10: illegal san
```

The log is opened before any other file. If it can't be opened, or it is a file the command reads or writes, such as the `-o` output or the database, even through a link or a name in another case, the command fails without touching anything else. `-` isn't accepted as a log. Mistakes in the arguments themselves aren't logged, and results, such as PGN written to stdout, the `--count` line, and `info`'s output, aren't either.

The exit status is the same with and without `--log`, unless writing the log fails part way. Then the command reports it on stderr, unless `--quiet`, and finishes, but exits with status 1, because the log is missing messages. After an import, that status doesn't mean the games weren't imported: running the import again would append them a second time.

### Example

This copy of a [test fixture](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data) imports a file with one bad game. The terminal shows nothing, and the log has the warning:

```console
$ printf '[Event "A"]\n\n1. e4 e5 *\n\n[Event "B"]\n\n1. e4 Ke7 *\n' > two.pgn
$ scidtopgn import two.pgn -o mydb --quiet --log import.log; echo "exit status $?"
exit status 0
$ grep -c '^warning: skipping PGN game 2' import.log
1
$ scidtopgn info mydb --log mydb.si4; echo "exit status $?"
Error: The log 'mydb.si4' is the same file as 'mydb.si4', which the command reads or writes
exit status 1
```

## Exit statuses

| Status | Meaning |
|--------|---------|
| 0 | The command succeeded. For import, games skipped with the default `--on-error skip` don't change it |
| 1 | The command failed, or writing the log failed part way. For `validate`, at least one game is damaged or there is a name problem |
| 2 | The arguments are wrong, and nothing was run. For `validate`, also that the check couldn't finish, for example because the database couldn't be opened or the log couldn't be written |

A failed import or merge doesn't leave a partial database: the database it writes reads as it was, or isn't created. A failed export to a file leaves the games written before the failure in the file. A status of 1 from a failed log, though, comes after the command finished: [Log file](#log-file) explains why the games of an import are then already stored.

Without a database or a subcommand, as in `scidtopgn` alone, the command prints an error and exits with status 1.
