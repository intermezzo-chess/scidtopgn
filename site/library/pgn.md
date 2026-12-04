---
title: "Parse PGN and handle parser warnings"
description: "Read games from PGN text, bytes, files, or stdin, keep the games that parse, and report errors and warnings by game and line."
permalink: library/pgn/index.html
eleventyNavigation:
    key: "Parse PGN and handle parser warnings"
    parent: "Rust library"
    order: 3
---
The crate reads the same PGN notation as SCID, such as `0-0`, `ed` for `exd5`, or `e2-e4`. [PGN compatibility](/compatibility/pgn/) lists each case and where scidtopgn differs from SCID.

| Function | Input | Returns |
|----------|-------|---------|
| [`parse_single_game`](/api/scidtopgn/fn.parse_single_game.html) | `&str` | The first game, or its error |
| [`parse_pgn`](/api/scidtopgn/fn.parse_pgn.html) | `&str` | Every game, or the first error |
| [`PgnParser::new`](/api/scidtopgn/struct.PgnParser.html#method.new) | `&str` | An iterator of each game or its error |
| [`PgnParser::from_bytes`](/api/scidtopgn/struct.PgnParser.html#method.from_bytes) | `&[u8]`, which needn't be UTF-8 | The same |
| [`PgnParser::from_reader`](/api/scidtopgn/struct.PgnParser.html#method.from_reader) | A reader, such as a file or stdin | The same, holding one game at a time in memory |

## Keep the games that parse

`PgnParser` is an iterator. A game that fails gives an error, and the parser goes on to the next game, so a program can keep the games that parse and report the others:

```rust
use scidtopgn::PgnParser;

fn main() {
    let pgn = "[Event \"A\"]\n\n1. e4 e5 *\n\n\
               [Event \"B\"]\n\n1. e4 Ke7 Ke2 *\n\n\
               [Event \"C\"]\n\n1. d4 d5 1-0\n";

    let mut games = Vec::new();
    for result in PgnParser::new(pgn) {
        match result {
            Ok(game) => games.push(game),
            Err(err) => eprintln!("skipped: {err}"),
        }
    }
    let events: Vec<_> = games.iter().map(|game| game.event.as_str()).collect();
    assert_eq!(events, ["A", "C"]);
}
```

The error of a failed game is [`Error::PgnGame`](/api/scidtopgn/enum.Error.html#variant.PgnGame), which gives its number in the input, counting from 1, the line it starts on, and why it failed. [`PgnParser::game_number`](/api/scidtopgn/struct.PgnParser.html#method.game_number) and [`game_line`](/api/scidtopgn/struct.PgnParser.html#method.game_line) give the same for the game last read, which names a game that parsed but fails later, such as one too large to store:

```rust
use scidtopgn::PgnParser;

fn main() -> Result<(), scidtopgn::Error> {
    let pgn = "[Event \"A\"]\n\n1. e4 Ke7 Ke2 *\n\n[Event \"B\"]\n\n1. d4 *\n";
    let mut parser = PgnParser::new(pgn);
    assert!(parser.next().unwrap().is_err());
    let game = parser.next().unwrap()?;
    assert_eq!(game.event, "B");
    assert_eq!((parser.game_number(), parser.game_line()), (2, 5));
    Ok(())
}
```

## Files and standard input

`from_reader` reads a block at a time, and holds the text of the game it is reading, not the games before it, so its memory doesn't grow with the number of games. It needn't be given a `BufReader`. The reader must be `Send`: pass `std::io::stdin()` rather than its lock. A read that fails yields `Error::Io` in place of the game being read, and then no more games.

```rust
use std::fs::File;
use scidtopgn::PgnParser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("games.pgn");
    std::fs::write(&path, "[Event \"A\"]\n\n1. e4 *\n\n[Event \"B\"]\n\n1. d4 *\n")?;

    let mut events = Vec::new();
    for result in PgnParser::from_reader(File::open(&path)?) {
        events.push(result?.event);
    }
    assert_eq!(events, ["A", "B"]);
    Ok(())
}
```

`from_reader` and `from_bytes` read text that isn't valid UTF-8, such as a Latin-1 file, as Windows-1252, and give each game with such bytes a `NotUtf8` warning. `new` takes a `&str`, which is always UTF-8.

## Warnings

A problem that doesn't stop a game from being read, such as castling after the king has moved and returned, or a result at the end of the moves that differs from the `Result` tag, is a [`PgnWarning`](/api/scidtopgn/struct.PgnWarning.html) in the game's [`warnings`](/api/scidtopgn/struct.Game.html#structfield.warnings). Each gives the game's number, the line, and a [`PgnWarningKind`](/api/scidtopgn/enum.PgnWarningKind.html):

```rust
use scidtopgn::{parse_single_game, GameResult, PgnWarningKind};

fn main() -> Result<(), scidtopgn::Error> {
    let game = parse_single_game("[Result \"1-0\"]\n\n1. e4 e5 0-1")?;
    assert_eq!(game.result, GameResult::Black);

    let warning = &game.warnings[0];
    assert_eq!(warning.line, 3);
    assert!(matches!(
        warning.kind,
        PgnWarningKind::ResultMismatch { tag: GameResult::White, moves: GameResult::Black }
    ));
    println!("{warning}");
    Ok(())
}
```

The command-line tool prints each warning, as `PGN game 1, line 3: ...`, and imports the game. The text that `Display` writes can change in any release, so match on the kind, not the text. [PGN compatibility](/compatibility/pgn/) lists the warnings and compares each case with SCID.

A game read from a database has no warnings.
