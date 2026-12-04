![scidtopgn](https://raw.githubusercontent.com/intermezzo-chess/scidtopgn/main/assets/scidtopgn.png)

A Rust library and CLI for converting between SCID vs. PC 4 databases (.si4/.sn4/.sg4) and PGN. Fast, accurate, and functional on Windows, Mac, and Linux.

scidtopgn reads the databases SCID vs. PC writes, and writes or appends games so that SCID vs. PC still reads the database. It isn't a replacement for the SCID application. [Compatibility](https://intermezzo-chess.github.io/scidtopgn/compatibility/) says what it is compatible with, what it keeps when it changes a database, and where it deliberately differs from SCID.

![animation showing scidtopgn in the terminal](https://raw.githubusercontent.com/intermezzo-chess/scidtopgn/main/assets/scidtopgn.gif)

## Install

Download an archive for your platform from [GitHub Releases](https://github.com/intermezzo-chess/scidtopgn/releases). Each release lists SHA-256 checksums in `SHA256SUMS`.

Or install from [crates.io](https://crates.io/crates/scidtopgn-cli) with Rust 1.97 or later:

```bash
cargo install scidtopgn-cli --locked
```

`--locked` uses the dependency versions the release was tested with. Without it, Cargo may pick newer dependencies that need a newer Rust. [Installation](https://intermezzo-chess.github.io/scidtopgn/getting-started/installation/) has more.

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

The [CLI quick start](https://intermezzo-chess.github.io/scidtopgn/getting-started/cli-quick-start/) continues from here, and the [CLI](https://intermezzo-chess.github.io/scidtopgn/cli/) pages describe each command: export, header search, import, `info`, `validate`, and `merge`.

## Quick start (library)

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

`games()` and `get_game()` include games that SCID has logically deleted, unlike the CLI's export. The [Rust library quick start](https://intermezzo-chess.github.io/scidtopgn/getting-started/library-quick-start/) and the [library guides](https://intermezzo-chess.github.io/scidtopgn/library/) show how to skip them, and how to import, change, search, and save games. The [API documentation](https://docs.rs/scidtopgn) covers each release.

## Documentation

The [documentation site](https://intermezzo-chess.github.io/scidtopgn/) documents the `main` branch:

- [Getting started](https://intermezzo-chess.github.io/scidtopgn/getting-started/): installation and quick starts.
- [CLI](https://intermezzo-chess.github.io/scidtopgn/cli/): every command, option, and exit status.
- [Rust library](https://intermezzo-chess.github.io/scidtopgn/library/): guides and the [API reference](https://intermezzo-chess.github.io/scidtopgn/api/scidtopgn/).
- [SCID database format](https://intermezzo-chess.github.io/scidtopgn/format/): the binary layout of the `.si4`, `.sn4`, and `.sg4` files.
- [Compatibility](https://intermezzo-chess.github.io/scidtopgn/compatibility/): what is tested against SCID vs. PC 4.26, and where scidtopgn differs.

[CONTRIBUTING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md) describes how to build, test, and change scidtopgn and its documentation.

## License

Licensed under the [GNU General Public License, version 3 or later](https://github.com/intermezzo-chess/scidtopgn/blob/main/LICENSE) (GPL-3.0-or-later). Parts of the library are derived from [Scid](https://scid.sourceforge.net/) and [Scid vs. PC](https://scidvspc.sourceforge.net/) by Shane Hudson and others.
