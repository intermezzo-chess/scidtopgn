---
title: "Open and create databases"
description: "Open a database for reading only or for changes, create a new one, and what each does to the files."
permalink: library/open/index.html
eleventyNavigation:
    key: "Open and create databases"
    parent: "Rust library"
    order: 1
---
A database is three files that share a path without the extension, and every function that opens or creates one takes that path: `games`, not `games.si4`.

| Function | Files must be | Changes allowed | If no database is there |
|----------|---------------|-----------------|-------------------------|
| [`Database::open_read_only`](/api/scidtopgn/struct.Database.html#method.open_read_only) | Readable | None: changes return `Error::ReadOnly`, and nothing is written | `Error::File` |
| [`Database::open`](/api/scidtopgn/struct.Database.html#method.open) | Readable, and writable to write changes | All | `Error::File` |
| [`Database::create`](/api/scidtopgn/struct.Database.html#method.create) | Writable | All | Creates it |

## Read only

Use `open_read_only` whenever a program only reads a database. None of its files needs to be writable, and nothing writes to them, even `close`:

```rust
use scidtopgn::{parse_single_game, Database, Error};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    assert_eq!(db.get_game(0)?.white, "Anand");

    let game = parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?;
    assert!(matches!(db.add_game(&game), Err(Error::ReadOnly)));
    assert_eq!(db.num_games(), 1);
    Ok(())
}
```

## For changes

`open` reads the database the same way, and also allows adding, replacing, deleting, and undeleting games. The changes are written only by [`flush`](/api/scidtopgn/struct.Database.html#method.flush) or [`close`](/api/scidtopgn/struct.Database.html#method.close), which need the database's directory to be writable, because they write the new name and index files there before replacing the old ones; [Save, discard, and close](/library/save/) explains how.

Opening a database that isn't there, or whose index file is of another SCID format version, fails with an error that names the file:

```rust
use scidtopgn::{Database, DatabaseFile, Error};

fn main() {
    let dir = tempfile::tempdir().unwrap();
    let missing = Database::open(dir.path().join("missing"));
    assert!(matches!(
        missing,
        Err(Error::File { file: DatabaseFile::Index, .. })
    ));
}
```

## Create

`create` makes an empty database, writing all three files at once, so it can be opened even if no game is ever added. **It replaces the files of any database already at the path**, and deletes SCID's tree cache file (`.stc`), as SCID does, because SCID would use it for the new database once that has as many games as the old one:

```rust
use scidtopgn::Database;

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");

    Database::create(&path)?;

    assert!(path.with_extension("si4").exists());
    assert!(path.with_extension("sn4").exists());
    assert!(path.with_extension("sg4").exists());
    assert_eq!(Database::open(&path)?.num_games(), 0);
    Ok(())
}
```

To add games to a database only if it exists, and create it otherwise, as the command-line tool's `import` does, check for the index file first:

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");

    for _ in 0..2 {
        let mut db = if path.with_extension("si4").exists() {
            Database::open(&path)?
        } else {
            Database::create(&path)?
        };
        db.add_game(&parse_single_game("1. e4 e5 *")?)?;
        db.close()?;
    }
    assert_eq!(Database::open(&path)?.num_games(), 2);
    Ok(())
}
```

[Working safely with database files](/getting-started/safety/) has more on backups and replacing databases.

## What opening reads

Opening reads the whole index file and name file into memory, about 60 bytes for each game, and opens the game file, whose records are read as games are. A name that isn't valid UTF-8 is read as Windows-1252, and [`converted_names`](/api/scidtopgn/struct.Database.html#method.converted_names) lists it; [Read games and metadata](/library/read/) shows how. [`path`](/api/scidtopgn/struct.Database.html#method.path) returns the path the database was opened with.
