---
title: "Save, discard, and close"
description: "When changes are written, what flush and close guarantee if writing fails, how discard undoes changes, and the limits of those guarantees."
permalink: library/save/index.html
eleventyNavigation:
    key: "Save, discard, and close"
    parent: "Rust library"
    order: 9
---
Changes to a database, made by adding, copying, replacing, deleting, or undeleting games, are kept in memory until one of these writes them:

| Method | Writes the changes | Then |
|--------|--------------------|------|
| [`flush`](/api/scidtopgn/struct.Database.html#method.flush) | Yes | The `Database` stays open. After an error, it keeps the changes for a retry |
| [`close`](/api/scidtopgn/struct.Database.html#method.close) | Yes | The `Database` is gone. After an error, the changes are lost |
| [`discard`](/api/scidtopgn/struct.Database.html#method.discard) | No | The `Database` is gone, and the files are as they were before the changes |
| Dropping it | No | The changes are lost, though the records of games it added may stay in the game file, unused |

**Dropping a `Database` with unwritten changes loses them**, so call `close` when a program is done with it. Reading and closing an unchanged database writes nothing, and a database opened with `open_read_only` is never written.

## Flush and close

`flush` writes the games changed since the database was opened, created, or last flushed: the game file's pending data, then the name file and the index file. It does nothing, and touches no file, if no game changed. `close` does the same and closes the database.

The name file and index file are written in a temporary directory beside the database, and replace the database's files, with the same permissions, only once both are complete. If that fails, the database's name file and index file are as they were, and it reads the same games as before. The new games' records may already be in the game file, as unused bytes at its end, which `discard` or [`compact_games`](/library/compact/) removes.

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("1. e4 *")?)?;
    db.flush()?;
    assert_eq!(Database::open_read_only(&path)?.num_games(), 1);

    db.add_game(&parse_single_game("1. d4 *")?)?;
    db.close()?;
    assert_eq!(Database::open_read_only(&path)?.num_games(), 2);
    Ok(())
}
```

Names are written as UTF-8, including those read as Latin-1 or Windows-1252. If two names of a kind then read the same, they are merged into one, **the names get new IDs**, and the name IDs in every index entry change to match. Every game reads back with the same names as before.

If a game was replaced, SCID's tree cache file (`.stc`) is deleted once the new files are complete, just before they replace the old ones. Adding, deleting, or undeleting games keeps it: SCID ignores results cached for another number of games.

To be able to retry a failed write, or discard the changes after one, call `flush` before `close`:

```rust
use scidtopgn::{parse_single_game, Database};

fn save(mut db: Database) -> Result<(), scidtopgn::Error> {
    if let Err(err) = db.flush() {
        eprintln!("couldn't write the database: {err}");
        db.discard()?;
        return Err(err);
    }
    db.close()
}

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    db.add_game(&parse_single_game("1. e4 *")?)?;
    save(db)
}
```

## Discard changes

`discard` closes the database without writing the changes made since it was opened, created, or last flushed, so that its files are as they were then. `add_game` and `update_game` write each block of the game file as it fills, before `flush`, and `discard` cuts the game file back to its earlier length, which removes those records, including any left by a game that failed to be added. So a program can add a batch of games and keep none of them if one fails:

```rust
use scidtopgn::{parse_pgn, parse_single_game, Database};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.close()?;
    let before = std::fs::read(path.with_extension("sg4"))?;

    let mut db = Database::open(&path)?;
    // The second game's comment makes its record too large to store.
    let big = format!("[White \"Carlsen\"]\n\n1. d4 {{{}}} d5 *", "x".repeat(140_000));
    let games = parse_pgn(&format!("[White \"Kasparov\"]\n\n1. c4 *\n\n{big}"))?;
    match games.iter().try_for_each(|game| db.add_game(game).map(drop)) {
        Ok(()) => db.close()?,
        Err(_) => db.discard()?,
    }

    assert_eq!(std::fs::read(path.with_extension("sg4"))?, before);
    assert_eq!(Database::open(&path)?.num_games(), 1);
    Ok(())
}
```

## Name frequency overflow

A name can have at most 16,777,215 references, counting logically deleted games, and a player who is both White and Black in a game counts twice. A change that would exceed that returns `Error::NameFrequencyOverflow` before adding names or a game record, and `flush` returns it if names that read the same would together exceed it. Reduce the count first, for example by using `compact_games` to remove enough deleted games, or discard the pending changes. [Name frequencies and the storage limit](/compatibility/preservation/#name-frequencies-and-the-storage-limit) has the details.

## Limits

- A process killed while writing the files leaves the database as it was, and beside it the temporary directory, named `.scidtopgn-compact-*`, which can be removed.
- Each file is moved aside before its replacement moves into place. If a process is killed during those few renames, or a rename fails and a file can't be moved back, that directory stays, holding the original files as `old.si4` and `old.sn4`, and a file of the database can be missing. Moving them back over the database's files makes the database as it was.
- The new files need disk space alongside the old ones, and the database's directory must be writable, even if its files are.
- The new files are new: a hard link to an old one keeps the old contents, and they keep only the old files' permissions, not their owner, access control lists, or extended attributes.
- Nothing is synced to disk, so this doesn't protect against a power loss. Other programs must not have the database open for writing.

`flush` and `close` return `Error::Io` if the name file or index file is read-only or a symbolic link, because replacing a read-only file would ignore its protection, and replacing a link would leave the file it links to out of date.
