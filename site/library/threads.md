---
title: "Threading and shared access"
description: "Which types can be sent and shared between threads, how to share a Database, and why other programs mustn't write to a database at the same time."
permalink: library/threads/index.html
eleventyNavigation:
    key: "Threading and shared access"
    parent: "Rust library"
    order: 11
---
Every public type is `Send` and `Sync`, and errors are also `'static`, so they can be stored, for example in `anyhow::Error`. Losing either is a breaking change.

## Sharing a database between threads

A `Database` takes `&mut self` to read games, because it reads the game file as games are read. To share one between threads, put it behind a `Mutex`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.close()?;

    let db = Arc::new(Mutex::new(Database::open_read_only(&path)?));
    let handles: Vec<_> = (0..2)
        .map(|n| {
            let db = Arc::clone(&db);
            thread::spawn(move || db.lock().unwrap().get_game(n).map(|game| game.white))
        })
        .collect();
    let mut white = Vec::new();
    for handle in handles {
        white.push(handle.join().unwrap()?);
    }
    white.sort();
    assert_eq!(white, ["Anand", "Carlsen"]);
    Ok(())
}
```

Methods that read only the index and names, such as [`get_entry`](/api/scidtopgn/struct.Database.html#method.get_entry), [`num_games`](/api/scidtopgn/struct.Database.html#method.num_games), and [`search_header`](/api/scidtopgn/struct.Database.html#method.search_header), take `&self`, so an `RwLock` lets several threads call them at once. To read games in parallel, each thread can open the database with its own [`open_read_only`](/api/scidtopgn/struct.Database.html#method.open_read_only); each then holds its own copy of the index and names in memory.

A [`PgnParser`](/api/scidtopgn/struct.PgnParser.html) is `Send` and `Sync` too, so the reader given to [`from_reader`](/api/scidtopgn/struct.PgnParser.html#method.from_reader) must be `Send`: pass `std::io::stdin()` rather than its lock.

## Other programs

The crate doesn't lock a database's files. While one `Database` writes a database, no other `Database`, in this process or another, and no other program, such as SCID vs. PC, may have it open for writing, and readers that opened it before the write keep what they read then. Writes are designed so that a failure leaves the database readable, as [Save, discard, and close](/library/save/#limits) describes, but not for programs writing at the same time.
