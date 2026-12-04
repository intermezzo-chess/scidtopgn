---
title: "Delete, undelete, and identify twins"
description: "Mark games as logically deleted and restore them, and find and delete twin games as SCID's Delete Twin Games command does."
permalink: library/delete/index.html
eleventyNavigation:
    key: "Delete, undelete, and identify twins"
    parent: "Rust library"
    order: 7
---
## Logical deletion

SCID deletes a game by setting its delete flag, as [`delete_game`](/api/scidtopgn/struct.Database.html#method.delete_game) does. The game's record, its number, and the name frequencies don't change, so [`undelete_game`](/api/scidtopgn/struct.Database.html#method.undelete_game) can restore it, until [`compact_games`](/library/compact/) removes it. Deleting a game that is already deleted, or undeleting one that isn't, does nothing.

```rust
use scidtopgn::{parse_single_game, Database};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games");
    let mut db = Database::create(&path)?;
    db.add_game(&parse_single_game("1. e4 e5 *")?)?;
    db.close()?;

    let mut db = Database::open(&path)?;
    db.delete_game(0)?;
    db.close()?;

    let mut db = Database::open(&path)?;
    assert!(db.get_entry(0).unwrap().get_delete_flag());
    assert_eq!(db.num_games(), 1);

    db.undelete_game(0)?;
    assert!(!db.get_entry(0).unwrap().get_delete_flag());
    db.close()?;
    Ok(())
}
```

The changes are written by [`flush`](/api/scidtopgn/struct.Database.html#method.flush) or [`close`](/api/scidtopgn/struct.Database.html#method.close). Deleting or undeleting games keeps SCID's tree cache (`.stc`), as SCID does.

## Twin games

[`delete_twins`](/api/scidtopgn/struct.Database.html#method.delete_twins) finds twin games, copies of a game such as one imported twice, and marks the copies SCID vs. PC would delete as logically deleted, as its Delete Twin Games command (`sc_base duplicates`) does. It returns the numbers of the games it deleted, in order. Only delete flags change, and ratings if [`TwinOptions::copy_ratings`](/api/scidtopgn/struct.TwinOptions.html#structfield.copy_ratings) is set: records, names, and game numbers stay the same.

```rust
use scidtopgn::{parse_single_game, Database, TwinOptions};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    let short = "[White \"Anand\"]\n[Black \"Carlsen\"]\n\n\
        1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 *";
    let long = "[White \"Anand\"]\n[Black \"Carlsen\"]\n\n\
        1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 *";
    db.add_game(&parse_single_game(long)?)?;
    db.add_game(&parse_single_game(short)?)?;

    // The shorter game is deleted by default.
    assert_eq!(db.delete_twins(&TwinOptions::default())?, [1]);
    db.compact_games()?;
    assert_eq!(db.num_games(), 1);
    Ok(())
}
```

Two games that aren't deleted are twins if they match in every way the [`TwinOptions`](/api/scidtopgn/struct.TwinOptions.html) select: players, colors, event, site, round, year, month, day, result, ECO code, moves, and the other options. Of each pair, the one [`TwinOptions::delete`](/api/scidtopgn/struct.TwinOptions.html#structfield.delete) chooses is deleted: by default the game with fewer half-moves, or the lower-numbered game if they have as many. Pairs are compared in SCID's order, and a game deleted earlier doesn't match later, so of three or more twins the same games are kept as in SCID. A game of at most 2 half-moves can also be the twin of a full game with the same year, site, and round, as SCID takes it to hold the full game's place.

`TwinOptions::default()` has the defaults of SCID vs. PC's Delete Twin Games window. The `sc_base duplicates` command's own defaults differ in three fields:

| Field | Default | Command's default |
| --- | --- | --- |
| `players` | `true` | `false` |
| `event` | `false` | `true` |
| `skip_short` | `true` | `false` |

The window also clears every game's delete flag before searching, unless its Undelete option is turned off. There is no such option here, because it would undelete games that were deleted on purpose. To do the same, call `undelete_game` on each game first.

As in SCID, the half-move counts, home pawn lists, and comment and variation counts come from the index. Version 0.1.0 of this crate stored them as 0, so each game it added counts as having no moves, as SCID also counts it. Moves are decoded as SCID's twin search decodes them, without checking that they are legal; a game whose record can't be read returns `Error::Game`, and then nothing has changed.

[Deliberate differences and shared limits](/compatibility/differences/) and the [compatibility matrix](/compatibility/matrix/) say how twin deletion is checked against SCID.
