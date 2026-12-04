---
title: "Create games and export PGN"
description: "Build a game from PGN or from its tags, and write a game or a whole database as PGN."
permalink: library/export/index.html
eleventyNavigation:
    key: "Create games and export PGN"
    parent: "Rust library"
    order: 4
---
## Write a game as PGN

[`Game::to_pgn`](/api/scidtopgn/struct.Game.html#method.to_pgn) writes a game as PGN: its tags, then its moves with their variations, NAGs, and comments in lines of up to 80 characters, then the result on a line of its own. The seven standard tags come first, with `?` for those the game lacks:

```rust
use scidtopgn::parse_single_game;

fn main() -> Result<(), scidtopgn::Error> {
    let game = parse_single_game(
        "[White \"Anand\"]\n[Black \"Carlsen\"]\n\n1. e4 e5 (1... c5 {Sicilian}) 1/2-1/2",
    )?;
    assert_eq!(
        game.to_pgn(),
        "[Event \"?\"]\n\
         [Site \"?\"]\n\
         [Date \"????.??.??\"]\n\
         [Round \"?\"]\n\
         [White \"Anand\"]\n\
         [Black \"Carlsen\"]\n\
         [Result \"1/2-1/2\"]\n\
         \n\
         1. e4 e5 (1... c5 {Sicilian})\n\
         1/2-1/2\n"
    );
    Ok(())
}
```

`"` and `\` in tag values are escaped. A brace comment can't hold `}`, so each `{` in a comment is written as `(` and each `}` as `)`, as SCID vs. PC's PGN window writes them. [Export behavior and round trips](/compatibility/pgn/export/) says exactly how each part of a game is written, and what a round trip through PGN keeps.

## Export a database

To export a database as the command-line tool does, write each game that isn't logically deleted, followed by a blank line:

```rust
use std::io::Write;
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("[White \"Anand\"]\n\n1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("[White \"Carlsen\"]\n\n1. d4 d5 *")?)?;
    db.delete_game(1)?;
    db.close()?;

    let mut db = Database::open_read_only(&path)?;
    let mut out = std::io::BufWriter::new(std::fs::File::create(dir.path().join("games.pgn"))?);
    for n in 0..db.num_games() {
        if db.get_entry(n).is_some_and(|entry| entry.get_delete_flag()) {
            continue;
        }
        writeln!(out, "{}", db.get_game(n)?.to_pgn())?;
    }
    out.flush()?;

    let pgn = std::fs::read_to_string(dir.path().join("games.pgn"))?;
    assert!(pgn.contains("Anand") && !pgn.contains("Carlsen"));
    Ok(())
}
```

## Create a game

The simplest way to build a game with moves is to parse PGN, as above. A [`Game`](/api/scidtopgn/struct.Game.html) also has public fields for its names, date, result, ratings, and ECO code, and [`add_tag`](/api/scidtopgn/struct.Game.html#method.add_tag) sets any other tag. [`Game::new`](/api/scidtopgn/struct.Game.html#method.new) makes a game with no moves, whose name tags are `?`:

```rust
use scidtopgn::{parse_single_game, Date, Game, GameResult};

fn main() -> Result<(), scidtopgn::Error> {
    let mut game = parse_single_game("1. e4 e5 2. Nf3 *")?;
    game.white = "Anand".into();
    game.black = "Carlsen".into();
    game.date = Date::new(2023, 6, 1)?;
    game.result = GameResult::Draw;
    game.add_tag("Annotator", "Example");

    let pgn = game.to_pgn();
    assert!(pgn.contains("[Date \"2023.06.01\"]"));
    assert!(pgn.contains("[Result \"1/2-1/2\"]"));
    assert!(pgn.contains("[Annotator \"Example\"]"));
    assert!(pgn.ends_with("1. e4 e5 2. Nf3\n1/2-1/2\n"));

    let empty = Game::new();
    assert_eq!(empty.white, "?");
    Ok(())
}
```

A tag of the seven standard ones, or of a rating, ECO code, or event date, has its own field; set the field rather than adding it with `add_tag`. A tag value can be at most 255 bytes, and a game at most [`MAX_TAGS`](/api/scidtopgn/constant.MAX_TAGS.html) other tag names, to be stored in a database; [Add, copy, and update games](/library/write/) gives the other limits.
