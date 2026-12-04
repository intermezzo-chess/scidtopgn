use crate::{index::Index, Database, Date, Error, Game, GameResult, NameType};

/// The path of the fixture `name`. Open it with `Database::open_read_only`:
/// on Windows, opening it for writing fails while another test copies it.
fn get_test_data_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/data")
        .join(name)
}

#[test]
fn test_open_one_database() {
    let path = get_test_data_path("one");
    let db = Database::open_read_only(&path).unwrap();

    assert_eq!(db.num_games(), 1);
}

#[test]
fn test_get_game_from_one() {
    let path = get_test_data_path("one");
    let mut db = Database::open_read_only(&path).unwrap();

    let game = db.get_game(0).unwrap();

    assert_eq!(game.white, "Hossain, Enam");
    assert_eq!(game.black, "Murshed, N");
    assert_eq!(game.event, "47th ch-Bangahbandhu 2022");
    assert_eq!(game.site, "Dhaka BAN");
    assert_eq!(game.round, "5.6");
    assert_eq!(game.result, GameResult::Draw);

    assert_eq!(game.date.year(), 2022);
    assert_eq!(game.date.month(), 12);
    assert_eq!(game.date.day(), 19);

    assert_eq!(game.white_elo, Some(2372));
    assert_eq!(game.black_elo, Some(2419));
}

#[test]
fn test_game_to_pgn() {
    let path = get_test_data_path("one");
    let mut db = Database::open_read_only(&path).unwrap();

    let game = db.get_game(0).unwrap();
    let pgn = game.to_pgn();

    assert!(pgn.contains("[Event \"47th ch-Bangahbandhu 2022\"]"));
    assert!(pgn.contains("[Site \"Dhaka BAN\"]"));
    assert!(pgn.contains("[White \"Hossain, Enam\"]"));
    assert!(pgn.contains("[Black \"Murshed, N\"]"));
    assert!(pgn.contains("[Result \"1/2-1/2\"]"));
    assert!(pgn.contains("[WhiteElo \"2372\"]"));
    assert!(pgn.contains("[BlackElo \"2419\"]"));

    assert!(pgn.contains("1. e4"));
}

#[test]
fn test_open_five_database() {
    let path = get_test_data_path("five");
    let db = Database::open_read_only(&path).unwrap();

    assert_eq!(db.num_games(), 5);
}

#[test]
fn test_iterate_five_games() {
    let path = get_test_data_path("five");
    let mut db = Database::open_read_only(&path).unwrap();

    let mut count = 0;
    for result in db.games() {
        let game = result.unwrap();
        assert!(!game.white.is_empty());
        assert!(!game.black.is_empty());
        count += 1;
    }

    assert_eq!(count, 5);
}

/// Copies `five` into `dir` and sets the logical delete flag on the `deleted`
/// games, leaving every record in place.
fn five_with_deleted(dir: &std::path::Path, deleted: &[u32]) -> std::path::PathBuf {
    let src = get_test_data_path("five");
    let dst = dir.join("five");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), dst.with_extension(ext)).unwrap();
    }

    let si4 = dst.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    for &n in deleted {
        index.get_entry_mut(n).unwrap().set_delete_flag(true);
    }
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();
    dst
}

fn all_pgn(db: &mut Database) -> Vec<String> {
    db.games().map(|game| game.unwrap().to_pgn()).collect()
}

/// The PGN of the games that aren't logically deleted, in order.
fn nondeleted_pgn(db: &mut Database) -> Vec<String> {
    let numbers: Vec<u32> = (0..db.num_games())
        .filter(|&n| db.get_entry(n).is_some_and(|e| !e.get_delete_flag()))
        .collect();
    numbers
        .into_iter()
        .map(|n| db.get_game(n).unwrap().to_pgn())
        .collect()
}

#[test]
fn test_all_record_api_includes_deleted_games() {
    let stored = all_pgn(&mut Database::open_read_only(get_test_data_path("five")).unwrap());
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::open(five_with_deleted(temp.path(), &[1, 3])).unwrap();

    let flags: Vec<_> = (0..5)
        .map(|n| db.get_entry(n).unwrap().get_delete_flag())
        .collect();
    assert_eq!(flags, [false, true, false, true, false]);

    assert_eq!(db.num_games(), 5, "num_games counts deleted games");
    assert_eq!(all_pgn(&mut db), stored, "games() yields deleted games");
    assert_eq!(db.get_game(3).unwrap().to_pgn(), stored[3]);

    assert_eq!(
        nondeleted_pgn(&mut db),
        [stored[0].clone(), stored[2].clone(), stored[4].clone()],
        "filtering keeps the other games in order"
    );
}

#[test]
fn test_all_deleted_database_reads_every_record() {
    let stored = all_pgn(&mut Database::open_read_only(get_test_data_path("five")).unwrap());
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::open(five_with_deleted(temp.path(), &[0, 1, 2, 3, 4])).unwrap();

    assert_eq!(db.num_games(), 5);
    assert_eq!(all_pgn(&mut db), stored);
    assert!(nondeleted_pgn(&mut db).is_empty());
}

#[test]
fn test_get_index_entry() {
    let path = get_test_data_path("one");
    let db = Database::open_read_only(&path).unwrap();

    let entry = db.get_entry(0).unwrap();

    assert!(entry.get_length() > 0);
    assert_eq!(entry.get_result(), GameResult::Draw);
}

#[test]
fn test_database_roundtrip() {
    let temp_dir = tempfile::TempDir::new().unwrap();
    let path = temp_dir.path().join("test_db");

    {
        let mut db = Database::create(&path).unwrap();

        let mut game = Game::new();
        game.white = "Player1, White".to_string();
        game.black = "Player2, Black".to_string();
        game.event = "Test Event".to_string();
        game.site = "Test Site".to_string();
        game.round = "1".to_string();
        game.date = Date::new(2024, 1, 15).unwrap();
        game.result = GameResult::White;
        game.white_elo = Some(2500);
        game.black_elo = Some(2400);

        db.add_game(&game).unwrap();
        db.flush().unwrap();
    }

    {
        let db = Database::open(&path).unwrap();
        assert_eq!(db.num_games(), 1);
    }

    {
        let mut db = Database::open(&path).unwrap();
        let game = db.get_game(0).unwrap();

        assert_eq!(game.white, "Player1, White");
        assert_eq!(game.black, "Player2, Black");
        assert_eq!(game.event, "Test Event");
        assert_eq!(game.site, "Test Site");
        assert_eq!(game.round, "1");
        assert_eq!(game.date.year(), 2024);
        assert_eq!(game.date.month(), 1);
        assert_eq!(game.date.day(), 15);
        assert_eq!(game.result, GameResult::White);
        assert_eq!(game.white_elo, Some(2500));
        assert_eq!(game.black_elo, Some(2400));
    }
}

#[test]
fn test_open_and_close_without_changes() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("five");
    let read = |ext: &str| std::fs::read(path.with_extension(ext)).unwrap();
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(
            get_test_data_path("five").with_extension(ext),
            path.with_extension(ext),
        )
        .unwrap();
    }
    let before: Vec<_> = ["si4", "sn4", "sg4"].map(read).into();

    let db = Database::open(&path).unwrap();
    assert_eq!(db.path(), path);
    assert_eq!(db.index().num_games(), 5);
    assert!(db.nfile().namebase().count(crate::NameType::Player) > 0);
    assert_eq!(db.gfile().file_size(), before[2].len() as u64);
    db.close().unwrap();

    // Nothing changed, so nothing is written.
    let after: Vec<_> = ["si4", "sn4", "sg4"].map(read).into();
    assert_eq!(after, before);
}

/// Asserts that the database at `path` opens with no games and no names.
fn assert_opens_empty(path: &std::path::Path) {
    let db = Database::open(path).unwrap();
    assert_eq!(db.num_games(), 0);
    for ntype in [
        NameType::Player,
        NameType::Event,
        NameType::Site,
        NameType::Round,
    ] {
        assert_eq!(db.nfile().namebase().count(ntype), 0, "{ntype:?}");
    }
}

#[test]
fn test_create_without_games_opens_empty() {
    let temp = tempfile::TempDir::new().unwrap();

    let closed = temp.path().join("closed");
    Database::create(&closed).unwrap().close().unwrap();
    assert_opens_empty(&closed);

    let flushed = temp.path().join("flushed");
    let mut db = Database::create(&flushed).unwrap();
    db.flush().unwrap();
    assert_opens_empty(&flushed);
    drop(db);

    let dropped = temp.path().join("dropped");
    drop(Database::create(&dropped).unwrap());
    assert_opens_empty(&dropped);
}

#[test]
fn test_create_replaces_every_file_of_an_existing_database() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("five");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(
            get_test_data_path("five").with_extension(ext),
            path.with_extension(ext),
        )
        .unwrap();
    }

    drop(Database::create(&path).unwrap());

    assert_opens_empty(&path);
}

/// The PGN of the first `count` games of `db`.
fn first_pgn(db: &mut Database, count: u32) -> Vec<String> {
    (0..count)
        .map(|n| db.get_game(n).unwrap().to_pgn())
        .collect()
}

#[test]
fn test_create_reads_back_games_from_written_blocks() {
    // Each record is about 60,000 bytes, so a block holds two.
    let games: Vec<Game> = (0..7)
        .map(|n| {
            let comment = format!("{n} {}", "x".repeat(60_000));
            crate::parse_single_game(&format!("[Event \"x\"]\n\n1. e4 {{{comment}}} *\n")).unwrap()
        })
        .collect();
    let expected: Vec<String> = games.iter().map(Game::to_pgn).collect();
    let temp = tempfile::TempDir::new().unwrap();

    let path = temp.path().join("read");
    let mut db = Database::create(&path).unwrap();
    for game in &games[..5] {
        db.add_game(game).unwrap();
    }
    let last_block = 2 * crate::gfile::GF_BLOCKSIZE as u32;
    assert_eq!(db.get_entry(4).unwrap().get_offset(), last_block);
    assert_eq!(first_pgn(&mut db, 5), expected[..5]);
    // Adds to the last block after reading the first.
    db.get_game(0).unwrap();
    db.add_game(&games[5]).unwrap();
    assert_eq!(first_pgn(&mut db, 6), expected[..6]);
    db.flush().unwrap();
    db.add_game(&games[6]).unwrap();
    assert_eq!(first_pgn(&mut db, 7), expected);
    db.close().unwrap();
    assert_eq!(first_pgn(&mut Database::open(&path).unwrap(), 7), expected);

    // Reading changes none of the bytes written.
    let unread = temp.path().join("unread");
    let mut db = Database::create(&unread).unwrap();
    for game in &games {
        db.add_game(game).unwrap();
    }
    db.close().unwrap();
    assert_eq!(database_bytes(&path), database_bytes(&unread));
}

