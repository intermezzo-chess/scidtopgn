![scidtopgn](https://raw.githubusercontent.com/intermezzo-chess/scidtopgn/main/assets/scidtopgn.png)

A Rust library and CLI for converting between SCID vs. PC 4 databases (.si4/.sn4/.sg4) and PGN. Fast, accurate, and functional on Windows, Mac, and Linux.

scidtopgn reads the databases SCID vs. PC writes, and writes or appends games so that SCID vs. PC still reads the database. It isn't a replacement for the SCID application. [docs/COMPATIBILITY.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/COMPATIBILITY.md) says what it is compatible with, what it keeps when it changes a database, and where it deliberately differs from SCID.

![animation showing scidtopgn in the terminal](https://raw.githubusercontent.com/intermezzo-chess/scidtopgn/main/assets/scidtopgn.gif)

## Install

Download an archive for your platform from [GitHub Releases](https://github.com/intermezzo-chess/scidtopgn/releases). Each release lists SHA-256 checksums in `SHA256SUMS`.

Or install from [crates.io](https://crates.io/crates/scidtopgn-cli) with Rust 1.97 or later:

```bash
cargo install scidtopgn-cli --locked
```

`--locked` uses the dependency versions the release was tested with. Without it, Cargo may pick newer dependencies that need a newer Rust.

## Quick start (CLI)

```bash
# dump a SCID database to PGN
scidtopgn /path/to/database

# save it to a file
scidtopgn /path/to/database -o output.pgn

# go the other direction — PGN into a fresh SCID database
scidtopgn import games.pgn -o mydb
```

> [!NOTE]
> Specify database paths *without* extensions — use `mydb`, not `mydb.si4`.
>
> With a subcommand, put options after it: `scidtopgn export mydb --games 1-5`, not `scidtopgn --games 1-5 export mydb`. Options before a subcommand are rejected, and the error shows the corrected command when it can.

## CLI usage

### Export (SCID → PGN)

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

#### Export arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `database` | - | Yes | - | Path to SCID database (without file extension) |
| `--output` | `-o` | No | stdout | Output file path |
| `--count` | - | No | - | Print the number of stored games, including logically deleted games, and exit. With [search options](#search-games-by-their-header), the number of games that match |
| `--games` | - | No | all | Export only these games, such as `10-20` or `1-5,8`. With search options, a game must also match them. Can't be combined with `--count` |
| `--overwrite` | - | No | - | Overwrite the output file if it already exists |
| `--verbose` | `-v` | No | - | Show progress and a summary. See [Progress](#progress) |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings and errors to this file, and with `--verbose` progress and a summary. See [Log file](#log-file) |

#### Search games by their header

The search options export only the games that match every option given, as SCID vs. PC's header search (`sc_search header`) selects them. They read only the index and name files, not the games. Combined with `--games`, a game must match both. Logically deleted games are still skipped, but `--count` counts them, as SCID does, unless `--flag deleted=no` is given. Like SCID, a search never matches a game longer than 999 half-moves unless `--length` allows it.

A range is `FROM..TO`, and either end can be left out, as in `2500..` or `..1999`. A single value, such as `--eco C42`, is both ends.

| Argument | Value | Description |
|----------|-------|-------------|
| `--white`, `--black`, `--event`, `--site`, `--round` | text | The name contains the text, ignoring ASCII case and every space, so `carl sen` matches `Carlsen, Magnus`. Text that ends with a space matches nothing, as in SCID. In double quotes, such as `'"Carlsen*"'`, the whole name must match the text as a pattern, with case: `*` matches any characters, `?` one character, `[a-z]` one of a set, and `\` makes the next character literal. A character is a Unicode character, as in Tcl 8.6.13, so `?` matches an emoji. SCID built with Tcl 8.5 counts each byte of an emoji as a character |
| `--date` | `FROM..TO` | Dates are `YYYY`, `YYYY.MM`, or `YYYY.MM.DD`. A shorter end date means the end of that year or month, so `2023..2023` is all of 2023. Unknown parts of a game's date come first: `2023.??.??` is before `2023.01.01` |
| `--result` | list | Results separated by commas: `1-0`, `1/2-1/2`, `0-1`, and `*` |
| `--white-elo`, `--black-elo` | `MIN..MAX` | A player's rating, up to 4000. A player without one in a game counts with their highest rating in any game of the database, deleted or not, or 0, as in SCID |
| `--elo-diff` | `MIN..MAX` | White's rating minus Black's, such as `-100..100` |
| `--eco` | `FROM..TO` | ECO codes such as `B20` or SCID's extended `B20a1`. The end includes its extensions, so `B07` means up to `B07z4`. Games with no ECO code match too, as in SCID |
| `--eco-missing` | `include`, `exclude` | Whether games with no ECO code match. Default: `include` |
| `--length` | `MIN..MAX` | Half-moves in the main line. SCID stores at most 1,023, and a longer game's count modulo 1,024. Default: `0..999` |
| `--to-move` | `white`, `black` | The side to move at the end of the game, from whether the number of half-moves is even or odd, as SCID decides it. A game from a position with Black to move counts the other way round |
| `--ignore-colors` | - | A game also matches with White and Black swapped: their names, ratings, and wins, the side to move, and the sign of the rating difference |
| `--flag` | `FLAG=yes`, `FLAG=no` | A game has the flag, or doesn't. Can be given once per flag. Flags: `non-standard-start`, `promotions`, `underpromotions`, `comments`, `variations`, `annotations`, `deleted`, `white-opening`, `black-opening`, `middlegame`, `endgame`, `novelty`, `pawn-structure`, `tactics`, `kingside`, `queenside`, `brilliancy`, `blunder`, `user`, and `custom1` to `custom6`. Promotions count only in the main line |

```bash
scidtopgn mydb --white '"Carlsen, M*"' --result 1-0 --ignore-colors  # Carlsen's wins
scidtopgn mydb --date 2020.. --white-elo 2700.. --black-elo 2700..   # top games since 2020
scidtopgn mydb --eco C42 --eco-missing exclude --flag comments=yes   # annotated Petroffs
scidtopgn mydb --flag deleted=yes --count                            # how many games are deleted
```

Databases written by scidtopgn 0.1.0 store a length of 0, and no promotion, comment, variation, or annotation flags, for each game it added, so those options treat such games as empty until they are written again.

### Import (PGN → SCID)

```bash
scidtopgn import games.pgn -o mydb               # create or append
scidtopgn import games.pgn -o mydb --overwrite    # start fresh
scidtopgn import - -o mydb                        # read from stdin
scidtopgn import games.pgn -o mydb --on-error=abort  # strict mode
```

By default, import appends to an existing database. Games that can't be read or stored, such as one whose record is longer than 131,071 bytes, get skipped with a warning unless you pass `--on-error=abort`. Then import stops at the first such game, and the database is left as it was, or isn't created. If the PGN file or stdin can't be read part way, import stops the same way, whichever `--on-error` you pass. A [name-frequency overflow](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/COMPATIBILITY.md#name-frequencies-and-the-storage-limit) also stops import under either policy and discards the whole batch, including earlier accepted games.

Appending writes the name and index files in a temporary directory beside the database, and replaces the originals only once both are complete. If that fails, for example because the disk is full, the two files are as they were and the database reads the same games as before. Running the import again doesn't duplicate any game. The new games' records may stay at the end of the game file as unused bytes, which SCID's Compact games command removes.

This has some limits:

- The new files need disk space alongside the old ones, and the database's directory must be writable, even if its files are.
- A read-only or symbolically linked `.si4` or `.sn4` file makes the import fail when it writes the database, because replacing the file would ignore its protection or leave the file it links to out of date.
- Replacing the files breaks hard links to them. The new files keep the old files' permissions, but not their owner, access control lists, or extended attributes.
- A killed process can leave a directory named `.scidtopgn-compact-*` beside the database. If it holds no `old.*` files, it can be removed. If it does, which takes a kill during the few renames that swap the files in, or a failed rename that can't be undone, they are the original files, and a database file can be missing. Move them back over the database's files to open the database as it was.
- This doesn't protect against a power loss, or other programs writing to the database at the same time.

Import reads the same PGN notation as SCID, such as `0-0`, `ed` for `exd5`, `e2-e4`, or `N` for a novelty. Problems that don't stop a game from being imported, such as castling after the king has moved and returned, are printed as warnings. [docs/COMPATIBILITY.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/COMPATIBILITY.md#pgn-import-compared-with-scid) lists each notation and where `scidtopgn` differs from SCID.

#### Import arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `pgn_file` | - | Yes | - | PGN file to import (use `-` for stdin) |
| `--output` | `-o` | Yes | - | Output database path (without file extension) |
| `--overwrite` | - | No | - | Overwrite existing database instead of appending. The new files keep the old files' permissions, so a read-only file is replaced by a read-only one. Also removes its SCID tree cache (`.stc`), which would be out of date |
| `--on-error` | - | No | `skip` | Error handling strategy: `skip` or `abort` |
| `--verbose` | `-v` | No | - | Show progress and a summary. See [Progress](#progress) |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors or skipped games. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings and errors to this file, and with `--verbose` progress and a summary. See [Log file](#log-file) |

With `--quiet` and the default `--on-error skip`, import doesn't report the games it skips for recoverable errors, and it still exits with status 0 if it otherwise succeeds. Fatal errors, including name-frequency overflow, still exit with status 1. Add `--log` to keep a record of them, or use `--on-error abort` to make a bad game an error.

### Database info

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

### Validate a database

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

Names are compared as SCID compares them, as their bytes in the file: by first byte, then by bytes as signed numbers, on every platform. So a name stored once as Latin-1 and once as UTF-8 isn't stored twice. [docs/SN4_FORMAT.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SN4_FORMAT.md#order) describes the order. A game with several problems has each reported, and counts once.

`validate` doesn't stop at the first damaged game, as export does, and it doesn't change the database. Export and merge read these games as before. A final line gives the number of games checked, the number damaged, and the number of name problems.

The report is written to stderr and, with `--log`, to the log, so `--quiet` hides it. `validate` writes nothing to stdout. Its exit status is:

| Status | Meaning |
|--------|---------|
| 0 | Every game was read, none is damaged, and there are no name problems. Warnings, such as of names that aren't UTF-8, are allowed |
| 1 | Every game was read, and at least one is damaged or there is a name problem |
| 2 | The check couldn't finish, for example because the database couldn't be opened or the log couldn't be written |

`validate` doesn't check that the index agrees with the game, for example on its result or ECO code, or the names' frequencies, and it doesn't repair anything. Writing the database, as append does, puts its names in order.

### Merge databases

```bash
scidtopgn merge db1 db2 db3 -o merged               # create merged
scidtopgn merge db1 db2 -o merged --overwrite       # replace merged
```

`merge` copies every game of the source databases into a new database, in the order the sources are given and each source's games in order, as SCID's `scmerge` does. It copies each game as stored, without converting it to PGN and back, so the merged games are the same as the sources' games, and logically deleted games are copied and stay deleted. Only the names are rewritten: the new database holds each name its games use, stored as UTF-8, with frequencies that count its games. Like `scmerge`, it gives the new database no description and no custom flag names.

The sources aren't changed, and can be read-only. If the output database exists, `merge` refuses unless you pass `--overwrite`, and an output database that is also a source is always an error. The new database is written beside the output path and moved into place only once it is complete, so if a source can't be opened or read, or the games don't fit in one SCID database, `merge` leaves no database behind and an existing one unchanged. Replacing a database also removes its SCID tree cache (`.stc`), which would be out of date. The new files keep the permissions of the files they replace, so a read-only file is replaced by a read-only one.

#### Merge arguments

| Argument | Short | Required | Default | Description |
|----------|-------|----------|---------|-------------|
| `databases` | - | Yes | - | One or more source database paths (without file extension) |
| `--output` | `-o` | Yes | - | Output database path (without file extension) |
| `--overwrite` | - | No | - | Replace the output database if it exists |
| `--verbose` | `-v` | No | - | Show progress for each source. See [Progress](#progress) |
| `--quiet` | `-q` | No | - | Write nothing to stderr, not even errors or the summary. Can be combined with `--verbose` only together with `--log` |
| `--log` | - | No | - | Also append warnings, errors, and the summary to this file, and with `--verbose` progress. See [Log file](#log-file) |

### Names that aren't UTF-8

The C++ reference converter stores the player, event, site, and round names of a Latin-1 or Windows-1252 PGN file as they are, and other programs may too, so a name file can hold names that aren't valid UTF-8. Export, append, `info`, `validate`, and `merge` read the bytes of such a name that aren't valid UTF-8 as Windows-1252, as import reads PGN, and print a warning for each name, such as `read player name "Müller, Hans" that isn't UTF-8 as Windows-1252`.

**Appending to such a database rewrites its names as UTF-8**, as scidtopgn stores the names of PGN it imports. If a name was stored both ways, for example `Müller, Hans` once as Latin-1 and once as UTF-8, the two become one name, and the names get new IDs, because SCID can't open a name file that holds the same name twice. Every game keeps its names. Export, `info`, and `validate` don't change the database, and `merge` doesn't change its sources.

### Progress

With `--verbose`, export, import, and merge update a single progress line when stderr is an interactive terminal. The display shows the percentage and number of games processed. Import percentages measure bytes read, and reach 100% only after parsing finishes; when importing from stdin, only the game count is shown. Warnings and errors appear above the display and remain visible when it clears.

When stderr is redirected or the terminal does not support the display, progress stays line-based: each 10% of the games for export and merge, each 10% of the file for import, or once a second for stdin. `--log` always keeps these line-based messages, without terminal control sequences. `--quiet` suppresses the display as well as other stderr messages.

### Quiet mode

With `--quiet`, a command writes nothing to stderr: no warnings, progress, or error messages. Only the exit status shows whether it failed. Its results are still written, such as PGN, the `--count` line, and `info`'s output. `validate` writes its report to stderr, so `--quiet` hides it. Mistakes in the arguments themselves, such as an unknown option, are still reported.

### Log file

With `--log <path>`, a command also writes its messages to a file, so a run keeps a record even when the terminal shows nothing:

```bash
scidtopgn import games.pgn -o mydb --quiet --log import.log
```

The log gets warnings and errors, and with `--verbose` line-based progress and a summary too. `--verbose` chooses the messages, and `--quiet` and `--log` choose where they go. `--quiet` and `--verbose` together need `--log`, which then gets the progress while the terminal stays silent.

The file is created if missing, and each run appends to it. A run starts with a line giving the version and the arguments, so runs in one log can be told apart. Each message is one line starting with its level, without a timestamp:

```text
info: Running scidtopgn 0.1.0: import games.pgn -o mydb --quiet --log import.log
warning: PGN game 1, line 5: "O-O" castles without the castling right
warning: skipping PGN game 2, starting at line 7: Invalid move "Ke3" at line 10: illegal san
```

The log is opened before any other file. If it can't be opened, or it is a file the command reads or writes, such as the `-o` output or the database, even through a link or a name in another case, the command fails without touching anything else. `-` isn't accepted as a log. Mistakes in the arguments themselves aren't logged, and results, such as PGN written to stdout, the `--count` line, and `info`'s output, aren't either.

The exit status is the same with and without `--log`, unless writing the log fails part way. Then the command reports it on stderr, unless `--quiet`, and finishes, but exits with status 1, because the log is missing messages. After an import, that status doesn't mean the games weren't imported: running the import again would append them a second time.

### Large databases

Each command holds the database's index and names in memory, about 60 bytes for each game: about 275 MB for the 4.9 million games of Caissabase. Its time grows with the number of games. On an Apple M1 Max, for Caissabase:

| Command | Time | Memory |
|---------|------|--------|
| `info`, or a header search | under 1 second | 280 MB |
| `validate` | 2.5 minutes | 280 MB |
| Export every game | 3 minutes | 280 MB |
| Append 10,000 games | 1.5 seconds | 580 MB |
| Import all of it as one 3.5 GB PGN file | 4.5 minutes | 340 MB |

Import stores each game as it reads it, so it holds only the game it is reading, apart from the database's index and names, from a PGN file or from stdin. [docs/BENCHMARK_RESULTS_2026-11-17.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK_RESULTS_2026-11-17.md) has the measurements.

## Use it as a library

```rust
use scidtopgn::Database;

let mut db = Database::open("path/to/database")?;

for game in db.games() {
    let game = game?;
    println!("{}", game.to_pgn());
}

// or grab a specific game
let game = db.get_game(0)?;
println!("{} vs {}", game.white, game.black);
```

`update_game()` replaces a game and keeps its number; writing the change deletes SCID's tree cache (`.stc`), which would be out of date. `delete_game()` marks a game as logically deleted, as SCID does, and `undelete_game()` reverses it; the game's record and number stay until the database is compacted. `compact_games()` removes deleted games and replaced records and renumbers the games that are left, and `compact_names()` removes names that no game uses, as SCID's Compact commands do. `copy_game()` copies a game from another database as stored, without decoding it, as `merge` does. `delete_twins()` finds twin games, such as copies imported twice, and marks the copies SCID vs. PC's Delete Twin Games command would delete as logically deleted. `TwinOptions` selects what twins have in common and which twin to delete; its defaults are those of SCID's Delete Twin Games window. `search_header()` returns the games that match a `HeaderSearch`, as SCID vs. PC's header search selects them, reading only the index and names; its defaults are those of SCID's search window. Writing a database stores its names as UTF-8 and merges names that read the same, as described in [Names that aren't UTF-8](#names-that-arent-utf-8); `converted_names()` lists the names that weren't UTF-8 when read. `games()` and `get_game()` include games that SCID has logically deleted, unlike the CLI's export. The [API documentation](https://docs.rs/scidtopgn) shows how to skip them and covers the rest of the library. To build it locally, run `cargo doc -p scidtopgn --open`. From 1.0.0 on, the library follows semantic versioning; [Compatibility from 1.0](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/RELEASING.md#compatibility-from-10) says what counts as a breaking change, including for the minimum supported Rust version.

## Building & testing

```bash
cargo build              # debug
cargo build --release    # optimized
cargo test --workspace   # run the full suite
cargo run -p scidtopgn-cli -- /path/to/database  # run without installing
```

## SCID format docs

If you're the kind of person who wants to understand the binary format, see [docs/SCID_FORMAT.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_FORMAT.md).

## License

Licensed under the [GNU General Public License, version 3 or later](https://github.com/intermezzo-chess/scidtopgn/blob/main/LICENSE) (GPL-3.0-or-later). Parts of the library are derived from [Scid](https://scid.sourceforge.net/) and [Scid vs. PC](https://scidvspc.sourceforge.net/) by Shane Hudson and others.
