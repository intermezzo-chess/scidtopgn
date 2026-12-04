---
title: "Search game headers"
description: "Select games by their names, date, result, ratings, ECO code, length, side to move, and flags, as SCID's header search does, without reading their records."
permalink: library/search/index.html
eleventyNavigation:
    key: "Search game headers"
    parent: "Rust library"
    order: 6
---
[`Database::search_header`](/api/scidtopgn/struct.Database.html#method.search_header) returns the numbers of the games that meet every criterion of a [`HeaderSearch`](/api/scidtopgn/struct.HeaderSearch.html), counting from 0, in order, as SCID vs. PC's header search (`sc_search header`) selects them. It reads only the index and the names, never a game's record, so it takes `&self`.

`HeaderSearch::default()` matches what SCID's search window matches with nothing filled in: every game of at most 999 half-moves, deleted or not. Set the fields to narrow it:

```rust
use scidtopgn::{parse_single_game, Database, GameResult, HeaderSearch};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    for pgn in [
        "[White \"Carlsen, Magnus\"]\n[Black \"Anand\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0",
        "[White \"Anand\"]\n[Black \"Carlsen, Magnus\"]\n[Result \"0-1\"]\n\n1. d4 d5 0-1",
    ] {
        db.add_game(&parse_single_game(pgn)?)?;
    }

    let mut wins = HeaderSearch::default();
    wins.white = Some("carlsen".into());
    wins.results = vec![GameResult::White];
    assert_eq!(db.search_header(&wins)?, [0]);

    // With colors ignored, the wins as Black match too.
    wins.ignore_colors = true;
    assert_eq!(db.search_header(&wins)?, [0, 1]);
    Ok(())
}
```

## Criteria

Each field of `HeaderSearch` is one criterion, and [the command-line tool's options](/cli/search/#search-options) are the same criteria, with the same rules:

| Field | Matches |
|-------|---------|
| `white`, `black`, `event`, `site`, `round` | A name that contains the text, ignoring ASCII case and spaces, or, in double quotes, matches it as a pattern |
| `dates` | A date in the range. Unknown parts of a game's date come first |
| `results` | One of the results. By default, all four |
| `white_elo`, `black_elo` | A rating in the range. A player without one counts with their highest rating in the database, or 0 |
| `elo_diff` | White's rating minus Black's in the range. A range whose start is above its end is swapped, as in SCID |
| `eco`, `with_no_eco` | An ECO code in the range, and, if `with_no_eco`, a game with none |
| `length` | A number of half-moves in the range. [`DEFAULT_MAX_LENGTH`](/api/scidtopgn/constant.DEFAULT_MAX_LENGTH.html), 999, is the default end |
| `to_move` | The side to move at the end of the game |
| `game_numbers` | A game number in the range, counting from 1, unlike the numbers the search returns. A negative number counts from the end: -1 is the last game |
| `ignore_colors` | Also the games with White and Black swapped |
| `flags` | Each flag that is required or excluded, as a [`HeaderFlags`](/api/scidtopgn/struct.HeaderFlags.html) of [`FlagMatch`](/api/scidtopgn/enum.FlagMatch.html) values |

The [API reference for `HeaderSearch`](/api/scidtopgn/struct.HeaderSearch.html) gives each field's type and default.

## Deleted games and limits

Logically deleted games match unless `flags.deleted` excludes them. To leave them out, as the command-line tool's export does:

```rust
use scidtopgn::{parse_single_game, Database, FlagMatch, HeaderSearch};

fn main() -> Result<(), scidtopgn::Error> {
    let dir = tempfile::tempdir()?;
    let mut db = Database::create(dir.path().join("games"))?;
    db.add_game(&parse_single_game("1. e4 e5 *")?)?;
    db.add_game(&parse_single_game("1. d4 d5 *")?)?;
    db.delete_game(0)?;

    let mut search = HeaderSearch::default();
    assert_eq!(db.search_header(&search)?, [0, 1]);
    search.flags.deleted = FlagMatch::No;
    assert_eq!(db.search_header(&search)?, [1]);
    Ok(())
}
```

As in SCID, a game whose index entry gives it no record never matches. The game length, side to move, and promotion, comment, variation, and annotation flags come from the index; version 0.1.0 of this crate stored them as 0 for each game it added. A search returns `Error::NameNotFound` for a game whose index entry refers to a name the name file lacks, if that name is one the search compares.

[Search fields and derived game metadata](/format/si4/search-fields/) describes the index fields a search reads.