#[test]
fn test_discard_leaves_the_files_as_they_were() {
    // Each record is about 60,000 bytes, so adding a few writes full blocks.
    let game = |n: u32| {
        let comment = format!("{n} {}", "x".repeat(60_000));
        crate::parse_single_game(&format!("[Event \"{n}\"]\n\n1. e4 {{{comment}}} *\n")).unwrap()
    };
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("discard");
    let mut db = Database::create(&path).unwrap();
    db.add_game(&game(0)).unwrap();
    db.close().unwrap();
    let before = database_bytes(&path);

    // Games added and replaced, then one too large to add.
    let mut db = Database::open(&path).unwrap();
    for n in 1..5 {
        db.add_game(&game(n)).unwrap();
    }
    db.update_game(0, &game(5)).unwrap();
    let too_large = game_with_record_length(131_072);
    assert!(matches!(
        db.add_game(&too_large),
        Err(Error::GameTooLarge { .. })
    ));
    let sg4 = path.with_extension("sg4");
    assert!(std::fs::metadata(&sg4).unwrap().len() > before[2].len() as u64);
    db.discard().unwrap();
    assert_eq!(database_bytes(&path), before);

    // Only the changes since the last flush are discarded.
    let mut db = Database::open(&path).unwrap();
    db.add_game(&game(6)).unwrap();
    db.flush().unwrap();
    let flushed = database_bytes(&path);
    db.add_game(&game(7)).unwrap();
    db.discard().unwrap();
    assert_eq!(database_bytes(&path), flushed);
    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.num_games(), 2);
    assert_eq!(db.get_game(1).unwrap().event, "6");

    // A database opened read-only is left alone.
    Database::open_read_only(&path).unwrap().discard().unwrap();
    assert_eq!(database_bytes(&path), flushed);
}

/// `game` written to a new database and read back.
fn scid_round_trip(game: &Game) -> Game {
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("round_trip");
    let mut db = Database::create(&path).unwrap();
    db.add_game(game).unwrap();
    db.close().unwrap();
    Database::open(&path).unwrap().get_game(0).unwrap()
}

/// The movetext `pgn` exports, after its tags.
fn movetext(pgn: &str) -> &str {
    pgn.split_once("\n\n").unwrap().1
}

#[test]
fn test_games_without_moves_round_trip() {
    let fen = "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w - - 0 1\"]\n";
    for (tags, moves, result, exported) in [
        ("", "*", "*", "*\n"),
        ("", "{only a comment} 1-0", "1-0", "{only a comment}\n1-0\n"),
        (fen, "1/2-1/2", "1/2-1/2", "1/2-1/2\n"),
    ] {
        let pgn = format!("[Event \"x\"]\n[Result \"{result}\"]\n{tags}\n{moves}\n");
        let game = crate::parse_single_game(&pgn).unwrap();
        assert!(game.warnings.is_empty(), "{pgn}");
        let pgn = scid_round_trip(&game).to_pgn();
        assert!(pgn.contains(&format!("[Result \"{result}\"]\n")), "{pgn}");
        assert!(pgn.contains(tags), "{pgn}");
        assert_eq!(movetext(&pgn), exported, "{pgn}");

        let reread = crate::parse_single_game(&pgn).unwrap();
        assert_eq!(scid_round_trip(&reread).to_pgn(), pgn);
    }
}

/// The comments of `game`'s nodes, in order, without the empty ones.
fn comments(game: &Game) -> Vec<String> {
    game.moves
        .iter()
        .filter_map(|node| node.comment.clone())
        .collect()
}

#[test]
fn test_comment_text_round_trips() {
    // Comments with one space between words read the same in SCID.
    let pgn = "[Event \"x\"]\n\n1. e4 {é 漢字 😀 \" \\ [ ] ( ) ; $1} e5 \
               (1... c5 {变化 \"q\" \\ [x] (y) ; $2}) 2. Nf3 {ends with \\} *\n";
    let expected = [
        "é 漢字 😀 \" \\ [ ] ( ) ; $1",
        "变化 \"q\" \\ [x] (y) ; $2",
        "ends with \\",
    ];
    let game = crate::parse_single_game(pgn).unwrap();
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);
    assert_eq!(comments(&game), expected, "after PGN import");

    let reread = scid_round_trip(&game);
    assert_eq!(comments(&reread), expected, "after a SCID round trip");
    let exported = reread.to_pgn();
    let reimported = crate::parse_single_game(&exported).unwrap();
    assert_eq!(comments(&reimported), expected, "after PGN to SCID to PGN");
    assert_eq!(reimported.moves.len(), game.moves.len());
}

/// The SAN and NAGs of each of `game`'s moves, in order.
fn moves_and_nags(game: &Game) -> Vec<(String, Vec<u8>)> {
    game.moves
        .iter()
        .filter(|node| node.move_data.is_some())
        .map(|node| (node.san.clone(), node.nags.clone()))
        .collect()
}

#[test]
fn test_comments_with_braces_from_a_record_export_with_parentheses() {
    // `S` before the game's first move, `A` after a White move, `B` after a
    // Black move, `V` before a variation's first move, `C` and `D` in it.
    let pgn = "[Event \"x\"]\n[Result \"1-0\"]\n\n\
               {S} 1. e4 $1 {A} e5 {B} ({V} 1... c5 {C} 2. Nf3 $2 {D}) 2. Nf3 {E} 1-0\n";
    let texts = [
        ("S", "} 1-0 {"),
        ("A", "}start"),
        ("B", "end}"),
        ("V", "}"),
        ("C", "a}}b"),
        ("D", "{x} {y}"),
        ("E", "x { open"),
    ];
    let mut game = crate::parse_single_game(pgn).unwrap();
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);
    for node in &mut game.moves {
        if let Some(ref mut comment) = node.comment {
            let (_, text) = texts.iter().find(|(name, _)| name == comment).unwrap();
            *comment = text.to_string();
        }
    }

    // The database keeps the braces.
    let stored = scid_round_trip(&game);
    let with_braces: Vec<&str> = texts.iter().map(|(_, text)| *text).collect();
    assert_eq!(comments(&stored), with_braces);

    let exported = stored.to_pgn();
    assert_eq!(
        movetext(&exported),
        "{) 1-0 (} 1. e4 ! {)start} 1... e5 {end)} ({)} 1... c5 {a))b}\n\
         2. Nf3 ? {(x) (y)}) 2. Nf3 {x ( open}\n\
         1-0\n"
    );

    let reimported = crate::parse_single_game(&exported).unwrap();
    assert!(reimported.warnings.is_empty(), "{:?}", reimported.warnings);
    let replaced: Vec<String> = with_braces
        .iter()
        .map(|text| text.replace('{', "(").replace('}', ")"))
        .collect();
    assert_eq!(comments(&reimported), replaced);
    assert_eq!(moves_and_nags(&reimported), moves_and_nags(&game));
    assert_eq!(reimported.result, GameResult::White);
    assert_eq!(reimported.to_pgn(), exported);
}

/// Each of `game`'s tags, as its name and value.
fn tag_list(game: &Game) -> Vec<(String, String)> {
    game.tags
        .iter()
        .map(|tag| (tag.name.clone(), tag.value.clone()))
        .collect()
}

/// `AB` with `c` at its start, in its middle, and at its end.
fn around(c: char) -> [String; 3] {
    [format!("{c}AB"), format!("A{c}B"), format!("AB{c}")]
}

/// The only game in `pgn`, which must read without warnings.
fn only_game(pgn: &str) -> Game {
    let games: Vec<_> = crate::PgnParser::new(pgn).collect();
    assert_eq!(games.len(), 1, "{pgn:?}");
    let game = games.into_iter().next().unwrap().unwrap();
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);
    game
}

#[test]
fn test_tag_values_with_control_characters_import_again() {
    // Issue #153: a value with a line feed ran over two lines, which lost
    // the tags before the next tag line, or the whole game if it was the
    // last tag. Each line feed is exported as a space, and other control
    // characters as they are (#142).
    let controls = ('\0'..='\u{1f}')
        .chain(['\u{7f}'])
        .chain('\u{80}'..='\u{9f}');
    for c in controls {
        for value in around(c) {
            let mut game = crate::parse_single_game("[Result \"1-0\"]\n\n1. e4 e5 1-0\n").unwrap();
            game.white = value.clone();
            game.black = value.clone();
            game.event = value.clone();
            game.site = value.clone();
            game.round = value.clone();
            // An ordinary tag, and the game's last tag.
            game.add_tag("Annotator", &value);
            game.add_tag("Remark", &value);

            // The database keeps the value.
            let stored = scid_round_trip(&game);
            for name in [&stored.white, &stored.black, &stored.event] {
                assert_eq!(name, &value);
            }
            assert_eq!((&stored.site, &stored.round), (&value, &value));
            assert_eq!(tag_list(&stored), tag_list(&game));

            let exported = stored.to_pgn();
            let written = value.replace('\n', " ");
            assert!(
                exported.contains(&format!("[Event \"{written}\"]\n")),
                "{exported:?}"
            );
            assert_eq!(stored.white, value, "export doesn't change the game");

            let reimported = only_game(&exported);
            // Import tidies player names, as SCID does.
            let player = written
                .trim_start_matches(' ')
                .trim_end_matches([' ', '\t']);
            assert_eq!(
                (reimported.white.as_str(), reimported.black.as_str()),
                (player, player)
            );
            assert_eq!(reimported.event, written);
            assert_eq!(reimported.site, written);
            assert_eq!(reimported.round, written);
            assert_eq!(
                tag_list(&reimported),
                [
                    ("Annotator".to_string(), written.clone()),
                    ("Remark".to_string(), written.clone()),
                ]
            );
            assert_eq!(moves_and_nags(&reimported), moves_and_nags(&game));
            assert_eq!(reimported.result, GameResult::White);
        }
    }
}

#[test]
fn test_tag_names_that_would_end_early_export_with_underscores() {
    // Issue #153: a tag name ends at whitespace or `]`, so a name with one
    // lost the whole game when its export was read back.
    let replaced = [
        ' ', '\t', '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{a0}', '\u{2028}', '\u{3000}', ']',
    ];
    let kept = [
        '"', '[', '\\', '{', '}', ';', '%', '\0', '\u{1}', '\u{7f}', 'é',
    ];
    for c in replaced.into_iter().chain(kept) {
        let written = if replaced.contains(&c) { '_' } else { c };
        for (name, expected) in around(c).into_iter().zip(around(written)) {
            let mut game = crate::parse_single_game("[Result \"1-0\"]\n\n1. e4 e5 1-0\n").unwrap();
            // A tag between others, and the game's last tag.
            game.add_tag(&name.to_lowercase(), "middle");
            game.add_tag(&name, "last");

            let stored = scid_round_trip(&game);
            assert_eq!(tag_list(&stored), tag_list(&game));

            let exported = stored.to_pgn();
            assert!(
                exported.contains(&format!("[{expected} \"last\"]\n")),
                "{exported:?}"
            );
            assert_eq!(
                tag_list(&stored),
                tag_list(&game),
                "export doesn't change the game"
            );

            let reimported = only_game(&exported);
            assert_eq!(
                tag_list(&reimported),
                [
                    (expected.to_lowercase(), "middle".to_string()),
                    (expected, "last".to_string()),
                ]
            );
            assert_eq!(moves_and_nags(&reimported), moves_and_nags(&game));
            assert_eq!(reimported.result, GameResult::White);
        }
    }
}

#[test]
fn test_an_empty_tag_name_exports_as_an_underscore() {
    let mut game = crate::parse_single_game("[Result \"1-0\"]\n\n1. e4 1-0\n").unwrap();
    game.add_tag("", "v");
    let exported = game.to_pgn();
    assert!(exported.contains("[_ \"v\"]\n"), "{exported:?}");
    assert_eq!(tag_list(&game), [(String::new(), "v".to_string())]);
    let reimported = only_game(&exported);
    assert_eq!(tag_list(&reimported), [("_".to_string(), "v".to_string())]);
    assert_eq!(reimported.result, GameResult::White);
}

#[test]
fn test_comments_keep_their_whitespace_in_the_database() {
    let mut game = crate::parse_single_game("[Event \"x\"]\n\n1. e4 e5 *\n").unwrap();
    let multi_line = "line one\nline two\n\n  indented\ttab ";
    game.moves[1].comment = Some(multi_line.to_string());

    let reread = scid_round_trip(&game);
    assert_eq!(comments(&reread), [multi_line]);
}

