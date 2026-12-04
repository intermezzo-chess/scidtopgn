---
title: "Read games and metadata"
description: "Read games one at a time or in order, read index entries without decoding games, skip logically deleted games, and list names."
permalink: library/read/index.html
eleventyNavigation:
    key: "Read games and metadata"
    parent: "Rust library"
    order: 2
---
A database gives two views of each game:

- Its **index entry**, an [`IndexEntry`](/api/scidtopgn/struct.IndexEntry.html) from [`get_entry`](/api/scidtopgn/struct.Database.html#method.get_entry): the date, result, ratings, ECO code, flags, number of half-moves, and name IDs the index file holds. Reading it decodes nothing, so it is fast, and it works when the game's record is damaged.
- The **game** itself, a [`Game`](/api/scidtopgn/struct.Game.html) from [`get_game`](/api/scidtopgn/struct.Database.html#method.get_game) or [`games`](/api/scidtopgn/struct.Database.html#method.games): the names, date, result, ratings, and ECO code from the index and name files, and the moves, comments, and other tags from the game file. A name that is missing from the name file is `?`.

[`num_games`](/api/scidtopgn/struct.Database.html#method.num_games) counts every stored game, including logically deleted ones.

## Logically deleted games

SCID deletes a game by setting its delete flag. The game's record stays in the database, and its number doesn't change, until the database is compacted. `num_games`, `games`, and `get_game` include deleted games, which is useful for inspecting or recovering them. The `scidtopgn` command skips them when it exports, as SCID does. To do the same, check each game's delete flag before reading it:

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.delete_game(0)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    let mut white = Vec::new();
    for n in 0..db.num_games() {
        if db.get_entry(n).is_some_and(|entry| !entry.get_delete_flag()) {
            white.push(db.get_game(n)?.white);
        }
    }

    // Game 0 is deleted. Game 1 keeps its number.
    assert_eq!(white, ["Carlsen"]);
    assert_eq!(db.num_games(), 2);
    Ok(())
}
```

## Every game in order

`games` returns an iterator that reads every game in order, deleted games included. Each item is the result of `get_game`: a game that can't be read gives an error, and the iterator goes on to the next game.

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    let white = db
        .games()
        .map(|game| Ok(game?.white))
        .collect::<scidtopgn::Result<Vec<_>>>()?;
    assert_eq!(white, ["Anand", "Carlsen"]);
    Ok(())
}
```

Reading a game takes `&mut self`, because the game file is read as games are, so a `Database` can't be read from two threads at once; [Threading and shared access](/library/threads/) says what to do instead.

## Index entries

An index entry holds what SCID's searches and lists use, without the game's moves:

```rust
use scidtopgn::{parse_single_game, Database, GameResult};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    db.add_game(&parse_single_game(
        "[Date \"2023.06.01\"]\n[WhiteElo \"2850\"]\n[Result \"1-0\"]\n[ECO \"B20\"]\n\n1. e4 c5 1-0",
    )?)?;

    let entry = db.get_entry(0).unwrap();
    assert_eq!(entry.get_year(), 2023);
    assert_eq!(entry.get_result(), GameResult::White);
    assert_eq!(entry.get_white_elo(), 2850);
    assert_eq!(entry.get_eco_string().as_deref(), Some("B20"));
    assert_eq!(entry.get_num_half_moves(), 2);
    assert!(!entry.get_delete_flag());
    Ok(())
}
```

The game length and the promotion, comment, variation, and annotation counts and flags come from the index. Version 0.1.0 of this crate stored them as 0 for each game it added. [Game entries and packed fields](/format/si4/entries/) describes each field of an entry.

## Names

[`name_count`](/api/scidtopgn/struct.Database.html#method.name_count) gives the number of names of each kind in the name file, which can include names that only deleted games, or no game, use. [`converted_names`](/api/scidtopgn/struct.Database.html#method.converted_names) lists the names that weren't valid UTF-8 in the file and were read as Windows-1252:

```rust
use scidtopgn::{parse_single_game, Database, NameType};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n[Black \"Carlsen\"]\n\n1. e4 e5 *")?)?;
    assert_eq!(db.name_count(NameType::Player), 2);
    assert!(db.converted_names().is_empty());
    Ok(())
}
```

Writing a database stores such names as UTF-8, as described in [Names that aren't UTF-8](/cli/#names-that-aren-t-utf-8), and the list is then empty.

## A game's moves

A game's moves are a tree in [`Game::moves`](/api/scidtopgn/struct.Game.html#structfield.moves). [`Game::first_move`](/api/scidtopgn/struct.Game.html#structfield.first_move) is the index of the main line's start marker, a node with no move, and each node's `next` is the node after it in its line. A move's `var_child` is the start marker of its first variation:

```rust
use scidtopgn::parse_single_game;

fn main() -> Result<(), scidtopgn::Error> {
    let game = parse_single_game("1. e4 e5 (1... c5 {Sicilian}) 2. Nf3 *")?;

    let mut main_line = Vec::new();
    let mut node = game.first_move.and_then(|start| game.moves[start].next);
    while let Some(index) = node {
        let current = &game.moves[index];
        if current.move_data.is_some() {
            main_line.push(current.san.as_str());
        }
        node = current.next;
    }
    assert_eq!(main_line, ["e4", "e5", "Nf3"]);
    Ok(())
}
```

To write a game, rather than walk it, use [`Game::to_pgn`](/library/export/).
