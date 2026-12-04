---
title: "Errors and damaged data"
description: "The Error type, how to match on it, how game numbers appear in errors, and how to read a database with damaged games or names SCID refuses."
permalink: library/errors/index.html
eleventyNavigation:
    key: "Errors and damaged data"
    parent: "Rust library"
    order: 10
---
Every fallible function returns [`scidtopgn::Result`](/api/scidtopgn/type.Result.html), whose error is [`scidtopgn::Error`](/api/scidtopgn/enum.Error.html). Errors that wrap another error, such as `Error::File` and `Error::Game`, expose it through `std::error::Error::source`, so the whole chain can be reported. Every error is `Send`, `Sync`, and `'static`, so it can be stored, for example in `anyhow::Error`.

**Match on the variants and their fields, not on the messages**: the text that `Display` writes can change in any release. New variants, and new fields of a variant, can be added in a minor release, so a `match` needs a `_` arm.

```rust
use scidtopgn::{Database, DatabaseFile, Error};

fn main() {
    let err = Database::open("no/such/database").err().unwrap();
    match &err {
        Error::File { file, source, .. } => {
            assert_eq!(*file, DatabaseFile::Index);
            assert!(matches!(**source, Error::Io(_)));
        }
        other => panic!("unexpected error: {other}"),
    }
    assert_eq!(err.to_string(), "SCID index file (.si4)");
}
```

## Kinds of error

| Errors | When |
|--------|------|
| `File` | A database's file can't be opened, read, or created. It names the file, as a [`DatabaseFile`](/api/scidtopgn/enum.DatabaseFile.html), and wraps the cause, such as `Io`, `InvalidMagic`, `UnsupportedVersion`, or `Truncated` |
| `Game`, `GameNotFound` | A game can't be read, or there is no game with that number |
| `CorruptGame`, `GameOutOfRange`, `NameNotFound` | What is wrong with a game that can't be read, wrapped in `Game` |
| `Parse`, `PgnMove`, `PgnGame` | PGN that can't be read. `PgnGame` gives the game's number and line in the input |
| `GameTooLarge`, `TagTooLong`, `TooManyTags`, `EmptyTagName`, `InvalidMove`, `InvalidFen` | A game that can't be stored |
| `IndexFull`, `NameBaseFull`, `GameFileFull`, `NameFrequencyOverflow` | A database that can't hold more |
| `ReadOnly` | A change to a database opened with `open_read_only` |
| `Io` | Any other error from the operating system |

The [API reference for `Error`](/api/scidtopgn/enum.Error.html) lists every variant and its fields.

## Game numbers in errors

Games are numbered from 0 in the API, and **from 1 in errors**, as the command-line tool numbers them. So `get_game(2)` on a database of two games returns `Error::GameNotFound { number: 3, .. }`:

```rust
use scidtopgn::{parse_single_game, Database, Error};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    db.add_game(&parse_single_game("1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("1. d4 d5 *")?)?;

    assert!(matches!(db.get_game(2), Err(Error::GameNotFound { number: 3, .. })));
    Ok(())
}
```

## Damaged games

A game whose record can't be decoded returns `Error::Game` from `get_game`, and from that game's item of `games()`, which goes on to the next game. Opening the database, its index entries, header searches, and the other games aren't affected. So a program can read every game it can, and report the others, as the command-line tool's [`validate`](/cli/validate/) does:

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("1. e4 e5 *")?)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    let mut damaged = Vec::new();
    for n in 0..db.num_games() {
        if let Err(err) = db.get_game(n) {
            damaged.push((n, err));
        }
    }
    assert!(damaged.is_empty());
    Ok(())
}
```

## What makes SCID refuse a database

scidtopgn reads some databases that SCID vs. PC 4.26 refuses to open, or whose games it reports as corrupt. Two methods report what SCID would refuse, without failing:

- [`name_order_problems`](/api/scidtopgn/struct.Database.html#method.name_order_problems) lists pairs of names stored in an order SCID doesn't accept. [`NameOrderKind::scid_refuses`](/api/scidtopgn/enum.NameOrderKind.html#method.scid_refuses) says whether SCID refuses to open the database or only can fail to find names in it.
- [`game_problems`](/api/scidtopgn/struct.Database.html#method.game_problems) lists what in a game's index entry makes SCID refuse the game or the database: a name ID that no name has, or a record that crosses a block of the game file.

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("1. e4 e5 *")?)?;
    db.close()?;

    let db = Database::open_read_only(&path)?;
    for problem in db.name_order_problems() {
        let refused = if problem.kind.scid_refuses() { "SCID refuses it" } else { "SCID opens it" };
        eprintln!("{problem}: {refused}");
    }
    assert!(db.game_problems(0)?.is_empty());
    Ok(())
}
```

Writing the database puts its names in order, so the list of name problems is then empty. [Validate a database](/cli/validate/) has a table of each problem and what SCID does with it.