/// The SAN and comment of each of `game`'s moves that has a comment.
fn move_comments(game: &Game) -> Vec<(String, String)> {
    game.moves
        .iter()
        .filter_map(|node| Some((node.san.clone(), node.comment.clone()?)))
        .collect()
}

#[test]
fn test_long_comment_round_trips() {
    let long = "x".repeat(60_000);
    for (movetext, san) in [
        (format!("1. e4 {{{long}}} e5 *"), "e4"),
        (format!("1. e4 e5 (1... c5 {{{long}}}) *"), "c5"),
    ] {
        let expected = [(san.to_string(), long.clone())];
        let pgn = format!("[Event \"x\"]\n\n{movetext}\n");
        let game = crate::parse_single_game(&pgn).unwrap();
        assert_eq!(move_comments(&game), expected, "{san}: after PGN import");

        let reread = scid_round_trip(&game);
        assert_eq!(
            move_comments(&reread),
            expected,
            "{san}: after a SCID round trip"
        );
        let reimported = crate::parse_single_game(&reread.to_pgn()).unwrap();
        assert_eq!(
            move_comments(&reimported),
            expected,
            "{san}: after PGN to SCID to PGN"
        );
        assert_eq!(reimported.moves.len(), game.moves.len(), "{san}");
    }
}

/// A game whose SCID record is `length` bytes long.
fn game_with_record_length(length: usize) -> Game {
    let game = |comment: usize| {
        let comment = "x".repeat(comment);
        crate::parse_single_game(&format!("[Event \"x\"]\n\n1. e4 {{{comment}}} *\n")).unwrap()
    };
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::create(temp.path().join("measure")).unwrap();
    db.add_game(&game(1)).unwrap();
    let rest = db.get_entry(0).unwrap().get_length() as usize - 1;
    game(length - rest)
}

#[test]
fn test_records_up_to_the_longest_the_index_can_record_round_trip() {
    for length in [65_535, 65_536, 131_071] {
        let game = game_with_record_length(length);
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("long");
        let mut db = Database::create(&path).unwrap();
        db.add_game(&game).unwrap();
        db.close().unwrap();

        let mut db = Database::open(&path).unwrap();
        assert_eq!(db.get_entry(0).unwrap().get_length() as usize, length);
        let reread = db.get_game(0).unwrap();
        assert_eq!(reread.to_pgn(), game.to_pgn(), "{length}");
    }

    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::create(temp.path().join("too_long")).unwrap();
    assert!(matches!(
        db.add_game(&game_with_record_length(131_072)),
        Err(crate::Error::GameTooLarge {
            length: 131_072,
            max: 131_071
        })
    ));
}

#[test]
fn test_a_comment_with_a_tag_line_stays_in_its_game() {
    let pgn = "[Event \"a\"]\n\n1. e4 {note\n\n[Event \"b\"]\n} e5 *\n";
    let games: Vec<_> = crate::PgnParser::new(pgn).collect();
    assert_eq!(games.len(), 1);
    let game = games[0].as_ref().unwrap();
    assert_eq!(game.event, "a");
    assert_eq!(game.moves.len(), 3);
    assert!(comments(game)[0].contains("[Event \"b\"]"));
}

#[test]
fn test_many_nags_round_trip() {
    // 300 half-moves, each with 1 to 7 NAGs, at most what SCID keeps on
    // one move.
    let nags = |ply: usize| -> Vec<u8> {
        (0..=ply % 7)
            .map(|k| ((ply * 7 + k) % 255 + 1) as u8)
            .collect()
    };
    let mut movetext = String::new();
    for (ply, san) in ["Nf3", "Nf6", "Ng1", "Ng8"].repeat(75).iter().enumerate() {
        movetext.push_str(san);
        for nag in nags(ply) {
            movetext.push_str(&format!(" ${nag}"));
        }
        movetext.push(' ');
    }
    let pgn = format!("[Event \"x\"]\n\n{movetext}*\n");
    let game = crate::parse_single_game(&pgn).unwrap();
    assert_eq!(game.num_half_moves, 300);

    let main_line_nags = |game: &Game| -> Vec<Vec<u8>> {
        game.moves[1..]
            .iter()
            .map(|node| node.nags.clone())
            .collect()
    };
    let expected: Vec<_> = (0..300).map(nags).collect();
    assert_eq!(main_line_nags(&game), expected, "after PGN import");

    let reread = scid_round_trip(&game);
    assert_eq!(main_line_nags(&reread), expected, "after a SCID round trip");
    let reimported = crate::parse_single_game(&reread.to_pgn()).unwrap();
    assert_eq!(
        main_line_nags(&reimported),
        expected,
        "after PGN to SCID to PGN"
    );
}

#[test]
fn test_a_move_with_more_than_7_nags_round_trips_as_scid_reads_it() {
    // The reproduction in #57: SCID keeps the first 7 NAGs.
    let pgn = "[Event \"x\"]\n\n1. e4 $1 $2 $3 $4 $5 $6 $7 $8 $9 $10 *\n";
    let game = crate::parse_single_game(pgn).unwrap();
    assert_eq!(game.warnings.len(), 3);
    let exported = scid_round_trip(&game).to_pgn();
    assert_eq!(movetext(&exported), "1. e4 ! ? !! ?? !? ?! $7\n*\n");
}

#[test]
fn test_nags_set_directly_are_stored_as_scid_holds_them() {
    // NAGs set directly on a move can be more than 7, or 0. The game is
    // stored and exported with the first 7 that aren't 0, the NAGs SCID
    // holds, and the index counts only those, as SCID's encoder does.
    let mut game = crate::parse_single_game("[Event \"x\"]\n\n1. e4 e5 *\n").unwrap();
    game.moves[1].nags = vec![0, 1, 2, 0, 3, 4, 5, 6, 7, 8, 9];
    let kept = [1, 2, 3, 4, 5, 6, 7];
    let exported = "1. e4 ! ? !! ?? !? ?! $7 e5\n*\n";
    assert_eq!(movetext(&game.to_pgn()), exported);

    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("nags");
    let mut db = Database::create(&path).unwrap();
    db.add_game(&game).unwrap();
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.get_entry(0).unwrap().get_nag_count(), 7);
    let stored = db.get_game(0).unwrap();
    assert_eq!(stored.moves[1].nags, kept);
    assert_eq!(movetext(&stored.to_pgn()), exported);
}

/// The record of game `game_num` in the database at `path`.
fn record(path: &std::path::Path, game_num: u32) -> Vec<u8> {
    let db = Database::open(path).unwrap();
    let entry = db.get_entry(game_num).unwrap();
    let start = entry.get_offset() as usize;
    let sg4 = std::fs::read(path.with_extension("sg4")).unwrap();
    sg4[start..start + entry.get_length() as usize].to_vec()
}

#[test]
fn test_tags_are_encoded_like_scid() {
    // SCID stores its ten common tags as 241 to 250, and other tags by
    // name, matching case.
    const COMMON: [&str; 10] = [
        "WhiteCountry",
        "BlackCountry",
        "Annotator",
        "PlyCount",
        "EventDate",
        "Opening",
        "Variation",
        "Setup",
        "Source",
        "SetUp",
    ];
    let mut game = Game::new();
    let mut expected = Vec::new();
    for (code, name) in (241..).zip(COMMON) {
        game.add_tag(name, "v");
        expected.extend([code, 1, b'v']);
    }
    game.add_tag("setup", "ab");
    expected.push(5);
    expected.extend(b"setup");
    expected.push(2);
    expected.extend(b"ab");
    expected.push(0);

    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("tags");
    let mut db = Database::create(&path).unwrap();
    db.add_game(&game).unwrap();
    db.close().unwrap();

    assert!(record(&path, 0).starts_with(&expected));
    let read = Database::open(&path).unwrap().get_game(0).unwrap();
    let tags = |game: &Game| -> Vec<(String, String)> {
        game.tags
            .iter()
            .map(|tag| (tag.name.clone(), tag.value.clone()))
            .collect()
    };
    assert_eq!(tags(&read), tags(&game));
}

#[test]
fn test_event_date_is_stored_only_in_the_index() {
    // The index holds an event date within 3 years of the game's year.
    // SCID drops any other, and stores none in the record.
    for (date, event_date, kept) in [
        ("2022.06.01", "2022.05.20", true),
        ("2022.06.01", "2019.05.20", true),
        ("2022.06.01", "2025.05.20", true),
        ("2022.06.01", "2022.??.??", true),
        ("2022.06.01", "2018.12.31", false),
        ("2022.06.01", "2026.01.01", false),
        ("2022.06.01", "????.??.??", false),
        ("????.??.??", "2022.05.20", false),
    ] {
        let pgn = format!("[Date \"{date}\"]\n[EventDate \"{event_date}\"]\n\n1. e4 *\n");
        let game = crate::parse_single_game(&pgn).unwrap();
        let expected = kept.then(|| Date::from_string(event_date));

        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("event_date");
        let mut db = Database::create(&path).unwrap();
        db.add_game(&game).unwrap();
        db.add_game(&Game::new()).unwrap();
        db.update_game(1, &game).unwrap();
        db.close().unwrap();

        let mut db = Database::open(&path).unwrap();
        for game_num in [0, 1] {
            assert_eq!(record(&path, game_num)[0], 0, "{event_date}: no tags");
            let read = db.get_game(game_num).unwrap();
            assert_eq!(read.event_date, expected, "{date} {event_date}");
            assert_eq!(
                read.to_pgn().contains("[EventDate "),
                kept,
                "{date} {event_date}"
            );
        }
    }
}

#[test]
fn test_dates_with_unknown_parts_round_trip_through_a_database() {
    // The issue's reproduction: import a game, then export it. Every
    // combination of known and unknown parts of the game's date survives,
    // written as SCID writes it. An event date survives too, for the
    // combinations the index can store: its year must be known, within 3
    // years of the game's year. An event date with an unknown year isn't
    // stored, as in SCID.
    for text in [
        "????.??.??",
        "????.??.06",
        "????.05.??",
        "????.05.06",
        "2020.??.??",
        "2020.??.06",
        "2020.05.??",
        "2020.05.06",
    ] {
        let pgn = format!(
            "[Event \"E\"]\n[Date \"{text}\"]\n[White \"W\"]\n[Black \"B\"]\n[Result \"*\"]\n\n1. e4 *\n"
        );
        let game = crate::parse_single_game(&pgn).unwrap();

        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("date_unknown_parts");
        let mut db = Database::create(&path).unwrap();
        db.add_game(&game).unwrap();
        db.close().unwrap();

        let mut db = Database::open(&path).unwrap();
        let read = db.get_game(0).unwrap();
        assert_eq!(read.date, Date::from_string(text), "{text}");
        let exported = read.to_pgn();
        assert!(
            exported.contains(&format!("[Date \"{text}\"]")),
            "{text}: exported as {exported}"
        );
        let reimported = crate::parse_single_game(&exported).unwrap();
        assert_eq!(reimported.date, game.date, "{text}");
    }

    for event_date in ["2020.??.??", "2020.??.06", "2020.05.??", "2020.05.06"] {
        let pgn = format!(
            "[Event \"E\"]\n[Date \"2020.05.06\"]\n[White \"W\"]\n[Black \"B\"]\n[Result \"*\"]\n[EventDate \"{event_date}\"]\n\n1. e4 *\n"
        );
        let game = crate::parse_single_game(&pgn).unwrap();

        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("event_date_unknown_parts");
        let mut db = Database::create(&path).unwrap();
        db.add_game(&game).unwrap();
        db.close().unwrap();

        let mut db = Database::open(&path).unwrap();
        let read = db.get_game(0).unwrap();
        assert_eq!(
            read.event_date,
            Some(Date::from_string(event_date)),
            "{event_date}"
        );
        let exported = read.to_pgn();
        assert!(
            exported.contains(&format!("[EventDate \"{event_date}\"]")),
            "{event_date}: exported as {exported}"
        );
        let reimported = crate::parse_single_game(&exported).unwrap();
        assert_eq!(reimported.event_date, game.event_date, "{event_date}");
    }
}

