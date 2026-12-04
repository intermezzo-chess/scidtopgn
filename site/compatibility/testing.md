---
title: "How compatibility is tested"
description: "The tests, the SCID vs. PC compatibility check, and how SCID's PGN import behavior was checked."
permalink: compatibility/testing/index.html
eleventyNavigation:
    key: "How compatibility is tested"
    parent: "Compatibility"
    order: 6
---
- **Tests.** The tests named above run on every pull request, on Linux, macOS, and Windows, apart from those of symbolic links, such as `test_flush_refuses_a_linked_name_or_index_file`, which run on Linux and macOS. Most compare scidtopgn with fixtures that SCID vs. PC 4.26 or the C++ reference converter wrote, described in [CONTRIBUTING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md#test-data).
- **The compatibility check** ([#105](https://github.com/intermezzo-chess/scidtopgn/issues/105)). `compat/run` builds SCID vs. PC 4.26 from source and checks that it reads the databases scidtopgn writes in each scenario, including SCID-written databases scidtopgn changes. It runs on every pull request and on each release candidate. [The compatibility check](#the-compatibility-check), below, describes its scenarios and how to run it.

Neither tests SCID vs. PC's GUI, or any other version of SCID.

## The compatibility check

`compat/run` checks that SCID vs. PC 4.26 reads the databases scidtopgn writes, and the SCID-written databases it changes. It compares scidtopgn's files with those SCID vs. PC writes from the same PGN, checks every database it produces with SCID's own code, and runs SCID vs. PC's board and tree searches on them. CI runs it on every pull request, and it is run on each release candidate (see [RELEASING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/RELEASING.md#prepare-a-release)).

It doesn't test SCID vs. PC's GUI, or any other version of SCID.

This section describes the check itself. [Compatibility](/compatibility/) says what scidtopgn is compatible with, and where it differs from SCID.

### Running it

From the repository root:

```sh
compat/run
```

It builds what it needs, runs every scenario, and prints one line per scenario and input, `PASS` or `FAIL` with the reason and the scenario's log. It ends with the number that passed and failed, and exits with 1 if any failed, or if a tool doesn't build. A full run takes under a minute once the tools are built.

- **More inputs.** `compat/run <pgn-file>...` also runs every scenario on each UTF-8 PGN file given, such as a Caissabase extract kept outside the repository. Each file needs a different name.
- **Work directory.** Everything is written under `target/compat`, or `$COMPAT_WORK` if set. Each run replaces `run/` there. The SCID vs. PC download and the built tools are kept for the next run.
- **Toolchain.** The workspace's `rust-version` applies. Set `CARGO` to choose a toolchain, such as `CARGO="cargo +1.99.1" compat/run`.

Inspect a failure in the scenario's directory, `target/compat/run/<input>/`. Each database there has its three files and, once checked, `<db>.pgn` (the reference converter's export), `<db>.dump` (scid-dump's output), `<db>.validate` (`scidtopgn validate`'s report), and the `.diff` of the comparison that failed.

#### Prerequisites

macOS, on Apple silicon or Intel:

- Xcode Command Line Tools, for the C++ compiler, zlib, and Tcl 8.5
- CMake 3.15 or later, such as `brew install cmake`
- Rust, as in [CONTRIBUTING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md#setup)

Linux on x86_64, as on Debian or Ubuntu:

```sh
sudo apt-get install build-essential cmake zlib1g-dev tcl-dev pkg-config curl
```

Plus Rust. Set `TCL_CFLAGS` and `TCL_LIBS` to use a Tcl that `pkg-config` doesn't find.

### The tools

| Tool | Source | What it does |
| --- | --- | --- |
| `scidtopgn` | `crates/scidtopgn-cli` | Imports, appends, and merges |
| `compat_driver` | `crates/scidtopgn/examples/compat_driver.rs` | Deletes, undeletes, and updates games with the library, which the CLI doesn't offer |
| Reference converter | `scid-cpp/src/main.cpp` | Reads every game of a database back to PGN with SCID's decoder |
| `scid-dump` | `scid-cpp/tools/scid_dump.cpp` | Prints every index entry and name, and checks them with SCID's code (below) |
| `pgnscid` | SCID vs. PC 4.26 | Writes the SCID databases scidtopgn's are compared with |
| `tcscid` | SCID vs. PC 4.26 | SCID vs. PC without its GUI. Runs the Tcl scripts in `compat/tcl` |

`compat/run` builds them all. To build them on their own:

- `cargo build --release --locked -p scidtopgn-cli -p scidtopgn --bin scidtopgn --example compat_driver`
- The reference converter and `scid-dump`: as in [CONTRIBUTING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md#the-c-reference-converter-scid-cpp). Both are written to `scid-cpp/build/`.
- `compat/build-scidvspc [<work>]` downloads [`scid_vs_pc-4.26.tgz`](https://sourceforge.net/projects/scidvspc/files/source/) from SourceForge, checks its SHA-256, and builds `pgnscid` and `tcscid` into `<work>/scidvspc/bin`. It compiles the objects SCID vs. PC's `Makefile.conf` lists, without its `configure`, which doesn't work on macOS. It skips the download and the build when the binaries match the tarball, the script, the compiler, and Tcl.

`scid-dump` checks that:

- each game record reads and decodes;
- SCID's `Game::Encode` of each decoded game gives the same record bytes, and the same derived index fields: half-moves, start, promotion flags, counts of variations, comments and NAGs, material signature, result, ECO code, and home-pawn data;
- each entry's name IDs are in range;
- each name's frequency equals the number of entries that use it, deleted games included;
- `FindExactName` finds each name at its own ID.

#### Signed char

SCID compares and hashes names as C `char`s, which are signed on x86 and Apple arm64, where SCID databases are written. Every SCID tool here is built with `-fsigned-char`, so the check gives the same result on hosts where `char` is unsigned, such as Linux on arm64. Without it, SCID's code would reject name files with names that aren't ASCII.

#### Tcl

`tcscid` links the system Tcl: 8.5 on macOS and 8.6 on Linux. The searches the check runs don't depend on the Tcl version.

### Inputs

The inputs are the PGN files of the fixtures in `tests/data`, `compat/data/names.pgn`, and an empty PGN made at run time. `controls.pgn` has names with control characters, as issue #142 records them: an event with a C0 control character and its clean spelling, a name that is only control characters, a tab inside a name, and a control character at the start or end of a name. `names.pgn` has names that aren't ASCII as players, events, sites, and rounds, ordered so that signed and unsigned bytes sort them differently. Its second game has a `;` comment line and a `%` escape line between its tags, and comments over several lines, with lines that start with `[`. None of these may end its tags or start a game when the check finds where games start. It is also the PGN every scenario appends, merges, and takes new games from.

Two fixtures are left out, because scidtopgn imports them differently from SCID on purpose, as [PGN compatibility](/compatibility/pgn/) describes: `notation.pgn` holds those cases, and `search.pgn` has the player `van der Wiel, John`, whose prefix SCID capitalizes.

`latin1` and `mixed`, whose names aren't UTF-8, are run from their committed databases instead of their PGN, because `pgnscid` would convert their names. The reference converter that wrote them counts no names, so each is first repaired by SCID vs. PC (`sc_base fixCorrupted`), which recounts them and keeps their bytes.

### Scenarios

`scid` below is the database `pgnscid` writes from the input, and `scid+names` the one it writes from the input followed by `names.pgn`. Every database a scenario produces must also be read by the reference converter with no warnings, pass `scid-dump`, pass `scidtopgn validate` with no warnings, and open in `tcscid`. "Same searches" means that SCID vs. PC's board search and tree search find the same number of games as in the given SCID-written database, for the position after 2, 6, and 12 half-moves of each of its games, and that at least one search finds a game.

| Scenario | What scidtopgn does | Passes when |
| --- | --- | --- |
| `reference` | Nothing | `scid` and `scid+names` pass the checks themselves |
| `import` | Imports the input into a new database | Its files are byte-identical to `scid`'s, and it has the same searches |
| `overwrite` | Imports `names.pgn`, then the input with `--overwrite` | Its files are byte-identical to `scid`'s |
| `append` | Appends `names.pgn` to a copy of `scid` on which SCID set a description, type, auto-load game, custom flag names, and flags on the first three games | The original index entries are byte-identical, SCID reads the same header fields and flags, the appended entries and the names match `scid+names`, and it has `scid+names`'s searches |
| `merge` | Merges `scid` and `names.pgn`'s SCID database | Its entries, names, and games read back match `scid+names`, and it has the same searches |
| `delete` | Deletes the first, middle, and last games of a copy of `scid` on which SCID set the header fields and flags, as for `append` | Its files are byte-identical to a copy in which SCID deleted the same games, SCID reads the same header fields and flags apart from the deleted games' delete flags, and SCID reads the rest |
| `undelete` | Deletes those games, then undeletes them | Its files are byte-identical to the copy before the delete |
| `update-same-names` | Replaces the middle game with other moves, keeping its tags, in a copy of `scid` on which SCID set the header fields and flags, as for `append` | SCID reads the same header fields and flags. Its games read back, entries, and names match `pgnscid`'s database from the PGN with that game replaced, on which SCID set the same fields and flags, apart from game-file offsets and names left unused. Every name it had before the update is still there, and it has the same searches. Before the update, SCID writes its tree cache for the old and new positions, which must not give the old results |
| `update-new-names` | The same, with `names.pgn`'s first game | As above |
| `update-long` | The same, with the 72 KB second game of `long.pgn` | As above |
| `update-twice` | Replaces the same game twice | As above, for the second game |
| `append`, `delete`, `update` on `latin1` and `mixed` | As above, on the repaired database. Before a delete or an update, SCID sets the header fields and flags | SCID reads it, every game keeps its names as [Names that aren't UTF-8](/cli/#names-that-aren-t-utf-8) describes, and the appended entries match `names.pgn`'s SCID database. A delete or an update keeps the header fields and flags, as above |
| `self-check` | Nothing | The checks fail for a database whose half-move count and home-pawn data are zeroed, as before #55 |

The empty input runs only `reference` through `merge`. An update must leave the names it no longer uses in the name file, with a frequency of 0, until the database is compacted, as SCID does (#72). For `update-twice`, that includes the names the first update added.

### CI

The **SCID compatibility** job in `ci.yml` runs `compat/run` on `ubuntu-latest`, and `ci-success` requires it. It caches the SCID vs. PC tarball, keyed on its SHA-256, and the built `pgnscid` and `tcscid`, keyed on the runner's architecture and image and on `compat/build-scidvspc`. Caches saved by runs on `main` are restored by pull requests.

`compat/build-scidvspc` downloads nothing when the tools are up to date, so SourceForge is contacted only when the tools must be built and the tarball isn't cached: when the job hasn't run for 7 days, when the tarball's hash changes, or when GitHub evicts the cache. If SourceForge is unavailable then, the job fails with `could not download`, and passes when rerun once SourceForge is back. That risk is accepted (#105).

### Changing the check

- To support a new version of SCID vs. PC, change `version`, `url`, and `sha256` in `compat/build-scidvspc`, and the key of the source cache in `ci.yml`.
- When scidtopgn imports a fixture differently from SCID on purpose, document it in [PGN compatibility](/compatibility/pgn/) and leave the fixture out of `inputs` in `compat/run`, saying why.

### History

The check repeats two manual checks made before 1.0. [SCID_COMPAT_RESULTS_2026-10-26.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_COMPAT_RESULTS_2026-10-26.md) records the first, on `main` at `73e532e`, which found #55, #75, and #76. The scripts and paths it names were never committed.

## How SCID's PGN import behavior was checked

[`scid-cpp/tools/pgn_probe.cpp`](https://github.com/intermezzo-chess/scidtopgn/blob/main/scid-cpp/tools/pgn_probe.cpp) runs SCID's PGN parser from `scid-cpp/scid`, or of SCID vs. PC 4.26, on a PGN file. For each game, it prints:

- `OK`, or `ERROR` if the parser reports an error, for which the reference converter skips the game and SCID's importers don't
- the game as the parser reads it, without tags whose value is `?`. It leaves out every line that contains ` "?"]`, so where a comment holds that text, the line of output with it is left out, which can be all of the game's moves or only some of them, and it reads its input as a C string, which a NUL ends
- the messages the parser logged for the game

Build and run it from the repository root with a C++17 compiler and zlib:

```sh
c++ -std=c++17 -Wno-register -w -Iscid-cpp/scid \
    scid-cpp/tools/pgn_probe.cpp \
    scid-cpp/scid/{bytebuf,date,dstring,game,gfile,index,matsig,mfile,misc,movelist,myassert,namebase,pgnparse,position,stralloc,textbuf}.cpp \
    -lz -o pgn_probe
./pgn_probe tests/data/notation.pgn
```

To build it with the unmodified sources of 4.26 instead, on macOS, after `compat/build-scidvspc`, in `bash` or `sh`, as `zsh` doesn't split `$objs` into words:

```sh
V=$PWD/target/compat/scidvspc
objs=$(ls $V/obj/*.o | grep -v -E '/(cql_.*|tcscid|pgnscid|tree|filter|pbook|crosstab|spellchk|probe|optable|engine|recog)\.o')
c++ -std=c++11 -O1 -w -fsigned-char -DTCL_ONLY -DPROBE_TCL -I$V/scid_vs_pc-4.26/src -I$V/scid_vs_pc-4.26/src/cql \
    -I$(xcrun --show-sdk-path)/System/Library/Frameworks/Tcl.framework/Headers \
    scid-cpp/tools/pgn_probe.cpp $objs -framework Tcl -lz -o pgn_probe_426
```

Both print the same for `tests/data/notation.pgn`, and the examples of the [PGN compatibility](/compatibility/pgn/) pages were run with the second.

`scid-cpp/CMakeLists.txt` doesn't build `pgn_probe`, so these commands call the compiler directly. To build the reference converter itself, for example to write a test database such as `tests/data/castling`, follow [The C++ reference converter](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md#the-c-reference-converter-scid-cpp) in `CONTRIBUTING.md`. Then run it from the repository root as `scid-cpp/build/scidtopgn <database> <pgn-file>`.

To compare with `scidtopgn`, run `cargo test -p scidtopgn --test test_pgn test_notation_fixture`, which checks every game in `tests/data/notation.pgn`. To check another file, run `scidtopgn import <file> -o <database>`, which prints each warning and skipped game. The cases in [Known differences outside these cases](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases) were checked the same way, with the example inputs shown. So were the cases in [Text before and between games](/compatibility/pgn/tags-and-text/#text-before-and-between-games), in [Player names and ratings](/compatibility/pgn/tags-and-text/#player-names-and-ratings), and in [Comments, tag values, results in variations, and stray brackets](/compatibility/pgn/tags-and-text/#comments-tag-values-results-in-variations-and-stray-brackets), where `pgn_probe` was also run on `scidtopgn`'s export of games with escaped tag values. `pgn_probe` joins the lines of its output with spaces, so where the text's line breaks and spaces matter, SCID's stored comment was printed with `Game::GetMoveComment` instead.

<details>
<summary>SCID's output for <code>tests/data/notation.pgn</code></summary>

```text
game 1: OK | [Event "A1 castling with zeros or lowercase"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.O-O O-O *
game 2: OK | [Event "A2 pawn prefix"] [Result "*"] 1.e4 e5 *
game 3: OK | [Event "A3 missing or extra capture sign"] [Result "*"] 1.e4 d5 2.exd5 Qxd5 3.Nc3 *
game 4: OK | [Event "A4 pawn coordinates"] [Result "*"] 1.e4 e5 *
game 5: OK | [Event "A5 null moves"] [Result "*"] 1.e4 -- 2.-- -- 3.d4 *
game 6: OK | [Event "A5b null move in check"] [Result "*"] [FEN "k7/8/8/8/8/8/4r3/4K3 w - - 0 1"] 1.-- *
game 7: OK | [Event "A6 check and mate signs"] [Result "*"] 1.e4 e5 2.Bc4 Nc6 3.Qh5 Nf6 4.Qxf7# *
game 8: OK | [Event "A7 move numbers without dots"] [Result "*"] 1.e4 e5 2.Nf3 *
game 9: OK | [Event "A8 double check sign"] [Result "*"] 1.e4 f6 2.d4 g5 3.Qh5# *
game 10: OK | [Event "1a pawn capture without a rank"] [Result "*"] 1.e4 d5 2.exd5 *
game 11: OK | [Event "1b pawn capture without a rank, with x"] [Result "*"] 1.e4 d5 2.exd5 *
game 12: OK | [Event "1c pawn capture without a rank, en passant"] [Result "*"] [FEN "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2"] 2.exd6 *
game 13: OK | [Event "2 ambiguous pawn capture without a rank"] [Result "*"] [FEN "4k3/8/3n4/4P3/3n4/4P3/8/4K3 w - - 0 1"] 1.exd4 *
game 14: OK | [Event "3 colon for a capture"] [Result "*"] 1.e4 d5 2.exd5 Qxd5 *
game 15: OK | [Event "4 hyphen between squares"] [Result "*"] 1.e4 e5 2.Nf3 Nc6 *
game 16: OK | [Event "5 coordinate piece moves"] [Result "*"] 1.Nf3 Nf6 *
game 17: OK | [Event "6a king moves two squares"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.O-O O-O *
game 18: OK | [Event "6b king coordinate castling"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.O-O O-O *
game 19: OK | [Event "6c king moves two squares without the castling right"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.Ke2 Ke7 5.Ke1 Ke8 {Error reading move: Kg1} *
    logged: (game 19, line 77) Error reading move in game ? - ?, 0: Kg1
game 20: OK | [Event "7a promotion with no piece"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.a8=Q+ *
game 21: OK | [Event "7b capture promotion with no piece"] [Result "*"] [FEN "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.axb8=Q+ *
game 22: OK | [Event "7c coordinate promotion with no piece"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] {Error reading move: a7a8}  *
    logged: (game 22, line 92) Error reading move in game ? - ?, 0: a7a8
game 23: OK | [Event "8a lowercase promotion piece"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.a8=Q+ *
game 24: OK | [Event "8b lowercase coordinate promotion"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.a8=Q+ *
game 25: OK | [Event "8c lowercase capture promotion without a rank"] [Result "*"] [FEN "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.axb8=N *
game 26: OK | [Event "8d lowercase bishop promotion"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] {Error reading move: a8b}  *
    logged: (game 26, line 112) Error reading move in game ? - ?, 0: a8b
game 27: OK | [Event "8e lowercase coordinate bishop promotion"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.a8=B *
game 28: OK | [Event "9 lowercase piece after equals sign"] [Result "*"] [FEN "4k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.a8=Q+ *
    logged: (game 28, line 122) Warning: Invalid annotation symbol: =n
game 29: OK | [Event "10a capture promotion without a rank"] [Result "*"] [FEN "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.axb8=Q+ *
game 30: OK | [Event "10b capture promotion without a rank or equals sign"] [Result "*"] [FEN "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1"] 1.axb8=Q+ *
game 31: OK | [Event "11a en passant marker attached"] [Result "*"] [FEN "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2"] 2.exd6 *
game 32: OK | [Event "11b en passant marker after the move"] [Result "*"] [FEN "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2"] 2.exd6 *
game 33: OK | [Event "12 lowercase piece letter"] [Result "*"] 1.e4 e5 *
    logged: (game 33, line 146) Error: Unexpected symbol: nf
game 34: OK | [Event "13 lowercase b for a bishop"] [Result "*"] 1.e4 e5 {Error reading move: bc4} *
    logged: (game 34, line 150) Error reading move in game ? - ?, 0: bc4
game 35: OK | [Event "14 castling without dashes"] [Result "*"] [FEN "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"] 1.O-O-O O-O *
game 36: OK | [Event "15 castling with zeros and no dashes"] [Result "*"] [FEN "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"] *
game 37: OK | [Event "16a castling after the king moved"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.Ke2 Ke7 5.Ke1 Ke8 6.O-O O-O *
    logged: (game 37, line 164) Warning: illegal castling (O-O) in game ? - ?, 0
    logged: (game 37, line 164) Warning: illegal castling (O-O) in game ? - ?, 0
game 38: OK | [Event "16b castling after the rook moved"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.Rg1 Rg8 5.Rh1 Rh8 6.O-O *
    logged: (game 38, line 168) Warning: illegal castling (O-O) in game ? - ?, 0
game 39: OK | [Event "16c queenside castling without the right in the FEN"] [Result "*"] [FEN "r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1"] 1.O-O-O *
    logged: (game 39, line 173) Warning: illegal castling (O-O-O) in game ? - ?, 0
game 40: OK | [Event "16d castling without the right in a variation"] [Result "*"] 1.e4 e5 2.Nf3 Nf6 3.Bc4 Bc5 4.Ke2 Ke7 5.Ke1 Ke8 6.d3 ( 6.O-O ) 6...d6 *
    logged: (game 40, line 177) Warning: illegal castling (O-O) in game ? - ?, 0
game 41: OK | [Event "18a castling with no rook"] [Result "*"] [FEN "4k3/8/8/8/8/8/8/4K3 w - - 0 1"] 1.O-O *
    logged: (game 41, line 182) Warning: illegal castling (O-O) in game ? - ?, 0
game 42: OK | [Event "18b queenside castling with no rook"] [Result "*"] [FEN "4k3/8/8/8/8/8/8/4K3 w - - 0 1"] 1.O-O-O *
    logged: (game 42, line 187) Warning: illegal castling (O-O-O) in game ? - ?, 0
game 43: OK | [Event "19 castling through check"] [Result "*"] [FEN "4k1r1/8/8/8/8/8/8/4K2R w K - 0 1"] {Error reading move: O-O}  *
    logged: (game 43, line 192) Error reading move in game ? - ?, 0: O-O
game 44: OK | [Event "20a kingside castling when only queenside is legal"] [Result "*"] [FEN "r3k2r/8/8/8/8/8/8/R3K1NR w KQkq - 0 1"] 1.O-O-O *
game 45: OK | [Event "20b queenside castling when only kingside is legal"] [Result "*"] [FEN "r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1"] {Error reading move: O-O-O}  *
    logged: (game 45, line 202) Error reading move in game ? - ?, 0: O-O-O
game 46: OK | [Event "21a annotation symbols attached"] [Result "*"] 1.e4 $1 e5 $2 2.Nf3 $3 Nc6 $4 3.Bb5 $5 a6 $6 *
game 47: OK | [Event "21b annotation symbols after the move"] [Result "*"] 1.e4 $1 e5 $2 2.Nf3 $14 Nc6 $15 3.Bb5 $16 a6 $17 4.Ba4 $18 Nf6 $19 5.O-O $10  Be7 $13 *
game 48: OK | [Event "21c other annotation symbols"] [Result "*"] 1.e4 $14 e5 $15 2.Nf3 $20 Nc6 $21 3.Bb5 $40 a6 $41 4.Ba4 $44 Nf6 $44 *
game 49: OK | [Event "21d annotation symbols after check"] [Result "*"] 1.e4 e5 2.Bc4 Nc6 3.Qh5 Nf6 4.Qxf7# $1 *
game 50: OK | [Event "22a annotation symbols attached by equals or hyphen"] [Result "*"] 1.e4 $15 e5 2.Nf3 $10 Nc6 $19 {Error reading move: a6} *
    logged: (game 50, line 222) Error: Unexpected symbol: Bb5
    logged: (game 50, line 222) Error reading move in game ? - ?, 0: a6
    logged: (game 50, line 222) Error: Unexpected symbol: Ba4
game 51: OK | [Event "22b several annotation symbols attached"] [Result "*"] 1.e4 $3 $18 e5 *
game 52: OK | [Event "22c symbols starting with two hyphens or an arrow attached"] [Result "*"] 1.e4 $19 e5 {Error reading move: Nc6} *
    logged: (game 52, line 230) Error: Unexpected symbol: Nf3
    logged: (game 52, line 230) Error reading move in game ? - ?, 0: Nc6
game 53: OK | [Event "23 tilde attached"] [Result "*"] {Error reading move: e5}  *
    logged: (game 53, line 234) Error: Unexpected symbol: e4
    logged: (game 53, line 234) Error reading move in game ? - ?, 0: e5
game 54: OK | [Event "24 letter symbols"] [Result "*"] 1.e4 $146 e5 $201 2.Nf3 $144 Nc6 *
game 55: OK | [Event "25a unknown symbols"] [Result "*"] 1.e4 e5 2.Nf3 Nc6 *
    logged: (game 55, line 242) Error: Unexpected symbol: zz
    logged: (game 55, line 242) Error: Unexpected symbol: /\
game 56: OK | [Event "25b piece letter on its own"] [Result "*"] 1.e4 e5 *
    logged: (game 56, line 246) Warning: Invalid annotation symbol: B
game 57: OK | [Event "25c word that starts like a null move"] [Result "*"] 1.e4 e5 *
    logged: (game 57, line 250) Error: Unexpected symbol: nullify
game 58: OK | [Event "26a result 1:0"] [Result "1-0"] 1.e4 e5 1-0
game 59: OK | [Event "26b result 0:1"] [Result "0-1"] 1.e4 e5 0-1
game 60: OK | [Event "26c result 1/2"] [Result "1/2-1/2"] 1.e4 e5 1/2-1/2
game 61: OK | [Event "26d result 1/2:1/2"] [Result "1/2-1/2"] 1.e4 e5 1/2-1/2
game 62: OK | [Event "27a result differs from the tag"] [Result "0-1"] 1.e4 e5 0-1
    logged: (game 62, line 275) Result did not match the header result
game 63: OK | [Event "27b unknown result with a result tag"] [Result "*"] 1.e4 e5 *
    logged: (game 63, line 280) Result did not match the header result
game 64: OK | [Event "27c result with no result tag"] [Result "1-0"] 1.e4 e5 1-0
    logged: (game 64, line 284) Result did not match the header result
game 65: OK | [Event "27d unrecognized result tag and unknown result"] [Result "*"] 1.e4 e5 *
    logged: (game 65, line 289) Result did not match the header result
game 66: ERROR | [Event "28a no result before the next game"] [Result "1-0"] 1.e4 e5 1-0
    logged: (game 66, line 296) PGN header '[' seen inside game (result missing ?)
game 67: ERROR | [Event "28c no result and no result tag"] [Result "*"] 1.e4 e5 *
    logged: (game 67, line 300) PGN header '[' seen inside game (result missing ?)
game 68: OK | [Event "29 move that can't be read"] [Result "*"] 1.e4 e5 {Error reading move: Nf6} *
    logged: (game 68, line 302) Error reading move in game ? - ?, 0: Nf6
game 69: OK | [Event "30 SetUp without FEN"] [Result "*"] [SetUp "1"] 1.e4 *
game 70: OK | [Event "31a FEN castling rights that don't fit"] [Result "*"] [FEN "4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1"] 1.Kd1 *
game 71: OK | [Event "31b FEN en passant square that doesn't fit"] [Result "*"] [FEN "4k3/8/8/8/8/8/8/4K3 w - e3 0 1"] 1.Kd1 *
game 72: OK | [Event "31c FEN en passant square with no capture"] [Result "*"] [FEN "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1"] 1...Kd7 *
game 73: OK | [Event "32 Variant tag"] [Result "*"] [Variant "Chess960"] 1.e4 *
game 74: ERROR | [Event "28b no result at the end of the input"] [Result "0-1"] 1.e4 e5 0-1
    logged: (game 74, line 333) End of input reached in game (result missing ?)
```

</details>

## PGN import tests

- **`test_notation_fixture`** in `crates/scidtopgn/tests/test_pgn.rs` checks how `scidtopgn` reads each game in `tests/data/notation.pgn`: the moves, NAGs, result, warnings, or error.
- **`test_annotation_symbols_match_nags`** checks that each annotation symbol gives the same game as its `$n` NAG.
- **`test_player_names_are_tidied`, `test_rating_in_a_player_name`, `test_rating_tags`, `test_ratings_above_the_maximum`, `test_ratings_are_exported_with_their_kind`, `test_rating_tags_that_would_change_the_rating_are_not_exported`, `test_a_name_still_ending_in_a_rating_loses_it_on_reimport`, and `test_player_names_are_limited_to_255_bytes_after_tidying`** in `test_pgn.rs` check the cases in [Player names and ratings](/compatibility/pgn/tags-and-text/#player-names-and-ratings) and their export. `test_rating_types_are_stored_and_exported` in `test_database.rs` checks that the index keeps each rating's kind.
- **The other tests in `test_pgn.rs`** check that warnings name the game and line, and that a rejected game reports only its error.
- **Unit tests in `crates/scidtopgn/src/pgn.rs`** cover each notation, the symbol table, and how tokens are split.
- **`tests/data/castling`** was written by the reference converter from `tests/data/castling.pgn`. `crates/scidtopgn/src/tests/test_interop.rs` checks that `scidtopgn` reads it (#17) and writes the same moves for `castling.pgn`. `position.rs` and `mov.rs` test castling without the castling right on its own.
- **`tests/data/annotated`** was written by the reference converter from `tests/data/annotated.pgn`, which has NAGs and comments in the main line and in variations. `test_interop.rs` checks that `scidtopgn` reads and exports it with each annotation where SCID stores it, and writes the same moves and annotations for `annotated.pgn` (#38).
- **`crates/scidtopgn/src/tests/test_variations.rs`** checks where annotations attach in variations nested six levels deep, after PGN import and after `scidtopgn` writes them to a SCID database and reads them back, and checks both variation limits from PGN and from a SCID database. It doesn't run SCID ([issue 4](https://github.com/intermezzo-chess/scidtopgn/issues/4)).
- **`test_comment_whitespace_is_single_spaced`**, **`test_tag_value_escapes`**, **`test_tag_values_with_quotes_and_backslashes_round_trip`**, **`test_a_result_inside_a_variation_is_skipped`**, and **`test_stray_closing_brackets_give_warnings`** in `test_pgn.rs` check the cases added by #60.
- **`test_every_nag_survives_export_and_import`** in `crates/scidtopgn/src/game.rs` exports and imports each NAG from 1 to 255 (#34).
- **`test_a_move_keeps_at_most_7_nags`, `test_nags_from_symbols_and_after_variations_count_toward_the_limit`, and `test_each_move_has_its_own_nag_limit`** in `test_pgn.rs` check the NAG limit on import and its warnings. **`test_decoding_keeps_the_first_7_nags_of_a_move`** in `test_move_encoding.rs` checks it when reading a SCID record. **`test_a_move_with_more_than_7_nags_round_trips_as_scid_reads_it`** and **`test_nags_set_directly_are_stored_as_scid_holds_them`** in `test_database.rs` check what is stored, counted in the index, and exported (#57).
- **`test_cli_import_prints_warnings_and_keeps_the_game`** in `crates/scidtopgn-cli/tests/integration.rs` checks how the CLI prints warnings in both `--on-error` modes (#33).
- **The pre-game text tests in `test_pgn.rs`**, such as `test_text_before_a_game_is_its_first_comment`, check each case in [Text before and between games](/compatibility/pgn/tags-and-text/#text-before-and-between-games). **`test_cli_import_keeps_text_before_games`** in `crates/scidtopgn-cli/tests/integration.rs` checks that the CLI numbers the games correctly in both `--on-error` modes, and that the text is stored and exported as each game's first comment (#41).
- **`test_pre_game_text_with_braces_round_trips`** in `test_pgn.rs`, **`test_comments_with_braces_from_a_record_export_with_parentheses`** in `crates/scidtopgn/src/tests/test_database.rs`, and **`test_cli_export_of_a_comment_with_braces_imports_again`** in `crates/scidtopgn-cli/tests/integration.rs` check that comments with `{` and `}`, from text before a game and from a SCID record, are exported with parentheses and read back without changing the moves, NAGs, result, or the next game (#152).
- **`test_tag_values_with_control_characters_import_again`, `test_tag_names_that_would_end_early_export_with_underscores`, and `test_an_empty_tag_name_exports_as_an_underscore`** in `crates/scidtopgn/src/tests/test_database.rs`, and **`test_cli_export_of_a_name_with_a_line_feed_imports_again`** in `crates/scidtopgn-cli/tests/integration.rs` check that names, tag values, and tag names that PGN can't hold are exported so that the game reads back with all its tags, and that the stored game doesn't change (#153).
