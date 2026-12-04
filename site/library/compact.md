---
title: "Compact games and names"
description: "Remove logically deleted games and unused records, renumbering the games, and remove names that no game uses, as SCID's Compact commands do."
permalink: library/compact/index.html
eleventyNavigation:
    key: "Compact games and names"
    parent: "Rust library"
    order: 8
---
Deleting and replacing games leaves data in the files that no game needs: the records of deleted and replaced games, and names that no game uses. SCID's Compact commands remove them, and so do these:

| Method | Removes | Renumbers |
|--------|---------|-----------|
| [`compact_games`](/api/scidtopgn/struct.Database.html#method.compact_games) | Logically deleted games, and records no game uses | **Games**, from 0 |
| [`compact_names`](/api/scidtopgn/struct.Database.html#method.compact_names) | Names no game uses | **Names**, which only index entries refer to |

Each writes any unwritten changes too, and replaces the database's files only once the new ones are complete, as [`flush`](/library/save/) does. No other program should have the database open while it is compacted.

## Compact games

`compact_games` copies the games that aren't deleted, in order, to a new index file and game file, which replace the old ones. **A game's number changes** if a game before it was deleted. Each record and index entry is copied as stored, apart from where the record is, so the record of a game that [`update_game`](/library/write/#replace-a-game) replaced is removed too.

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.close()?;

    let mut db = Database::open(&path)?;
    db.delete_game(0)?;
    db.compact_games()?;

    assert_eq!(db.num_games(), 1);
    assert_eq!(db.get_game(0)?.white, "Carlsen");
    Ok(())
}
```

The index header is kept, apart from the number of games. As in SCID, its auto-load game is a game number that isn't changed, so it may name a different game. The name frequencies are counted again from the games that are left, and SCID's tree cache file (`.stc`), whose game numbers would be out of date, is deleted. Names that no game uses stay until `compact_names`.

## Compact names

`compact_names` counts every name's uses again, without trusting the frequencies in the name file, and drops the names that no game uses. **The other names get new IDs**, from 0 in the order of their old ones, and the name IDs in every index entry change to match. Nothing else does. As in SCID, a name that only logically deleted games use is kept; call `compact_games` first to drop it.

```rust
use scidtopgn::{parse_single_game, Database, NameType};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.close()?;

    let mut db = Database::open(&path)?;
    db.update_game(0, &parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    let players = db.name_count(NameType::Player);

    // Anand is no longer used.
    db.compact_names()?;
    assert_eq!(db.name_count(NameType::Player), players - 1);
    assert_eq!(db.get_game(0)?.white, "Carlsen");
    Ok(())
}
```

If every name is used and none are merged, the IDs don't change, and no file is changed, unless the name file held names that weren't UTF-8, which it then stores as UTF-8.

## Errors

Both return `Error::ReadOnly` for a database opened read-only, and `Error::Io` if a file can't be written or replaced, or the name or index file is read-only or a symbolic link. `compact_games` returns `Error::Game` for the first game that isn't deleted whose record can't be read. After an error, the database's files aren't compacted: `compact_games` leaves the index and name files as they were, and `compact_names` leaves them as they were before it, or after it wrote the unwritten changes. The exception is a file that was moved aside and couldn't be put back, which is left in the temporary directory, as [Save, discard, and close](/library/save/#limits) describes. The `Database` keeps its unwritten changes for a retry. The [API reference](/api/scidtopgn/struct.Database.html#method.compact_games) gives every case.