#[test]
fn test_reads_the_event_date_from_earlier_records() {
    // Earlier versions also stored the event date in the record, as 255
    // and three bytes, where it is the only copy of one the index can't
    // hold. Replace a 3-byte tag and a 3-byte value with one.
    let game =
        crate::parse_single_game("[Date \"2022.06.01\"]\n[Foo \"abc\"]\n\n1. e4 *\n").unwrap();
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("earlier");
    let mut db = Database::create(&path).unwrap();
    db.add_game(&game).unwrap();
    db.close().unwrap();

    let sg4_path = path.with_extension("sg4");
    let mut sg4 = std::fs::read(&sg4_path).unwrap();
    let start = Database::open(&path)
        .unwrap()
        .get_entry(0)
        .unwrap()
        .get_offset() as usize;
    let event_date = Date::new(2030, 5, 20).unwrap();
    let [_, high, mid, low] = event_date.raw().to_be_bytes();
    assert_eq!(&sg4[start..start + 8], b"\x03Foo\x03abc");
    sg4[start..start + 8].copy_from_slice(&[255, high, mid, low, 1, b'x', 1, b'y']);
    std::fs::write(&sg4_path, sg4).unwrap();

    let read = Database::open(&path).unwrap().get_game(0).unwrap();
    assert_eq!(read.event_date, Some(event_date));
    assert_eq!(read.find_tag("x").map(String::as_str), Some("y"));
    assert!(read.to_pgn().contains("[EventDate \"2030.05.20\"]\n"));
}

/// The bytes of the files of the database at `path`.
fn database_bytes(path: &std::path::Path) -> Vec<Vec<u8>> {
    ["si4", "sn4", "sg4"]
        .map(|ext| std::fs::read(path.with_extension(ext)).unwrap())
        .into()
}

/// Every name of every kind, with its ID and frequency.
fn all_names(db: &Database) -> Vec<Vec<(u32, String, u32)>> {
    let nb = db.nfile().namebase();
    [
        NameType::Player,
        NameType::Event,
        NameType::Site,
        NameType::Round,
    ]
    .map(|ntype| nb.get_all_names(ntype))
    .into()
}

/// The frequency of `name`, which must be in the name file.
fn frequency(db: &Database, ntype: NameType, name: &str) -> u32 {
    let nb = db.nfile().namebase();
    nb.get_frequency(ntype, nb.find_name(ntype, name).unwrap())
}

/// The name frequencies of `game`'s White, Black, event, site, and round.
fn name_frequencies(db: &Database, game: &Game) -> [u32; 5] {
    [
        frequency(db, NameType::Player, &game.white),
        frequency(db, NameType::Player, &game.black),
        frequency(db, NameType::Event, &game.event),
        frequency(db, NameType::Site, &game.site),
        frequency(db, NameType::Round, &game.round),
    ]
}

/// The bytes of game `n`'s index entry.
fn entry_bytes(db: &Database, n: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    db.get_entry(n).unwrap().write(&mut bytes).unwrap();
    bytes
}

fn delete_flags(db: &Database) -> Vec<bool> {
    (0..db.num_games())
        .map(|n| db.get_entry(n).unwrap().get_delete_flag())
        .collect()
}

const NEW_GAME: &str = "[Event \"Rapid\"]\n[Site \"Oslo\"]\n[Date \"2024.05.01\"]\n\
    [Round \"7\"]\n[White \"Kasparov, Garry\"]\n[Black \"Karpov, Anatoly\"]\n\
    [Result \"1-0\"]\n[WhiteElo \"2800\"]\n[ECO \"A10\"]\n\n1. c4 e5 1-0\n";

#[test]
fn test_delete_and_undelete_game() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    let stored = all_pgn(&mut db);
    let names = all_names(&db);

    db.delete_game(1).unwrap();
    db.delete_game(3).unwrap();
    assert_eq!(delete_flags(&db), [false, true, false, true, false]);
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(delete_flags(&db), [false, true, false, true, false]);
    assert_eq!(db.num_games(), 5);
    assert_eq!(all_pgn(&mut db), stored, "records and numbers are kept");
    assert_eq!(all_names(&db), names, "name frequencies don't change");

    db.undelete_game(1).unwrap();
    db.close().unwrap();
    let db = Database::open(&path).unwrap();
    assert_eq!(delete_flags(&db), [false, false, false, true, false]);
}

/// Copies `five`, with the games in `deleted` logically deleted, beside a
/// tree cache file. Returns the database's path and the cache's.
fn five_with_tree_cache(
    dir: &std::path::Path,
    deleted: &[u32],
) -> (std::path::PathBuf, std::path::PathBuf) {
    let path = five_with_deleted(dir, deleted);
    let stc = path.with_extension("stc");
    std::fs::write(&stc, "cache").unwrap();
    (path, stc)
}

#[test]
fn test_writing_an_updated_game_deletes_the_tree_cache() {
    let writes: [fn(&mut Database) -> crate::Result<()>; 3] = [
        Database::flush,
        Database::compact_names,
        Database::compact_games,
    ];
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    for write in writes {
        let temp = tempfile::TempDir::new().unwrap();
        let (path, stc) = five_with_tree_cache(temp.path(), &[]);

        let mut db = Database::open(&path).unwrap();
        db.update_game(0, &game).unwrap();
        assert!(stc.exists(), "the change isn't written yet");
        write(&mut db).unwrap();
        assert!(!stc.exists());
    }

    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &game).unwrap();
    db.close().unwrap();
    assert!(!stc.exists());
}

#[test]
fn test_writing_an_update_without_a_tree_cache_succeeds() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.get_game(0).unwrap().white, "Kasparov, Garry");
}

#[test]
fn test_updating_a_deleted_or_added_game_deletes_the_tree_cache() {
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[0]);
    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &game).unwrap();
    db.close().unwrap();
    assert!(!stc.exists());

    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    let added = db.add_game(&game).unwrap();
    db.update_game(added, &game).unwrap();
    db.close().unwrap();
    assert!(!stc.exists());
}

#[test]
fn test_other_changes_keep_the_tree_cache() {
    let changes: [fn(&mut Database); 4] = [
        |db| {
            db.add_game(&crate::parse_single_game(NEW_GAME).unwrap())
                .unwrap();
        },
        |db| {
            let mut source = Database::open_read_only(get_test_data_path("one")).unwrap();
            db.copy_game(&mut source, 0).unwrap();
        },
        |db| db.delete_game(0).unwrap(),
        |db| db.undelete_game(1).unwrap(),
    ];
    for change in changes {
        let temp = tempfile::TempDir::new().unwrap();
        let (path, stc) = five_with_tree_cache(temp.path(), &[1]);
        let mut db = Database::open(&path).unwrap();
        change(&mut db);
        db.close().unwrap();
        assert_eq!(std::fs::read(&stc).unwrap(), b"cache");
    }
}

#[test]
fn test_an_update_not_written_keeps_the_tree_cache() {
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);

    let mut db = Database::open(&path).unwrap();
    assert!(matches!(
        db.update_game(5, &game),
        Err(Error::GameNotFound { .. })
    ));
    db.delete_game(0).unwrap();
    db.flush().unwrap();
    assert!(stc.exists(), "the update failed");

    db.update_game(0, &game).unwrap();
    db.discard().unwrap();
    assert!(stc.exists(), "the update was discarded");

    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &game).unwrap();
    drop(db);
    assert!(stc.exists(), "the update was dropped");

    let mut db = Database::open_read_only(&path).unwrap();
    assert!(matches!(db.update_game(0, &game), Err(Error::ReadOnly)));
    db.close().unwrap();
    assert!(stc.exists(), "the update was refused");
}

#[test]
fn test_later_writes_keep_a_rebuilt_tree_cache() {
    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);
    let game = crate::parse_single_game(NEW_GAME).unwrap();

    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &game).unwrap();
    db.flush().unwrap();
    assert!(!stc.exists());

    std::fs::write(&stc, "rebuilt").unwrap();
    db.add_game(&game).unwrap();
    db.flush().unwrap();
    db.delete_game(0).unwrap();
    db.close().unwrap();
    assert_eq!(std::fs::read(&stc).unwrap(), b"rebuilt");
}

#[test]
fn test_a_tree_cache_that_cant_be_deleted_leaves_the_update_unwritten() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let stc = path.with_extension("stc");
    std::fs::create_dir(&stc).unwrap();
    let indexes = ["si4", "sn4"].map(|ext| std::fs::read(path.with_extension(ext)).unwrap());

    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    let err = db.flush().unwrap_err();
    assert!(matches!(err, Error::Io(_)), "{err:?}");
    assert!(stc.is_dir());
    assert_eq!(
        ["si4", "sn4"].map(|ext| std::fs::read(path.with_extension(ext)).unwrap()),
        indexes
    );

    // The change is kept for another try.
    std::fs::remove_dir(&stc).unwrap();
    db.close().unwrap();
    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.get_game(0).unwrap().white, "Kasparov, Garry");
}

#[test]
fn test_files_that_cant_be_replaced_leave_the_tree_cache_deleted() {
    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);
    let sn4_before = std::fs::read(path.with_extension("sn4")).unwrap();
    // Without an index file to take the permissions of, replacing it fails.
    let si4 = path.with_extension("si4");
    let aside = temp.path().join("aside");

    let mut db = Database::open(&path).unwrap();
    db.update_game(0, &crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    std::fs::rename(&si4, &aside).unwrap();
    assert!(matches!(db.flush(), Err(Error::Io(_))));
    assert!(!stc.exists());
    assert_eq!(
        std::fs::read(path.with_extension("sn4")).unwrap(),
        sn4_before
    );

    std::fs::rename(&aside, &si4).unwrap();
    db.close().unwrap();
    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.get_game(0).unwrap().white, "Kasparov, Garry");
}

#[test]
fn test_create_deletes_the_tree_cache() {
    let temp = tempfile::TempDir::new().unwrap();
    let (path, stc) = five_with_tree_cache(temp.path(), &[]);

    let db = Database::create(&path).unwrap();
    assert!(!stc.exists());
    assert_eq!(db.num_games(), 0);
}

#[test]
fn test_create_refuses_a_tree_cache_it_cant_delete() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let stc = path.with_extension("stc");
    std::fs::create_dir(&stc).unwrap();

    let err = Database::create(&path).map(drop).unwrap_err();
    assert!(matches!(err, Error::Io(_)), "{err:?}");
    assert_eq!(Database::open(&path).unwrap().num_games(), 5);
}

#[test]
fn test_create_under_a_file_names_the_index_file() {
    let temp = tempfile::TempDir::new().unwrap();
    let file = temp.path().join("file");
    std::fs::write(&file, "").unwrap();

    let err = Database::create(file.join("db")).map(drop).unwrap_err();
    assert!(matches!(err, Error::File { .. }), "{err:?}");
}

/// `create` truncates the files of an existing database in place, so they
/// keep their permissions.
#[cfg(unix)]
#[test]
fn test_create_keeps_the_files_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let modes = [("si4", 0o600), ("sn4", 0o640), ("sg4", 0o604)];
    for (ext, mode) in modes {
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path.with_extension(ext), permissions).unwrap();
    }

    drop(Database::create(&path).unwrap());

    for (ext, mode) in modes {
        let permissions = std::fs::metadata(path.with_extension(ext))
            .unwrap()
            .permissions();
        assert_eq!(permissions.mode() & 0o777, mode, "{ext}");
    }
    assert_opens_empty(&path);
}

