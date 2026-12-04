---
title: "Add, copy, and update games"
description: "Add games to a database, copy them from another database without decoding them, and replace them, with the limits on what can be stored."
permalink: library/write/index.html
eleventyNavigation:
    key: "Add, copy, and update games"
    parent: "Rust library"
    order: 5
---
Each of these changes a database open for changes, with [`open`](/api/scidtopgn/struct.Database.html#method.open) or [`create`](/api/scidtopgn/struct.Database.html#method.create), and is written to the files by [`flush`](/api/scidtopgn/struct.Database.html#method.flush) or [`close`](/api/scidtopgn/struct.Database.html#method.close). On a database opened with `open_read_only`, each returns `Error::ReadOnly`.

| Method | Does |
|--------|------|
| [`add_game`](/api/scidtopgn/struct.Database.html#method.add_game) | Encodes a `Game` and adds it at the end, returning its number |
| [`copy_game`](/api/scidtopgn/struct.Database.html#method.copy_game) | Copies a game of another database as stored, without decoding it, and adds it at the end |
| [`update_game`](/api/scidtopgn/struct.Database.html#method.update_game) | Replaces a game with a `Game`, keeping its number and flags |

## Add games

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;

    let game = parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?;
    assert_eq!(db.add_game(&game)?, 0);
    assert_eq!(db.add_game(&game)?, 1);
    db.close()?;
    Ok(())
}
```

As in SCID, the game's event date is kept only if the index can hold it, within 3 years of the game's year. A tag name longer than 240 bytes is cut to 240, and a player, event, site, or round name longer than 255 bytes is cut to 255. Unlike SCID, a cut that would split a character ends before it.

`add_game` returns an error, and adds nothing, if the game can't be stored:

| Error | Cause |
|-------|-------|
| `Error::GameTooLarge` | The game's record is longer than 131,071 bytes, the most the index can record |
| `Error::TagTooLong` | A tag's value is longer than 255 bytes |
| `Error::EmptyTagName` | A tag's name is empty |
| `Error::TooManyTags` | [`Game::tags`](/api/scidtopgn/struct.Game.html#structfield.tags) has more than [`MAX_TAGS`](/api/scidtopgn/constant.MAX_TAGS.html) names, which SCID can't read |
| `Error::IndexFull`, `Error::NameBaseFull`, `Error::GameFileFull` | The database can't hold another game, name, or record |
| `Error::InvalidMove`, `Error::InvalidFen` | The game's moves or starting position can't be stored |
| `Error::NameFrequencyOverflow` | A name would be used more than 16,777,215 times |

A tag value of exactly 255 bytes is stored, as SCID stores it, but SCID vs. PC 4.26 overruns a buffer when it reads such a value back, and can lose the tag's name. PGN import warns about such a value with `PgnWarningKind::TagValueScidMisreads`. [Format limits and validation rules](/format/limits/) lists every limit of the format.

## Copy games between databases

`copy_game` copies a game's record and index entry as stored, as SCID's `scmerge` and the command-line tool's [`merge`](/cli/merge/) do. Only the entry's name IDs, which refer to this database's names, and the record's offset change, so a logically deleted game stays deleted, and the game is exactly as it was. The source can be open read-only:

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut source = Database::create(dir.path().join("source"))?;
    source.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    source.delete_game(0)?;

    let mut db = Database::create(dir.path().join("games"))?;
    assert_eq!(db.copy_game(&mut source, 0)?, 0);
    assert!(db.get_entry(0).unwrap().get_delete_flag());
    assert_eq!(db.get_game(0)?.white, "Anand");
    Ok(())
}
```

## Replace a game

`update_game` replaces a game, which keeps its number and its user-settable flags, including the delete flag. As in SCID, the new record is added to the end of the game file, and the old one stays there unused until [`compact_games`](/library/compact/). The names the game no longer uses stay in the name file until [`compact_names`](/library/compact/). The old record isn't read, so a game that can't be read can still be replaced.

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
    db.update_game(0, &parse_single_game("[White \"Kasparov\"]\n\n1. c4 *")?)?;
    db.close()?;

    let mut db = Database::open(&path)?;
    assert_eq!(db.get_game(0)?.white, "Kasparov");
    assert_eq!(db.num_games(), 2);
    Ok(())
}
```

Writing a replaced game deletes SCID's tree cache file (`.stc`), as SCID does when it saves a game: the number of games stays the same, so SCID would otherwise use the old game's results.

## After an error

After an error from any of these, the game's index entry and the name frequencies are unchanged, though a new name or record may stay in the files unused. To keep none of a batch of games if one fails, [`discard`](/library/save/#discard-changes) the changes.
