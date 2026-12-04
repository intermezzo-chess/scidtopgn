---
title: "Rust library quick start"
description: "Add the scidtopgn crate, import PGN into a new database, and export its games as PGN."
permalink: getting-started/library-quick-start/index.html
eleventyNavigation:
    key: "Rust library quick start"
    parent: "Getting started"
    order: 3
---
Add the crate to a project, which needs Rust 1.97 or later:

```bash
cargo add scidtopgn
```

## Import PGN, then export it

This program creates a database, imports two games from PGN, keeps those that parse, and writes the database's files with `close`. It then opens the database again and prints each game as PGN. It works in a temporary directory, made with the [`tempfile`](https://crates.io/crates/tempfile) crate, so it changes no database of yours.

```rust
use scidtopgn::{Database, PgnParser};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    // A database is three files that share this path, without an extension.
    let path = dir.path().join("games");

    let pgn = "[Event \"Example\"]\n[White \"Anand\"]\n[Black \"Carlsen\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n\n\
               [Event \"Example\"]\n\n1. e4 Ke7 Ke2 *\n";

    let mut db = Database::create(&path)?;
    for result in PgnParser::new(pgn) {
        match result {
            Ok(game) => {
                db.add_game(&game)?;
            }
            // The second game has an illegal move, so it is skipped.
            Err(err) => eprintln!("skipped: {err}"),
        }
    }
    // Writes the new games to the files. Without it, they are lost.
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    assert_eq!(db.num_games(), 1);
    for game in db.games() {
        print!("{}", game?.to_pgn());
    }
    Ok(())
}
```

Every fallible function returns [`scidtopgn::Result`](/api/scidtopgn/type.Result.html), whose error is [`scidtopgn::Error`](/api/scidtopgn/enum.Error.html). Here `?` turns it into a `Box<dyn std::error::Error>`; [Errors and damaged data](/library/errors/) shows how to match on it instead.

Changes are written only by `close` or `flush`. Dropping a `Database` loses them, as [Save, discard, and close](/library/save/) explains.

## Read an existing database

To read a database without changing it, open it with `open_read_only`, which needs no file to be writable. `games()` includes games that SCID has logically deleted; the `scidtopgn` command skips them when it exports. To skip them too, check each game's index entry first:

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.delete_game(0)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    for n in 0..db.num_games() {
        if db.get_entry(n).is_some_and(|entry| entry.get_delete_flag()) {
            continue;
        }
        let game = db.get_game(n)?;
        println!("game {}: {} vs. {}", n + 1, game.white, game.black);
    }
    Ok(())
}
```

Games are numbered from 0 in the library, and from 1 in its error messages and in the command-line tool.

## Next steps

- [Rust library overview](/library/): the core types and how the guides are organized.
- [Open and create databases](/library/open/): read-only and writable access, and what `create` replaces.
- [API reference](/api/scidtopgn/): every public item.