#[test]
fn test_create_refuses_a_read_only_index_file() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let si4 = path.with_extension("si4");
    let _read_only = ReadOnlyFiles::with_extensions(&path, &["si4"]);
    // Root can write to a read-only file.
    if std::fs::OpenOptions::new().write(true).open(&si4).is_ok() {
        return;
    }

    let err = Database::create(&path).map(drop).unwrap_err();
    assert!(
        matches!(
            err,
            Error::File {
                file: crate::DatabaseFile::Index,
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(Database::open_read_only(&path).unwrap().num_games(), 5);
}

/// The raw index entries of the database at `path`.
fn raw_entries(path: &std::path::Path) -> Vec<Vec<u8>> {
    let si4 = std::fs::read(path.with_extension("si4")).unwrap();
    si4[crate::index::INDEX_HEADER_SIZE..]
        .chunks(crate::index::INDEX_ENTRY_SIZE)
        .map(<[u8]>::to_vec)
        .collect()
}

/// Copies `derived`, which SCID wrote, into a new directory, opens it once
/// for each of `changes`, closes it, and checks that every entry but those in
/// `changed` keeps SCID's bytes.
fn assert_keeps_scids_entries(changed: &[usize], changes: &[&dyn Fn(&mut Database)]) {
    let src = get_test_data_path("derived");
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("derived");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), path.with_extension(ext)).unwrap();
    }
    for change in changes {
        let mut db = Database::open(&path).unwrap();
        change(&mut db);
        db.close().unwrap();
    }

    let entries = raw_entries(&path);
    for (n, entry) in raw_entries(&src).iter().enumerate() {
        if !changed.contains(&n) {
            assert_eq!(&entries[n], entry, "entry {n}");
        }
    }
}

#[test]
fn test_changes_keep_scids_other_entries() {
    // Game 0 of `derived` is 302 half-moves long, which needs the top bits of
    // the count.
    let db = Database::open_read_only(get_test_data_path("derived")).unwrap();
    assert_eq!(db.get_entry(0).unwrap().get_num_half_moves(), 302);

    let new_game = crate::parse_single_game(NEW_GAME).unwrap();
    assert_keeps_scids_entries(&[1], &[&|db| db.delete_game(1).unwrap()]);
    assert_keeps_scids_entries(
        &[],
        &[&|db| db.delete_game(1).unwrap(), &|db| {
            db.undelete_game(1).unwrap()
        }],
    );
    assert_keeps_scids_entries(&[1], &[&|db| db.update_game(1, &new_game).unwrap()]);
    assert_keeps_scids_entries(
        &[],
        &[&|db| {
            db.add_game(&new_game).unwrap();
        }],
    );
}

#[test]
fn test_delete_keeps_scids_name_order() {
    // `accents` was written by SCID with names that sort differently as
    // signed and as unsigned bytes. Deleting a game rewrites the name file,
    // which must stay as SCID wrote it.
    let temp = tempfile::TempDir::new().unwrap();
    let src = get_test_data_path("accents");
    let path = temp.path().join("accents");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), path.with_extension(ext)).unwrap();
    }

    let mut db = Database::open(&path).unwrap();
    db.delete_game(0).unwrap();
    db.close().unwrap();

    assert_eq!(
        std::fs::read(path.with_extension("sn4")).unwrap(),
        std::fs::read(src.with_extension("sn4")).unwrap()
    );
}

#[test]
fn test_deleting_a_deleted_game_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[1]);
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    db.delete_game(1).unwrap();
    db.undelete_game(0).unwrap();
    assert_eq!(delete_flags(&db), [false, true, false, false, false]);
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

#[test]
fn test_changing_a_game_past_the_last() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let before = database_bytes(&path);
    let game = crate::parse_single_game(NEW_GAME).unwrap();

    let mut db = Database::open(&path).unwrap();
    let not_found = |result| matches!(result, Err(Error::GameNotFound { number: 6 }));
    assert!(not_found(db.delete_game(5)));
    assert!(not_found(db.undelete_game(5)));
    assert!(not_found(db.update_game(5, &game)));
    assert!(matches!(
        db.delete_game(u32::MAX),
        Err(Error::GameNotFound {
            number: 4_294_967_296
        })
    ));
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

#[test]
fn test_update_game() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    let stored = all_pgn(&mut db);
    let old = db.get_game(2).unwrap();
    let old_frequencies = name_frequencies(&db, &old);
    let players = db.nfile().namebase().count(NameType::Player);
    let size = db.gfile().file_size();

    let game = crate::parse_single_game(NEW_GAME).unwrap();
    let expected = scid_round_trip(&game).to_pgn();
    db.update_game(2, &game).unwrap();

    let check = |db: &mut Database| {
        assert_eq!(db.num_games(), 5);
        let mut games = all_pgn(db);
        assert_eq!(games.remove(2), expected);
        let mut others = stored.clone();
        others.remove(2);
        assert_eq!(games, others, "the other games don't change");

        assert_eq!(name_frequencies(db, &game), [1; 5]);
        assert_eq!(
            name_frequencies(db, &old),
            old_frequencies.map(|f| f - 1),
            "the old names lose 1 and stay in the name file"
        );
        assert_eq!(db.nfile().namebase().count(NameType::Player), players + 2);
    };
    check(&mut db);
    let length = db.get_entry(2).unwrap().get_length();
    assert_eq!(
        db.gfile().file_size(),
        size + u64::from(length),
        "the new record is added and the old one stays"
    );
    db.close().unwrap();

    check(&mut Database::open(&path).unwrap());
}

#[test]
fn test_update_game_with_the_same_names() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let mut db = Database::open(&path).unwrap();
    let names = all_names(&db);

    let mut game = db.get_game(0).unwrap();
    game.result = GameResult::Black;
    db.update_game(0, &game).unwrap();

    assert_eq!(all_names(&db), names);
    assert_eq!(db.get_game(0).unwrap().result, GameResult::Black);
}

#[test]
fn test_update_game_keeps_user_flags_and_sets_the_start_flag() {
    use crate::index::{IDX_MASK_DELETE, IDX_MASK_NOVELTY};

    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[1]);
    let si4 = path.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    index
        .get_entry_mut(1)
        .unwrap()
        .set_flag(IDX_MASK_NOVELTY, true);
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();

    let flags = |db: &Database| {
        let entry = db.get_entry(1).unwrap();
        (
            entry.get_flag(IDX_MASK_DELETE),
            entry.get_flag(IDX_MASK_NOVELTY),
            entry.get_start_flag(),
        )
    };

    let mut db = Database::open(&path).unwrap();
    let setup = "[FEN \"4k3/8/8/8/8/8/4P3/4K3 w - - 0 1\"]\n[SetUp \"1\"]\n\n1. e4 *\n";
    db.update_game(1, &crate::parse_single_game(setup).unwrap())
        .unwrap();
    assert_eq!(flags(&db), (true, true, true));

    db.update_game(1, &crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    assert_eq!(flags(&db), (true, true, false));
    db.close().unwrap();

    assert_eq!(flags(&Database::open(&path).unwrap()), (true, true, false));
}

/// The fields of `entry` that SCID derives from the game's moves, except
/// the stored line code.
fn derived_fields(entry: &crate::IndexEntry) -> (u16, [u8; 9], u32, bool, bool, [u16; 3]) {
    use crate::index::{IDX_MASK_PROMO, IDX_MASK_UPROMO};
    (
        entry.get_num_half_moves(),
        *entry.get_home_pawn_data(),
        entry.get_final_mat_sig(),
        entry.get_flag(IDX_MASK_PROMO),
        entry.get_flag(IDX_MASK_UPROMO),
        [
            entry.get_variation_count(),
            entry.get_comment_count(),
            entry.get_nag_count(),
        ],
    )
}

#[test]
fn test_update_game_sets_the_derived_fields() {
    // In `derived`, which SCID wrote, game 2 has a queen promotion, game 3 an
    // underpromotion, and game 5 no promotion but more than 10 variations,
    // comments, and NAGs.
    let src = get_test_data_path("derived");
    let scid = Database::open_read_only(&src).unwrap();
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("derived");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), path.with_extension(ext)).unwrap();
    }
    let games =
        crate::parse_pgn(&std::fs::read_to_string(src.with_extension("pgn")).unwrap()).unwrap();

    let mut db = Database::open(&path).unwrap();
    db.update_game(2, &games[5]).unwrap();
    db.update_game(4, &games[3]).unwrap();
    db.close().unwrap();

    let db = Database::open(&path).unwrap();
    let fields = |db: &Database, n| derived_fields(db.get_entry(n).unwrap());
    assert_eq!(fields(&db, 2), fields(&scid, 5));
    assert_eq!(fields(&db, 4), fields(&scid, 3));
}

#[test]
fn test_update_game_sets_the_stored_line_code() {
    // In `stored`, which SCID wrote, game 1 has code 21 and game 8 starts
    // from a FEN, so has code 0.
    let src = get_test_data_path("stored");
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("stored");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), path.with_extension(ext)).unwrap();
    }
    let games =
        crate::parse_pgn(&std::fs::read_to_string(src.with_extension("pgn")).unwrap()).unwrap();

    let mut db = Database::open(&path).unwrap();
    db.update_game(6, &games[1]).unwrap();
    db.update_game(1, &games[8]).unwrap();
    db.close().unwrap();

    let db = Database::open(&path).unwrap();
    let code = |n| db.get_entry(n).unwrap().get_stored_line_code();
    assert_eq!((code(6), code(1)), (21, 0));
}

#[test]
fn test_games_without_moves_have_the_starting_material() {
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::create(temp.path().join("games")).unwrap();
    let standard = crate::parse_single_game("[Event \"x\"]\n\n*\n").unwrap();
    let setup = "[FEN \"4k3/8/8/8/8/8/4P3/4K3 w - - 0 1\"]\n[SetUp \"1\"]\n\n*\n";
    let setup = crate::parse_single_game(setup).unwrap();
    db.add_game(&standard).unwrap();
    db.add_game(&setup).unwrap();

    // SCID's signature of the standard starting position, and of one White
    // pawn.
    let standard_fields = (0, [0; 9], 0x6A86A8, false, false, [0; 3]);
    let setup_fields = (0, [0; 9], 1 << 12, false, false, [0; 3]);
    assert_eq!(derived_fields(db.get_entry(0).unwrap()), standard_fields);
    assert_eq!(derived_fields(db.get_entry(1).unwrap()), setup_fields);
}

#[test]
fn test_update_game_before_flush_in_new_database() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("new");
    let parse = |white: &str| {
        crate::parse_single_game(&format!("[White \"{white}\"]\n\n1. e4 *\n")).unwrap()
    };

    let mut db = Database::create(&path).unwrap();
    db.add_game(&parse("A")).unwrap();
    db.add_game(&parse("B")).unwrap();
    db.update_game(0, &parse("C")).unwrap();
    assert_eq!(db.get_game(0).unwrap().white, "C");
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.num_games(), 2);
    assert_eq!(db.get_game(0).unwrap().white, "C");
    assert_eq!(db.get_game(1).unwrap().white, "B");
    assert_eq!(frequency(&db, NameType::Player, "A"), 0);
    assert_eq!(frequency(&db, NameType::Player, "C"), 1);
    // Every game's Black is "?".
    assert_eq!(frequency(&db, NameType::Player, "?"), 2);
}

#[test]
fn test_update_damaged_game_with_missing_names() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let si4 = path.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    let entry = index.get_entry_mut(0).unwrap();
    entry.set_offset(u32::MAX - 10);
    entry.set_white(999_999);
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();

    let mut db = Database::open(&path).unwrap();
    assert!(db.get_game(0).is_err());
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    db.update_game(0, &game).unwrap();
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(
        db.get_game(0).unwrap().to_pgn(),
        scid_round_trip(&game).to_pgn()
    );
}

#[test]
fn test_update_game_too_large_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    let entry = entry_bytes(&db, 0);
    let names = all_names(&db);
    assert!(matches!(
        db.update_game(0, &game_with_record_length(131_072)),
        Err(Error::GameTooLarge { .. })
    ));
    assert_eq!(entry_bytes(&db, 0), entry);
    assert_eq!(all_names(&db), names);
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

/// A game with tag `name` set to `value`.
fn game_with_tag(name: &str, value: &str) -> Game {
    let mut game = crate::parse_single_game("[Event \"x\"]\n\n1. e4 *\n").unwrap();
    game.add_tag(name, value);
    game
}

/// `game`'s tags, as name and value pairs.
fn tags(game: &Game) -> Vec<(String, String)> {
    game.tags
        .iter()
        .map(|t| (t.name.clone(), t.value.clone()))
        .collect()
}

#[test]
fn test_pgn_tag_value_longer_than_255_bytes_is_dropped_on_import() {
    // #82: the game was written, but couldn't be read back.
    let pgn = format!(
        "[Event \"x\"]\n[Annotator \"{}\"]\n\n1. e4 *\n",
        "a".repeat(300)
    );
    let game = scid_round_trip(&crate::parse_single_game(&pgn).unwrap());
    assert!(game.tags.is_empty());
    assert_eq!(game.event, "x");
}

#[test]
fn test_tag_values_up_to_255_bytes_round_trip() {
    // 127 two-byte characters are 254 bytes, and 85 three-byte ones 255.
    // SCID vs. PC 4.26 misreads a value of 255 bytes, but SCID writes it,
    // so it is stored, without an error (#150).
    for value in [
        "a".repeat(254),
        "é".repeat(127),
        "a".repeat(255),
        "€".repeat(85),
    ] {
        for name in ["Annotator", "Note"] {
            let game = scid_round_trip(&game_with_tag(name, &value));
            assert_eq!(tags(&game), [(name.to_string(), value.clone())]);

            let temp = tempfile::TempDir::new().unwrap();
            let path = five_with_deleted(temp.path(), &[]);
            let mut db = Database::open(&path).unwrap();
            db.update_game(0, &game_with_tag(name, &value)).unwrap();
            db.close().unwrap();
            let game = Database::open(&path).unwrap().get_game(0).unwrap();
            assert_eq!(tags(&game), [(name.to_string(), value.clone())]);
        }
    }
}

#[test]
fn test_add_game_rejects_a_tag_value_longer_than_255_bytes() {
    // 128 two-byte characters are 256 bytes, and 86 three-byte ones 258.
    for (name, value) in [
        ("Annotator", "a".repeat(256)),
        ("Note", "a".repeat(300)),
        ("Note", "é".repeat(128)),
        ("Note", "€".repeat(86)),
    ] {
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("long_tag");
        Database::create(&path).unwrap().close().unwrap();
        let before = database_bytes(&path);

        let mut db = Database::open(&path).unwrap();
        match db.add_game(&game_with_tag(name, &value)) {
            Err(Error::TagTooLong {
                name: tag,
                length,
                max: 255,
            }) => {
                assert_eq!(tag, name);
                assert_eq!(length, value.len());
            }
            other => panic!("expected a tag too long error, got {other:?}"),
        }
        assert_eq!(db.num_games(), 0);
        assert!(all_names(&db).iter().all(Vec::is_empty));
        db.close().unwrap();

        assert_eq!(database_bytes(&path), before);
    }
}

#[test]
fn test_update_game_with_a_tag_value_too_long_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    let entry = entry_bytes(&db, 0);
    let names = all_names(&db);
    // 128 two-byte characters are 256 bytes.
    for value in ["a".repeat(256), "é".repeat(128)] {
        let mut game = game_with_tag("Annotator", &value);
        game.white = "A new player".to_string();
        assert!(matches!(
            db.update_game(0, &game),
            Err(Error::TagTooLong { length: 256, .. })
        ));
        assert_eq!(entry_bytes(&db, 0), entry);
        assert_eq!(all_names(&db), names);
    }
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

/// A game with `tags`, in order, besides those with fields of their own.
fn game_with_tags(tags: &[(&str, &str)]) -> Game {
    let mut game = crate::parse_single_game("[Event \"x\"]\n\n1. e4 *\n").unwrap();
    for (name, value) in tags {
        game.add_tag(name, value);
    }
    game
}

#[test]
fn test_add_game_rejects_an_empty_tag_name() {
    // #169: the name's length byte of 0 ended the tags, so the game was
    // stored but couldn't be read back.
    for (tags, value) in [
        (&[("", "v")][..], "v"),
        (&[("", "v"), ("After", "w")][..], "v"),
        (&[("Before", "u"), ("", "v")][..], "v"),
        (&[("Before", "u"), ("", "v"), ("After", "w")][..], "v"),
        (&[("", "")][..], ""),
    ] {
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("empty_tag_name");
        Database::create(&path).unwrap().close().unwrap();
        let before = database_bytes(&path);

        let mut db = Database::open(&path).unwrap();
        match db.add_game(&game_with_tags(tags)) {
            Err(Error::EmptyTagName { value: rejected }) => assert_eq!(rejected, value),
            other => panic!("expected an empty tag name error for {tags:?}, got {other:?}"),
        }
        assert_eq!(db.num_games(), 0);
        assert!(all_names(&db).iter().all(Vec::is_empty));
        db.close().unwrap();

        assert_eq!(database_bytes(&path), before, "{tags:?}");
    }
}

#[test]
fn test_the_first_tag_that_cannot_be_stored_gives_the_error() {
    let long = "a".repeat(256);
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::create(temp.path().join("first_bad_tag")).unwrap();
    assert!(matches!(
        db.add_game(&game_with_tags(&[("Note", &long), ("", "v")])),
        Err(Error::TagTooLong { length: 256, .. })
    ));
    assert!(matches!(
        db.add_game(&game_with_tags(&[("", "v"), ("Note", &long)])),
        Err(Error::EmptyTagName { .. })
    ));
    assert_eq!(db.num_games(), 0);
}

#[test]
fn test_update_game_with_an_empty_tag_name_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    let entry = entry_bytes(&db, 0);
    let names = all_names(&db);
    let mut game = game_with_tags(&[("Before", "u"), ("", "v"), ("After", "w")]);
    game.white = "A new player".to_string();
    match db.update_game(0, &game) {
        Err(Error::EmptyTagName { value }) => assert_eq!(value, "v"),
        other => panic!("expected an empty tag name error, got {other:?}"),
    }
    assert_eq!(entry_bytes(&db, 0), entry);
    assert_eq!(all_names(&db), names);
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

/// A game with tags named `T00`, `T01`, and so on, up to `count` of them.
fn game_with_numbered_tags(count: usize) -> Game {
    let names: Vec<String> = (0..count).map(|i| format!("T{i:02}")).collect();
    let tags: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "v")).collect();
    game_with_tags(&tags)
}

#[test]
fn test_add_game_stores_tags_of_up_to_40_names() {
    // #155: SCID crashes reading a record with tags of 41 names.
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("many_tags");
    Database::create(&path).unwrap().close().unwrap();
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    match db.add_game(&game_with_numbered_tags(crate::MAX_TAGS + 1)) {
        Err(Error::TooManyTags { count: 41, max: 40 }) => {}
        other => panic!("expected a too many tags error, got {other:?}"),
    }
    assert_eq!(db.num_games(), 0);
    assert!(all_names(&db).iter().all(Vec::is_empty));
    db.close().unwrap();
    assert_eq!(database_bytes(&path), before);

    let game = game_with_numbered_tags(crate::MAX_TAGS);
    let stored = scid_round_trip(&game);
    assert_eq!(tag_list(&stored), tag_list(&game));
}

#[test]
fn test_tag_names_are_counted_as_stored() {
    // A name that appears twice in `Game::tags` is stored twice, and read
    // back as one tag, with the later value. Two names that differ only
    // after their first 240 bytes are stored as the same name.
    let mut game = game_with_numbered_tags(crate::MAX_TAGS);
    game.tags.push(crate::Tag {
        name: "T00".to_string(),
        value: "again".to_string(),
    });
    let stored = scid_round_trip(&game);
    assert_eq!(stored.tags.len(), crate::MAX_TAGS);
    assert_eq!(stored.find_tag("T00").map(String::as_str), Some("again"));

    let long = |end: &str| "n".repeat(240) + end;
    let mut game = game_with_numbered_tags(crate::MAX_TAGS - 1);
    game.add_tag(&long("a"), "1");
    game.add_tag(&long("b"), "2");
    assert_eq!(game.tags.len(), crate::MAX_TAGS + 1);
    let stored = scid_round_trip(&game);
    assert_eq!(stored.tags.len(), crate::MAX_TAGS);
    assert_eq!(stored.find_tag(&long("")).map(String::as_str), Some("2"));

    game.add_tag("Another", "v");
    let temp = tempfile::TempDir::new().unwrap();
    let mut db = Database::create(temp.path().join("cut_names")).unwrap();
    assert!(matches!(
        db.add_game(&game),
        Err(Error::TooManyTags { count: 41, max: 40 })
    ));
    assert_eq!(db.num_games(), 0);
}

#[test]
fn test_update_game_with_tags_of_41_names_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let before = database_bytes(&path);

    let mut db = Database::open(&path).unwrap();
    let entry = entry_bytes(&db, 0);
    let names = all_names(&db);
    let mut game = game_with_numbered_tags(crate::MAX_TAGS + 1);
    game.white = "A new player".to_string();
    assert!(matches!(
        db.update_game(0, &game),
        Err(Error::TooManyTags { count: 41, max: 40 })
    ));
    assert_eq!(entry_bytes(&db, 0), entry);
    assert_eq!(all_names(&db), names);
    db.close().unwrap();
    assert_eq!(database_bytes(&path), before);

    let mut db = Database::open(&path).unwrap();
    let game = game_with_numbered_tags(crate::MAX_TAGS);
    db.update_game(0, &game).unwrap();
    assert_eq!(tag_list(&db.get_game(0).unwrap()), tag_list(&game));
}

#[test]
fn test_tag_names_longer_than_240_bytes_are_cut() {
    let n = |len| "n".repeat(len);
    for (name, stored) in [
        (n(240), n(240)),
        (n(241), n(240)),
        (n(300), n(240)),
        // A three-byte character that the cut would split is dropped whole.
        (n(239) + "€", n(239)),
    ] {
        let game = scid_round_trip(&game_with_tag(&name, "v"));
        assert_eq!(tags(&game), [(stored, "v".to_string())], "{}", name.len());
    }

    // Names that share their first 240 bytes are read back as one tag, with
    // the last value, as in SCID.
    let mut game = game_with_tag(&(n(240) + "a"), "1");
    game.add_tag(&(n(240) + "b"), "2");
    let game = scid_round_trip(&game);
    assert_eq!(tags(&game), [(n(240), "2".to_string())]);
}

#[test]
fn test_names_longer_than_255_bytes_are_cut() {
    let a = |len| "a".repeat(len);
    // #53: 200 two-byte characters, which a cut at 255 bytes would split.
    let accented = "é".repeat(200);
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("long_names");
    let mut db = Database::create(&path).unwrap();
    // Names that differ only after byte 255 are one name, as in SCID.
    for (white, black) in [(accented, a(255) + "b"), (a(300), a(255) + "c")] {
        let mut game = crate::parse_single_game("[Event \"x\"]\n\n1. e4 *\n").unwrap();
        game.white = white;
        game.black = black;
        db.add_game(&game).unwrap();
    }

    let names = |db: &mut Database| {
        let games = [db.get_game(0).unwrap(), db.get_game(1).unwrap()];
        games.map(|g| (g.white, g.black))
    };
    let expected = [("é".repeat(127), a(255)), (a(255), a(255))];
    assert_eq!(names(&mut db), expected);
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    assert_eq!(names(&mut db), expected);
    assert_eq!(
        db.nfile().namebase().get_all_names(NameType::Player),
        [(0, "é".repeat(127), 1), (1, a(255), 3)]
    );
}

/// Makes the files of a database read-only, and restores their permissions
/// when dropped, even if the test fails, so its directory can be removed.
struct ReadOnlyFiles(Vec<(std::path::PathBuf, std::fs::Permissions)>);

impl ReadOnlyFiles {
    fn new(path: &std::path::Path) -> Self {
        Self::with_extensions(path, &["si4", "sn4", "sg4"])
    }

    fn with_extensions(path: &std::path::Path, extensions: &[&str]) -> Self {
        let mut files = Self(Vec::new());
        for ext in extensions {
            let file = path.with_extension(ext);
            let original = std::fs::metadata(&file).unwrap().permissions();
            let mut read_only = original.clone();
            read_only.set_readonly(true);
            std::fs::set_permissions(&file, read_only).unwrap();
            files.0.push((file, original));
        }
        files
    }
}

impl Drop for ReadOnlyFiles {
    fn drop(&mut self) {
        for (file, original) in &self.0 {
            // A panic while unwinding would abort the test run.
            let _ = std::fs::set_permissions(file, original.clone());
        }
    }
}

fn is_read_only<T>(result: crate::Result<T>) -> bool {
    matches!(result, Err(Error::ReadOnly))
}

#[test]
fn test_read_only_open_refuses_changes() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[1]);
    let before = database_bytes(&path);
    let game = crate::parse_single_game(NEW_GAME).unwrap();

    let mut db = Database::open_read_only(&path).unwrap();
    let stored = all_pgn(&mut db);
    let names = all_names(&db);

    assert!(is_read_only(db.add_game(&game)));
    assert!(is_read_only(db.update_game(0, &game)));
    assert!(is_read_only(db.delete_game(0)));
    assert!(is_read_only(db.undelete_game(1)));
    assert!(is_read_only(db.delete_game(5)), "even past the last game");

    assert_eq!(db.num_games(), 5);
    assert_eq!(delete_flags(&db), [false, true, false, false, false]);
    assert_eq!(all_names(&db), names);
    assert_eq!(all_pgn(&mut db), stored);
    db.flush().unwrap();
    db.close().unwrap();

    // The files are writable, but nothing was written to them.
    assert_eq!(database_bytes(&path), before);
    let mut db = Database::open(&path).unwrap();
    assert_eq!(all_pgn(&mut db), stored);
    assert_eq!(Error::ReadOnly.to_string(), "Database is open read-only");
}

#[test]
fn test_read_only_open_needs_no_write_permission() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let stored = all_pgn(&mut Database::open(&path).unwrap());
    let before = database_bytes(&path);
    let _read_only = ReadOnlyFiles::new(&path);

    let mut db = Database::open_read_only(&path).unwrap();
    assert_eq!(all_pgn(&mut db), stored);
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    assert!(is_read_only(db.add_game(&game)));
    db.close().unwrap();

    assert_eq!(database_bytes(&path), before);
}

/// Copies the fixture `name` into `dir`, so it can be opened for writing.
fn copy_fixture(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let src = get_test_data_path(name);
    let dst = dir.join(name);
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), dst.with_extension(ext)).unwrap();
    }
    dst
}

/// The five names `entry` refers to in `db`.
fn entry_names(db: &Database, entry: &crate::IndexEntry) -> [String; 5] {
    let nb = db.nfile().namebase();
    [
        (NameType::Player, entry.get_white()),
        (NameType::Player, entry.get_black()),
        (NameType::Event, entry.get_event()),
        (NameType::Site, entry.get_site()),
        (NameType::Round, entry.get_round()),
    ]
    .map(|(ntype, id)| nb.get_name(ntype, id).unwrap().to_owned())
}

#[test]
fn test_copy_game_copies_the_record_and_entry_as_stored() {
    let temp = tempfile::TempDir::new().unwrap();
    let five = five_with_deleted(temp.path(), &[1, 3]);
    let one = copy_fixture(temp.path(), "one");
    let sources = [five, one.clone(), one];
    let before: Vec<_> = sources.iter().map(|path| database_bytes(path)).collect();

    let path = temp.path().join("merged");
    let mut db = Database::create(&path).unwrap();
    let mut copied = Vec::new();
    for source_path in &sources {
        let mut source = Database::open_read_only(source_path).unwrap();
        for n in 0..source.num_games() {
            assert_eq!(db.copy_game(&mut source, n).unwrap(), copied.len() as u32);
            copied.push((source_path, n));
        }
    }
    db.close().unwrap();
    for (source_path, before) in sources.iter().zip(&before) {
        assert_eq!(&database_bytes(source_path), before);
    }

    let db = Database::open(&path).unwrap();
    assert_eq!(db.num_games(), 7);
    assert_eq!(
        delete_flags(&db),
        [false, true, false, true, false, false, false]
    );
    for (n, &(source_path, m)) in (0u32..).zip(&copied) {
        let source = Database::open_read_only(source_path).unwrap();
        let (entry, source_entry) = (db.get_entry(n).unwrap(), source.get_entry(m).unwrap());
        assert_eq!(record(&path, n), record(source_path, m), "game {n}");
        assert_eq!(entry_names(&db, entry), entry_names(&source, source_entry));

        // Only the name IDs and the offset change.
        let mut expected = source_entry.clone();
        expected.set_white(entry.get_white());
        expected.set_black(entry.get_black());
        expected.set_event(entry.get_event());
        expected.set_site(entry.get_site());
        expected.set_round(entry.get_round());
        expected.set_offset(entry.get_offset());
        let mut expected_bytes = Vec::new();
        expected.write(&mut expected_bytes).unwrap();
        assert_eq!(entry_bytes(&db, n), expected_bytes, "game {n}");
    }

    // Every name is used, and its frequency counts the games that use it,
    // deleted or not.
    let mut uses = std::collections::HashMap::new();
    for n in 0..db.num_games() {
        let entry = db.get_entry(n).unwrap();
        for (ntype, id) in [
            (NameType::Player, entry.get_white()),
            (NameType::Player, entry.get_black()),
            (NameType::Event, entry.get_event()),
            (NameType::Site, entry.get_site()),
            (NameType::Round, entry.get_round()),
        ] {
            *uses.entry((ntype.as_usize(), id)).or_insert(0u32) += 1;
        }
    }
    let ntypes = [
        NameType::Player,
        NameType::Event,
        NameType::Site,
        NameType::Round,
    ];
    for (ntype, names) in ntypes.iter().zip(all_names(&db)) {
        for (id, name, frequency) in names {
            assert_eq!(
                Some(&frequency),
                uses.get(&(ntype.as_usize(), id)),
                "{ntype} {name}"
            );
        }
    }
    let name_count: usize = all_names(&db).iter().map(Vec::len).sum();
    assert_eq!(name_count, uses.len());
}

#[test]
fn test_copy_game_errors_leave_the_database_unchanged() {
    let temp = tempfile::TempDir::new().unwrap();
    let damaged = copy_fixture(temp.path(), "five");
    let si4 = damaged.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    index.get_entry_mut(0).unwrap().set_round(999);
    index.get_entry_mut(1).unwrap().set_offset(u32::MAX - 10);
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();
    let mut source = Database::open_read_only(&damaged).unwrap();

    let path = temp.path().join("merged");
    let mut db = Database::create(&path).unwrap();
    let names = all_names(&db);
    for (game_num, expected) in [(0, "No round name has ID 999"), (1, "past the end")] {
        let err = db.copy_game(&mut source, game_num).unwrap_err();
        let Error::Game { number, source } = &err else {
            panic!("game {game_num}: {err:?}");
        };
        assert_eq!(*number, u64::from(game_num) + 1);
        assert!(source.to_string().contains(expected), "{source}");
    }
    assert!(matches!(
        db.copy_game(&mut source, 5),
        Err(Error::GameNotFound { number: 6 })
    ));
    assert_eq!(db.num_games(), 0);
    assert_eq!(all_names(&db), names);

    // Game 3 is undamaged.
    assert_eq!(db.copy_game(&mut source, 2).unwrap(), 0);
    db.close().unwrap();

    let mut read_only = Database::open_read_only(&path).unwrap();
    assert!(is_read_only(read_only.copy_game(&mut source, 2)));
    assert_eq!(read_only.num_games(), 1);
}

/// The byte of an index entry whose low six bits are its custom flags,
/// after the offset and the low bytes of the length.
const ENTRY_CUSTOM_FLAGS_BYTE: usize = 6;

#[test]
fn test_copy_game_keeps_custom_and_user_flags() {
    use crate::index::{IDX_MASK_BRILLIANCY, IDX_MASK_TACTICS, IDX_MASK_USER};

    let temp = tempfile::TempDir::new().unwrap();
    let path = copy_fixture(temp.path(), "one");
    let si4 = path.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    let entry = index.get_entry_mut(0).unwrap();
    for mask in [IDX_MASK_TACTICS, IDX_MASK_BRILLIANCY, IDX_MASK_USER] {
        entry.set_flag(mask, true);
    }
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();
    // No method sets the custom flags, so set all six in the file.
    let mut bytes = std::fs::read(&si4).unwrap();
    bytes[crate::index::INDEX_HEADER_SIZE + ENTRY_CUSTOM_FLAGS_BYTE] |= 0x3f;
    std::fs::write(&si4, bytes).unwrap();

    let mut source = Database::open_read_only(&path).unwrap();
    let mut db = Database::create(temp.path().join("merged")).unwrap();
    db.copy_game(&mut source, 0).unwrap();
    let entry = db.get_entry(0).unwrap();
    for mask in [IDX_MASK_TACTICS, IDX_MASK_BRILLIANCY, IDX_MASK_USER] {
        assert!(entry.get_flag(mask), "{mask:#x}");
    }
    assert_eq!(entry_bytes(&db, 0)[ENTRY_CUSTOM_FLAGS_BYTE] & 0x3f, 0x3f);
}

#[test]
fn test_copy_game_into_a_read_only_database_changes_nothing() {
    let temp = tempfile::TempDir::new().unwrap();
    let mut source = Database::open_read_only(get_test_data_path("one")).unwrap();
    let path = temp.path().join("target");
    let mut target = Database::create(&path).unwrap();
    target.copy_game(&mut source, 0).unwrap();
    target.close().unwrap();
    let before = database_bytes(&path);
    let mut target = Database::open_read_only(&path).unwrap();
    let entry = entry_bytes(&target, 0);
    let names = all_names(&target);
    assert!(matches!(
        target.copy_game(&mut source, 0),
        Err(Error::ReadOnly)
    ));
    assert_eq!(target.num_games(), 1);
    assert_eq!(entry_bytes(&target, 0), entry);
    assert_eq!(all_names(&target), names);
    target.close().unwrap();
    assert_eq!(database_bytes(&path), before);
}

#[test]
fn test_copy_game_copies_a_record_it_cant_decode() {
    let temp = tempfile::TempDir::new().unwrap();
    let source = copy_fixture(temp.path(), "one");
    let sg4 = source.with_extension("sg4");
    let mut bytes = std::fs::read(&sg4).unwrap();
    let index = Index::open(source.with_extension("si4")).unwrap();
    let entry = index.get_entry(0).unwrap();
    let start = entry.get_offset() as usize;
    let end = start + entry.get_length() as usize;
    bytes[start..end].fill(0xff);
    std::fs::write(&sg4, bytes).unwrap();
    let mut source_db = Database::open_read_only(&source).unwrap();
    // The record is copied as stored, so it needn't be one that decodes.
    assert!(source_db.get_game(0).is_err());
    let path = temp.path().join("target");
    let mut target = Database::create(&path).unwrap();
    assert_eq!(target.copy_game(&mut source_db, 0).unwrap(), 0);
    target.close().unwrap();
    assert_eq!(record(&path, 0), record(&source, 0));
}

#[test]
fn test_rating_types_are_stored_and_exported() {
    let temp = tempfile::TempDir::new().unwrap();
    let path = temp.path().join("ratings");
    let pgn = "[White \"W\"]\n[WhiteUSCF \"2400\"]\n[Black \"B\"]\n[BlackDWZ \"?\"]\n\n1. e4 *\n";
    let game = crate::parse_single_game(pgn).unwrap();
    let mut db = Database::create(&path).unwrap();
    db.add_game(&game).unwrap();
    db.close().unwrap();

    let mut db = Database::open(&path).unwrap();
    // As in SCID, the index keeps the kind of a rating tag that sets no
    // rating.
    let entry = db.get_entry(0).unwrap();
    assert_eq!(
        (entry.get_white_elo(), entry.get_white_rating_type()),
        (2400, 4)
    );
    assert_eq!(
        (entry.get_black_elo(), entry.get_black_rating_type()),
        (0, 5)
    );

    let read = db.get_game(0).unwrap();
    assert_eq!(read.white_elo, Some(2400));
    assert_eq!(read.white_rating_type, crate::RatingType::Uscf);
    assert_eq!(read.black_elo, None);
    assert_eq!(read.black_rating_type, crate::RatingType::Dwz);
    let exported = read.to_pgn();
    assert!(exported.contains("[WhiteUSCF \"2400\"]\n"), "{exported}");
    assert!(!exported.contains("DWZ"), "{exported}");
}

/// The names of the files in `dir`, sorted.
fn files_in(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn test_writing_nothing_touches_no_file() {
    for read_only in [false, true] {
        let temp = tempfile::TempDir::new().unwrap();
        let path = five_with_deleted(temp.path(), &[]);
        let open = if read_only {
            Database::open_read_only
        } else {
            Database::open
        };
        let mut db = open(&path).unwrap();

        // Writing either file would bring it back.
        std::fs::remove_file(path.with_extension("si4")).unwrap();
        std::fs::remove_file(path.with_extension("sn4")).unwrap();
        db.flush().unwrap();
        db.close().unwrap();

        assert_eq!(files_in(temp.path()), ["five.sg4"], "{read_only}");
    }
}

#[test]
fn test_flush_refuses_a_read_only_name_or_index_file() {
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    for ext in ["si4", "sn4"] {
        let temp = tempfile::TempDir::new().unwrap();
        let path = five_with_deleted(temp.path(), &[]);
        let index = std::fs::read(path.with_extension("si4")).unwrap();
        let names = std::fs::read(path.with_extension("sn4")).unwrap();
        let files = files_in(temp.path());
        let read_only = ReadOnlyFiles::with_extensions(&path, &[ext]);

        let mut db = Database::open(&path).unwrap();
        db.add_game(&game).unwrap();
        let err = db.flush().unwrap_err();
        assert!(matches!(err, Error::Io(_)), "{err:?}");
        let message = err.to_string();
        assert!(message.contains(&format!("five.{ext}")), "{message}");
        assert!(message.contains("read-only"), "{message}");

        assert_eq!(std::fs::read(path.with_extension("si4")).unwrap(), index);
        assert_eq!(std::fs::read(path.with_extension("sn4")).unwrap(), names);
        assert_eq!(files_in(temp.path()), files);

        // The changes are kept, and are written once the file can be replaced.
        drop(read_only);
        db.close().unwrap();
        assert_eq!(Database::open_read_only(&path).unwrap().num_games(), 6);
    }
}

#[cfg(unix)]
#[test]
fn test_flush_refuses_a_linked_name_or_index_file() {
    let game = crate::parse_single_game(NEW_GAME).unwrap();
    for ext in ["si4", "sn4"] {
        let temp = tempfile::TempDir::new().unwrap();
        let path = five_with_deleted(temp.path(), &[]);
        let file = path.with_extension(ext);
        let target = temp.path().join("target");
        std::fs::rename(&file, &target).unwrap();
        std::os::unix::fs::symlink(&target, &file).unwrap();
        let contents = std::fs::read(&target).unwrap();

        let mut db = Database::open(&path).unwrap();
        db.add_game(&game).unwrap();
        let err = db.flush().unwrap_err();
        assert!(matches!(err, Error::Io(_)), "{err:?}");
        let message = err.to_string();
        assert!(message.contains(&format!("five.{ext}")), "{message}");
        assert!(message.contains("symbolic link"), "{message}");

        assert_eq!(std::fs::read_link(&file).unwrap(), target);
        assert_eq!(std::fs::read(&target).unwrap(), contents);
    }
}

#[cfg(unix)]
#[test]
fn test_flush_keeps_the_files_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::TempDir::new().unwrap();
    let path = five_with_deleted(temp.path(), &[]);
    let modes = [0o640, 0o604];
    for (ext, mode) in ["si4", "sn4"].iter().zip(modes) {
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path.with_extension(ext), permissions).unwrap();
    }

    let mut db = Database::open(&path).unwrap();
    db.add_game(&crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    db.close().unwrap();

    for (ext, mode) in ["si4", "sn4"].iter().zip(modes) {
        let permissions = std::fs::metadata(path.with_extension(ext))
            .unwrap()
            .permissions();
        assert_eq!(permissions.mode() & 0o777, mode, "{ext}");
    }
}

/// Copies `one` into `dir` as `name`, with the players `players`, given IDs
/// in that order, and the event, site, and round names it uses.
fn one_with_players(dir: &std::path::Path, name: &str, players: &[&[u8]]) -> std::path::PathBuf {
    let src = get_test_data_path("one");
    let dst = dir.join(name);
    for ext in ["si4", "sg4"] {
        std::fs::copy(src.with_extension(ext), dst.with_extension(ext)).unwrap();
    }
    let mut sn4 = b"Scid.sn\0".to_vec();
    sn4.extend([0; 4]);
    sn4.extend(&(players.len() as u32).to_be_bytes()[1..]);
    sn4.extend([0, 0, 1].repeat(7));
    for (id, player) in (0u16..).zip(players) {
        sn4.extend(id.to_be_bytes());
        sn4.extend([1, player.len() as u8]);
        if id > 0 {
            sn4.push(0);
        }
        sn4.extend(*player);
    }
    for other in [&b"E"[..], b"S", b"1"] {
        sn4.extend([0, 0, 1, other.len() as u8]);
        sn4.extend(other);
    }
    std::fs::write(dst.with_extension("sn4"), sn4).unwrap();
    dst
}

/// Changes game 0's index entry with `change`.
fn change_entry(path: &std::path::Path, change: impl FnOnce(&mut crate::IndexEntry)) {
    let si4 = path.with_extension("si4");
    let mut index = Index::open(&si4).unwrap();
    change(index.get_entry_mut(0).unwrap());
    index
        .flush(&mut std::fs::File::create(&si4).unwrap())
        .unwrap();
}

#[test]
fn test_name_order_problems() {
    use crate::{NameOrderKind, NameOrderProblem};

    let temp = tempfile::TempDir::new().unwrap();
    let in_order = one_with_players(temp.path(), "in_order", &[b"Aa", b"Ab"]);
    assert_eq!(
        Database::open_read_only(&in_order)
            .unwrap()
            .name_order_problems(),
        []
    );
    assert_eq!(
        Database::open_read_only(get_test_data_path("one"))
            .unwrap()
            .name_order_problems(),
        []
    );

    let path = one_with_players(temp.path(), "order", &[b"Ab", b"Aa"]);
    let before = std::fs::read(path.with_extension("sn4")).unwrap();
    let mut db = Database::open(&path).unwrap();
    let expected = NameOrderProblem {
        name_type: NameType::Player,
        kind: NameOrderKind::OutOfOrder,
        previous: "Ab".to_string(),
        name: "Aa".to_string(),
    };
    assert_eq!(db.name_order_problems(), [expected]);
    assert!(NameOrderKind::OutOfOrder.scid_refuses());
    assert!(NameOrderKind::Repeated.scid_refuses());
    assert!(!NameOrderKind::FirstByte.scid_refuses());

    // The games read as before, and reading changes nothing.
    assert_eq!(db.get_game(0).unwrap().white, "Ab");
    db.close().unwrap();
    assert_eq!(std::fs::read(path.with_extension("sn4")).unwrap(), before);

    // Writing the names puts them in order.
    let mut db = Database::open(&path).unwrap();
    db.add_game(&crate::parse_single_game(NEW_GAME).unwrap())
        .unwrap();
    db.flush().unwrap();
    assert_eq!(db.name_order_problems(), []);
    db.close().unwrap();
    let db = Database::open_read_only(&path).unwrap();
    assert_eq!(db.name_order_problems(), []);
}

#[test]
fn test_game_problems() {
    use crate::{GameProblem, NameField};

    let temp = tempfile::TempDir::new().unwrap();
    let db = Database::open_read_only(get_test_data_path("five")).unwrap();
    for n in 0..db.num_games() {
        assert_eq!(db.game_problems(n).unwrap(), [], "game {n}");
    }
    assert!(matches!(
        db.game_problems(5),
        Err(Error::GameNotFound { number: 6 })
    ));

    // Name IDs that no name has. `one` has 2 players and 1 of each other
    // kind.
    let path = one_with_players(temp.path(), "badname", &[b"A", b"B"]);
    change_entry(&path, |entry| {
        entry.set_white(9);
        entry.set_black(2);
        entry.set_round(1);
    });
    let mut db = Database::open_read_only(&path).unwrap();
    assert_eq!(
        db.game_problems(0).unwrap(),
        [
            GameProblem::MissingName {
                field: NameField::White,
                id: 9
            },
            GameProblem::MissingName {
                field: NameField::Black,
                id: 2
            },
            GameProblem::MissingName {
                field: NameField::Round,
                id: 1
            },
        ]
    );
    let game = db.get_game(0).unwrap();
    assert_eq!((game.white.as_str(), game.round.as_str()), ("?", "?"));

    // A record that crosses a block.
    let path = one_with_players(temp.path(), "cross", &[b"A", b"B"]);
    let record = std::fs::read(path.with_extension("sg4")).unwrap();
    let offset = crate::gfile::GF_BLOCKSIZE as u32 - 10;
    let mut sg4 = vec![0; offset as usize];
    sg4.extend(&record);
    std::fs::write(path.with_extension("sg4"), sg4).unwrap();
    change_entry(&path, |entry| entry.set_offset(offset));
    let mut db = Database::open_read_only(&path).unwrap();
    assert_eq!(
        db.game_problems(0).unwrap(),
        [GameProblem::CrossesBlock {
            offset,
            length: record.len() as u32
        }]
    );
    // scidtopgn still reads it.
    assert_eq!(db.get_game(0).unwrap().white, "A");
}
