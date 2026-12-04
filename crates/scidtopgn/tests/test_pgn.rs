use scidtopgn::{parse_pgn, parse_single_game, Date, Game, GameMove, GameResult};

#[test]
fn test_parse_simple_pgn() {
    let pgn = r#"[Event "Test"]
[Site "Test Site"]
[Date "2024.01.01"]
[Round "1"]
[White "Player1"]
[Black "Player2"]
[Result "1-0"]

1. e4 e5 2. Nf3 Nc6 1-0
"#;

    let game = parse_single_game(pgn).expect("Failed to parse PGN");
    assert_eq!(game.event, "Test");
    assert_eq!(game.white, "Player1");
    assert_eq!(game.black, "Player2");
    assert_eq!(game.result, GameResult::White);
}

#[test]
fn test_parse_multiple_games() {
    let pgn = r#"[Event "Game 1"]
[Site "?"]
[Date "2024.01.01"]
[Round "1"]
[White "White1"]
[Black "Black1"]
[Result "1-0"]

1. e4 e5 2. Nf3 Nc6 1-0

[Event "Game 2"]
[Site "?"]
[Date "2024.01.02"]
[Round "2"]
[White "White2"]
[Black "Black2"]
[Result "0-1"]

1. d4 d5 0-1
"#;

    let games = parse_pgn(pgn).expect("Failed to parse PGN");
    assert_eq!(games.len(), 2);
    assert_eq!(games[0].event, "Game 1");
    assert_eq!(games[1].event, "Game 2");
}

#[test]
fn test_parse_with_comments() {
    let pgn = r#"[Event "Test"]
[Site "?"]
[Date "2024.01.01"]
[Round "1"]
[White "Player1"]
[Black "Player2"]
[Result "*"]

1. e4 {This is a comment} e5 *
"#;

    let game = parse_single_game(pgn).expect("Failed to parse PGN");
    assert_eq!(game.event, "Test");
    assert_eq!(sans(&game), ["e4", "e5"]);
    let comments: Vec<(&str, &str)> = game
        .moves
        .iter()
        .filter_map(|node| Some((node.san.as_str(), node.comment.as_deref()?)))
        .collect();
    assert_eq!(comments, [("e4", "This is a comment")]);
}

#[test]
fn test_nul_in_a_move_comment_ends_the_comment() {
    // Issue #161: the comment ends at the NUL, as in SCID, and the text
    // after it is dropped, with a warning, instead of shifting the
    // comments after it.
    let game = parse_movetext("1. e4 {a\0b} e5 {c} *");
    assert_eq!(node(&game, "e4").comment.as_deref(), Some("a"));
    assert_eq!(node(&game, "e5").comment.as_deref(), Some("c"));
    assert_eq!(warning_kinds(&game), [PgnWarningKind::NulInComment]);
}

#[test]
fn test_nul_in_a_multiline_comment_reports_the_line_with_the_nul() {
    // Issue #161: the warning names the line the NUL is on, not the line
    // the comment ends on, so the damaged input can be found.
    let pgn = "[Event \"E\"]\n\n1. e4 {a\0b\nmore\n} e5 {c} *\n";
    let game = parse_single_game(pgn).expect("Failed to parse PGN");
    assert_eq!(node(&game, "e4").comment.as_deref(), Some("a"));
    assert_eq!(node(&game, "e5").comment.as_deref(), Some("c"));
    assert_eq!(warning_kinds(&game), [PgnWarningKind::NulInComment]);
    assert_eq!(warning_lines(&game), [3]);
}

#[test]
fn test_nul_in_a_variation_comment_ends_the_comment() {
    let game = parse_movetext("1. e4 e5 (1... c5 {a\0b}) 2. Nf3 {c} *");
    assert_eq!(node(&game, "c5").comment.as_deref(), Some("a"));
    assert_eq!(node(&game, "Nf3").comment.as_deref(), Some("c"));
    assert_eq!(warning_kinds(&game), [PgnWarningKind::NulInComment]);
}

#[test]
fn test_nul_in_a_comment_before_the_first_move_ends_the_comment() {
    let game = parse_movetext("{a\0b} 1. e4 e5 {c} *");
    let start = game.first_move.expect("a first move");
    assert_eq!(game.moves[start].comment.as_deref(), Some("a"));
    assert_eq!(node(&game, "e5").comment.as_deref(), Some("c"));
    assert_eq!(warning_kinds(&game), [PgnWarningKind::NulInComment]);
}

#[test]
fn test_nul_in_text_before_a_game_ends_the_comment() {
    // Text before the tags is kept as the comment before the first move,
    // and a NUL in it ends the comment the same way.
    let pgn = "Notes\0more\n[Event \"Test\"]\n\n1. e4 e5 *\n";
    let games = parse_pgn(pgn).expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    let start = game.first_move.expect("a first move");
    assert_eq!(game.moves[start].comment.as_deref(), Some("Notes"));
    assert_eq!(warning_kinds(game), [PgnWarningKind::NulInComment]);
    assert_eq!(warning_lines(game), [1]);
}

#[test]
fn test_nul_in_text_before_a_game_reports_the_line_with_the_nul() {
    // Issue #161: the warning names the line the NUL is on, not the
    // first tag's line, so the damaged input can be found.
    let pgn = "Notes\0more\nline two\n[Event \"E\"]\n\n1. e4 *\n";
    let games = parse_pgn(pgn).expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    let start = game.first_move.expect("a first move");
    assert_eq!(game.moves[start].comment.as_deref(), Some("Notes"));
    assert_eq!(warning_kinds(game), [PgnWarningKind::NulInComment]);
    assert_eq!(warning_lines(game), [1]);
}

#[test]
fn test_nul_in_text_before_a_game_warns_in_line_order() {
    // Issue #161: the warning for a NUL in the text before a game is
    // recorded before the tags are read, so the game's warnings are in
    // line order: the NUL on line 1, the text that isn't UTF-8 on
    // line 2, and the rating on line 3.
    let pgn = b"Notes\0more\n[Event \"\xe9\"]\n[WhiteElo \"99999\"]\n\n1. e4 *\n";
    let games: Vec<Game> = PgnParser::from_bytes(pgn)
        .collect::<Result<_, _>>()
        .expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    assert_eq!(
        warning_kinds(game),
        [
            PgnWarningKind::NulInComment,
            PgnWarningKind::NotUtf8,
            PgnWarningKind::RatingTooLarge {
                tag: "WhiteElo".to_string(),
                rating: "99999".to_string(),
            },
        ]
    );
    assert_eq!(warning_lines(game), [1, 2, 3]);
}

#[test]
fn test_nul_in_a_comment_before_the_first_move_warns_in_line_order_with_a_corrected_fen() {
    // Issue #161, review on #163: a comment after the tags is read
    // before the FEN tag is checked, so the warning for its NUL must be
    // recorded after the FEN warning, in line order: the corrected FEN
    // on line 2, then the NUL on line 3. The byte-input path is the one
    // the CLI reads.
    let pgn = b"[Event \"E\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n{a\0b}\n1. Kd1 *\n";
    let games: Vec<Game> = PgnParser::from_bytes(pgn)
        .collect::<Result<_, _>>()
        .expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    assert_eq!(
        warning_kinds(game),
        [
            PgnWarningKind::FenCastlingRights {
                rights: "K".to_string(),
            },
            PgnWarningKind::NulInComment,
        ]
    );
    assert_eq!(warning_lines(game), [2, 3]);
    let start = game.first_move.expect("a first move");
    assert_eq!(game.moves[start].comment.as_deref(), Some("a"));

    // The same input as text warns in the same order.
    let game = parse_single_game(
        "[Event \"E\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n{a\0b}\n1. Kd1 *\n",
    )
    .expect("Failed to parse PGN");
    assert_eq!(
        warning_kinds(&game),
        [
            PgnWarningKind::FenCastlingRights {
                rights: "K".to_string(),
            },
            PgnWarningKind::NulInComment,
        ]
    );
    assert_eq!(warning_lines(&game), [2, 3]);
}

#[test]
fn test_nul_in_a_comment_between_tags_warns_in_line_order_with_a_corrected_fen() {
    // Issue #161, review on #163: a comment between the tags is ignored,
    // but the warning for its NUL is still recorded, before the FEN
    // warning for the later line, in line order.
    let pgn = b"[Event \"E\"] {a\0b}\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n1. Kd1 *\n";
    let games: Vec<Game> = PgnParser::from_bytes(pgn)
        .collect::<Result<_, _>>()
        .expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    assert_eq!(
        warning_kinds(game),
        [
            PgnWarningKind::NulInComment,
            PgnWarningKind::FenCastlingRights {
                rights: "K".to_string(),
            },
        ]
    );
    assert_eq!(warning_lines(game), [1, 2]);
}

#[test]
fn test_nul_in_a_comment_warns_in_line_order_with_a_corrected_fen_and_later_tags() {
    // Review on #163: the FEN tag is checked after the whole header is
    // read, so its warning must still come before the warnings of the
    // lines after it: the corrected FEN on line 2, the NUL on line 3, the
    // rating on line 4, and the text that isn't UTF-8 on line 5.
    let pgn = b"[Event \"E\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n{a\0b}\n\
        [WhiteElo \"99999\"]\n[Black \"\xe9\"]\n1. Kd1 *\n";
    let games: Vec<Game> = PgnParser::from_bytes(pgn)
        .collect::<Result<_, _>>()
        .expect("Failed to parse PGN");
    assert_eq!(games.len(), 1);
    let game = &games[0];
    assert_eq!(
        warning_kinds(game),
        [
            PgnWarningKind::FenCastlingRights {
                rights: "K".to_string(),
            },
            PgnWarningKind::NulInComment,
            PgnWarningKind::RatingTooLarge {
                tag: "WhiteElo".to_string(),
                rating: "99999".to_string(),
            },
            PgnWarningKind::NotUtf8,
        ]
    );
    assert_eq!(warning_lines(game), [2, 3, 4, 5]);
}

#[test]
fn test_fen_warning_comes_before_the_warnings_of_later_tags() {
    // Review on #163: a FEN warning used to follow the warning of a tag
    // after the FEN tag.
    let pgn = "[Event \"E\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n\
        [WhiteElo \"99999\"]\n\n1. Kd1 *\n";
    let game = parse_single_game(pgn).expect("Failed to parse PGN");
    assert_eq!(
        warning_kinds(&game),
        [
            PgnWarningKind::FenCastlingRights {
                rights: "K".to_string(),
            },
            PgnWarningKind::RatingTooLarge {
                tag: "WhiteElo".to_string(),
                rating: "99999".to_string(),
            },
        ]
    );
    assert_eq!(warning_lines(&game), [2, 3]);
}

#[test]
fn test_parse_castling() {
    let pgn = r#"[Event "Test"]
[Site "?"]
[Date "2024.01.01"]
[Round "1"]
[White "Player1"]
[Black "Player2"]
[Result "*"]

1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d4 exd4 6. cxd4 Bb4+ 7. Bd2 Bxd2+ 8. Nbxd2 d5 9. exd5 Nxd5 10. O-O *
"#;

    let game = parse_single_game(pgn).expect("Failed to parse PGN");
    assert_eq!(game.event, "Test");
    assert_eq!(sans(&game).len(), 19);
    assert_eq!(sans(&game).last().unwrap(), "O-O");
    let castle = game.moves.iter().find(|node| node.san == "O-O").unwrap();
    assert_eq!(
        castle.move_data,
        Some(GameMove::Move(Move::Castle {
            king: Square::E1,
            rook: Square::H1,
        }))
    );
}

#[test]
fn test_game_export_writes_its_headers_and_result() {
    let mut game = Game::new();
    game.event = "Test Event".to_string();
    game.site = "Test Site".to_string();
    game.white = "White Player".to_string();
    game.black = "Black Player".to_string();
    game.result = GameResult::Draw;

    assert_eq!(
        game.to_pgn(),
        "[Event \"Test Event\"]\n\
         [Site \"Test Site\"]\n\
         [Date \"????.??.??\"]\n\
         [Round \"?\"]\n\
         [White \"White Player\"]\n\
         [Black \"Black Player\"]\n\
         [Result \"1/2-1/2\"]\n\
         \n\
         1/2-1/2\n"
    );
}

const ROUND_TRIP_FEN: &str = "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3";

/// A game with headers, a setup, moves, and annotations, as export writes it.
fn round_trip_pgn() -> String {
    format!(
        "[Event \"The Event\"]\n\
         [Site \"The Site\"]\n\
         [Date \"2024.01.15\"]\n\
         [Round \"7\"]\n\
         [White \"White, A\"]\n\
         [Black \"Black, B\"]\n\
         [Result \"1/2-1/2\"]\n\
         [WhiteElo \"2500\"]\n\
         [BlackElo \"2400\"]\n\
         [ECO \"C60\"]\n\
         [EventDate \"2024.01.01\"]\n\
         [Annotator \"Someone\"]\n\
         [SetUp \"1\"]\n\
         [FEN \"{ROUND_TRIP_FEN}\"]\n\
         \n\
         3... a6 {{Morphy}} (3... Nf6 !? 4. O-O) 4. Ba4 ! Nf6\n\
         1/2-1/2\n"
    )
}

fn assert_round_trip_state(game: &Game) {
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);
    assert_eq!(game.event, "The Event");
    assert_eq!(game.site, "The Site");
    assert_eq!(game.date, Date::new(2024, 1, 15).unwrap());
    assert_eq!(game.round, "7");
    assert_eq!(game.white, "White, A");
    assert_eq!(game.black, "Black, B");
    assert_eq!(game.result, GameResult::Draw);
    assert_eq!(game.white_elo, Some(2500));
    assert_eq!(game.black_elo, Some(2400));
    assert_eq!(game.eco.as_deref(), Some("C60"));
    assert_eq!(game.event_date, Some(Date::new(2024, 1, 1).unwrap()));
    assert_eq!(game.find_tag("Annotator").unwrap(), "Someone");

    let start = game.start_position.clone().expect("the game has a setup");
    assert_eq!(
        Fen::from_position(&start, EnPassantMode::Legal).to_string(),
        ROUND_TRIP_FEN
    );

    assert_eq!(sans(game), ["a6", "Ba4", "Nf6"]);
    let a6 = game.moves.iter().find(|node| node.san == "a6").unwrap();
    assert_eq!(a6.comment.as_deref(), Some("Morphy"));
    let ba4 = game.moves.iter().find(|node| node.san == "Ba4").unwrap();
    assert_eq!(ba4.nags, [1]);

    // The variation of 3...a6.
    assert_eq!(a6.num_variations, 1);
    let first = game.moves[a6.var_child.unwrap()].next.unwrap();
    assert_eq!(game.moves[first].san, "Nf6");
    assert_eq!(game.moves[first].nags, [5]);
    let second = game.moves[first].next.unwrap();
    assert_eq!(game.moves[second].san, "O-O");
}

#[test]
fn test_pgn_round_trip_keeps_the_game_state() {
    let pgn = round_trip_pgn();
    let game = parse_single_game(&pgn).unwrap();
    assert_round_trip_state(&game);

    let exported = game.to_pgn();
    assert_eq!(exported, pgn);

    let reimported = parse_single_game(&exported).unwrap();
    assert_round_trip_state(&reimported);
    assert_eq!(reimported.to_pgn(), pgn);
}

use scidtopgn::shakmaty::fen::Fen;
use scidtopgn::shakmaty::{Color, EnPassantMode, Move, Position, Square};
use scidtopgn::{Error, PgnParser, PgnWarningKind, RatingType};

fn pgn_game(tags: &str, movetext: &str) -> String {
    format!("[Event \"Test\"]\n{tags}\n\n{movetext}\n")
}

/// The main line's SAN.
fn sans(game: &Game) -> Vec<String> {
    let mut sans = Vec::new();
    let mut idx = game.first_move;
    while let Some(i) = idx {
        if game.moves[i].move_data.is_some() {
            sans.push(game.moves[i].san.clone());
        }
        idx = game.moves[i].next;
    }
    sans
}

fn warning_kinds(game: &Game) -> Vec<PgnWarningKind> {
    game.warnings.iter().map(|w| w.kind.clone()).collect()
}

fn warning_lines(game: &Game) -> Vec<u32> {
    game.warnings.iter().map(|w| w.line).collect()
}

fn parse_sans(movetext: &str) -> Vec<String> {
    sans(&parse_single_game(&pgn_game("", movetext)).unwrap())
}

/// Asserts that the movetext fails at the move `san`.
fn assert_illegal(tags: &str, movetext: &str, san: &str) {
    match parse_single_game(&pgn_game(tags, movetext)) {
        Err(Error::PgnMove { san: bad, .. }) => assert_eq!(bad, san, "{movetext}"),
        other => panic!("{movetext}: expected an invalid move, got {other:?}"),
    }
}

#[test]
fn test_canonical_san_is_stored() {
    // Wrong check and mate signs, an unneeded disambiguation, castling with
    // zeros, a missing capture sign, and annotation glyphs.
    assert_eq!(
        parse_sans("1. f3 e5 2. g4+ Qh4 *"),
        ["f3", "e5", "g4", "Qh4#"]
    );
    assert_eq!(
        parse_sans("1. e4 e5 2. Ngf3 Nc6 3. Bc4!? Nf6 4. 0-0 Nxe4 5. Re1 d5 6. Rxe4 de4 *"),
        ["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6", "O-O", "Nxe4", "Re1", "d5", "Rxe4", "dxe4"]
    );
}

#[test]
fn test_castling_rights() {
    assert_eq!(
        parse_sans("1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5 4. O-O O-O *"),
        ["e4", "e5", "Nf3", "Nf6", "Bc4", "Bc5", "O-O", "O-O"]
    );
    // Like SCID, castling after the king or rook has moved and returned is
    // played, with a warning.
    for movetext in [
        "1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5 4. Ke2 Ke7 5. Ke1 Ke8 6. O-O *",
        "1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5 4. Rg1 Rg8 5. Rh1 Rh8 6. O-O *",
    ] {
        let game = parse_single_game(&pgn_game("", movetext)).unwrap();
        assert_eq!(sans(&game).last().map(String::as_str), Some("O-O"));
        assert_eq!(
            warning_kinds(&game),
            [PgnWarningKind::CastlingWithoutRight {
                text: "O-O".to_string()
            }]
        );
    }
    // Castling through an attacked square.
    assert_illegal(
        "[FEN \"4k3/8/8/8/8/8/5r2/4K2R w K - 0 1\"]",
        "1. O-O *",
        "O-O",
    );
}

#[test]
fn test_en_passant() {
    assert_eq!(
        parse_sans("1. e4 a6 2. e5 d5 3. exd6 *"),
        ["e4", "a6", "e5", "d5", "exd6"]
    );
    // The right to capture en passant expires after one move.
    assert_illegal("", "1. e4 a6 2. e5 d5 3. a3 h6 4. exd6 *", "exd6");
    // Capturing would expose the king to the rook on h5.
    let tags = "[FEN \"4k3/2p5/8/KP5r/8/8/8/8 b - - 0 1\"]";
    assert_illegal(tags, "1... c5 2. bxc6 *", "bxc6");
    let tags = "[FEN \"4k3/2p5/8/KP6/8/8/8/8 b - - 0 1\"]";
    assert_eq!(
        sans(&parse_single_game(&pgn_game(tags, "1... c5 2. bxc6 *")).unwrap()),
        ["c5", "bxc6"]
    );
}

#[test]
fn test_illegal_and_ambiguous_moves() {
    // Moves that expose the king, pass through a piece, or can't reach
    // their square.
    assert_illegal("", "1. e4 e5 2. d3 Bb4+ 3. Nc3 Nf6 4. Nb5 *", "Nb5");
    assert_illegal("", "1. e4 e5 2. Ke2 Qh4 3. Kf3 d6 4. Kg4 *", "Kg4");
    assert_illegal("", "1. Ra3 *", "Ra3");
    assert_illegal("", "1. Nd4 *", "Nd4");
    // Both knights can reach d2.
    assert_illegal("", "1. Nf3 Nf6 2. d3 d6 3. Nd2 *", "Nd2");
}

#[test]
fn test_null_moves() {
    assert_eq!(parse_sans("1. e4 -- 2. d4 Z0 3. Nf3 null *").len(), 6);
    // A null move can't leave the king in check.
    assert_illegal("", "1. e4 e5 2. Qh5 Nc6 3. Qxf7+ -- *", "--");
}

#[test]
fn test_fen_setup() {
    let tags = "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/4p3/4K3 b - - 3 40\"]";
    let game = parse_single_game(&pgn_game(tags, "40... Kd7 41. Kxe2 *")).unwrap();
    let start = game.start_position.as_ref().unwrap();
    assert_eq!(start.turn(), Color::Black);
    assert_eq!(start.fullmoves().get(), 40);
    assert_eq!(sans(&game), ["Kd7", "Kxe2"]);
    let pgn = game.to_pgn();
    assert!(pgn.contains("[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/4p3/4K3 b - - 3 40\"]\n"));
    assert_eq!(pgn.matches("[SetUp").count(), 1);
    assert!(pgn.contains("\n40... Kd7 41. Kxe2\n"), "{pgn}");

    // A FEN without SetUp still sets the position, as in SCID.
    let game = parse_single_game(&pgn_game(
        "[FEN \"4k3/8/8/8/8/8/8/R3K3 w Q - 0 1\"]",
        "1. O-O-O *",
    ))
    .unwrap();
    assert_eq!(sans(&game), ["O-O-O"]);

    // Lichess marks standard games from a FEN as "From Position".
    let tags = "[Variant \"From Position\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w - - 0 1\"]";
    assert!(parse_single_game(&pgn_game(tags, "1. Kd2 *")).is_ok());
}

#[test]
fn test_invalid_setups() {
    for fen in [
        "not a fen",
        "8/8/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/4K2P w - - 0 1",
    ] {
        let tags = format!("[SetUp \"1\"]\n[FEN \"{fen}\"]");
        assert!(
            matches!(
                parse_single_game(&pgn_game(&tags, "*")),
                Err(Error::InvalidFen { .. })
            ),
            "{fen}"
        );
    }
    for variant in ["Chess960", "Crazyhouse"] {
        let tags = format!("[Variant \"{variant}\"]");
        assert!(matches!(
            parse_single_game(&pgn_game(&tags, "1. e4 *")),
            Err(Error::UnsupportedVariant { .. })
        ));
    }
}

#[test]
fn test_variations_start_before_the_varied_move() {
    let game = parse_single_game(&pgn_game(
        "",
        "1. e4 e5 (1... c5 2. Nf3 (2. c3 d5) d6) (1... e6 2. d4) 2. Nf3 *",
    ))
    .unwrap();
    assert_eq!(sans(&game), ["e4", "e5", "Nf3"]);
    let e5 = game.moves[game.first_move.unwrap()].next.unwrap();
    let e5 = game.moves[e5].next.unwrap();
    assert_eq!(game.moves[e5].san, "e5");
    assert_eq!(game.moves[e5].num_variations, 2);

    for movetext in [
        "(1. d4) 1. e4 *",
        "1. e4 (1... e5) *",
        "1. e4 (1. d4 *",
        "1. e4 ) *",
    ] {
        assert!(
            parse_single_game(&pgn_game("", movetext)).is_err(),
            "{movetext}"
        );
    }
}

const VALID: &str = "[Event \"Valid\"]\n\n1. e4 e5 1-0\n";
const ILLEGAL_MOVE: &str = "[Event \"Illegal\"]\n\n1. e4 e5 2. Ke3 1-0\n";
const BAD_TAG: &str = "[Event \"Bad tag]\n[Site \"?\"]\n\n1. d4 d5 1-0\n";

#[test]
fn test_parser_skips_failed_games() {
    for bad in [ILLEGAL_MOVE, BAD_TAG] {
        let pgn = [VALID, bad, VALID].join("\n");
        let results: Vec<_> = PgnParser::new(&pgn).collect();
        assert_eq!(results.len(), 3, "{bad}");
        assert!(results[0].is_ok());
        assert!(matches!(results[1], Err(Error::PgnGame { number: 2, .. })));
        assert_eq!(results[2].as_ref().unwrap().event, "Valid");

        // parse_pgn reports the failed game instead of dropping it.
        assert!(matches!(
            parse_pgn(&pgn),
            Err(Error::PgnGame { number: 2, .. })
        ));
    }

    // A failed first or last game.
    let results: Vec<_> = PgnParser::new(&[ILLEGAL_MOVE, VALID].join("\n")).collect();
    assert!(results[0].is_err() && results[1].is_ok() && results.len() == 2);
    let results: Vec<_> = PgnParser::new(&[VALID, ILLEGAL_MOVE].join("\n")).collect();
    assert!(results[0].is_ok() && results[1].is_err() && results.len() == 2);
}

#[test]
fn test_parser_handles_crlf_and_missing_results() {
    let pgn = [VALID, ILLEGAL_MOVE, VALID]
        .join("\n")
        .replace('\n', "\r\n");
    let results: Vec<_> = PgnParser::new(&pgn).collect();
    assert_eq!(results.len(), 3);
    assert!(results[0].is_ok() && results[1].is_err() && results[2].is_ok());

    // A game without a result ends at the next game's tags.
    let pgn = "[Event \"A\"]\n\n1. e4 e5\n[Event \"B\"]\n\n1. d4 *\n";
    let games = parse_pgn(pgn).unwrap();
    assert_eq!(games.len(), 2);
    assert_eq!(sans(&games[0]), ["e4", "e5"]);
}

#[test]
fn test_malformed_input_does_not_panic() {
    for input in [
        "",
        "\u{feff}",
        "[",
        "[Event",
        "[Event \"x",
        "{",
        "(",
        ")",
        "1.",
        "1. e4 (",
        "1. e4 {",
        "$",
        "$999",
        "e9",
        "Qxz1",
        "O-O-O-O",
        "[FEN \"\"]\n\n*",
        "]]]] }}}} [[[[",
        "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 ((((",
    ] {
        let _ = PgnParser::new(input).collect::<Vec<_>>();
        let _ = parse_single_game(input);
    }
}

/// The events of the games the parser yields, or "error" for a failed game.
fn events(pgn: &str) -> Vec<String> {
    PgnParser::new(pgn)
        .map(|result| match result {
            Ok(game) => game.event,
            Err(_) => "error".to_string(),
        })
        .collect()
}

/// The events of the games the parser yields from `pgn` read `size` bytes
/// at a time, or "error" for a failed game.
fn events_chunked(pgn: &str, size: usize) -> Vec<String> {
    PgnParser::from_reader(Chunked {
        bytes: pgn.as_bytes().to_vec(),
        pos: 0,
        size,
    })
    .map(|result| match result {
        Ok(game) => game.event,
        Err(_) => "error".to_string(),
    })
    .collect()
}

#[test]
fn test_broken_last_tag_keeps_the_next_game() {
    let good = "[Event \"Good\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";
    for broken in [
        // A missing closing quote.
        "[Event \"Broken]\n\n1. d4 d5 *\n",
        // A missing closing bracket.
        "[Event \"Broken\"\n\n1. d4 d5 *\n",
        // A missing value.
        "[Event\n\n1. d4 d5 *\n",
    ] {
        let pgn = [broken, good].join("\n");
        assert_eq!(events(&pgn), ["error", "Good"], "{broken}");
        assert_eq!(events(&pgn.replace('\n', "\r\n")), ["error", "Good"]);
    }
    // A tag value can't continue onto the next line.
    assert!(matches!(
        parse_single_game("[Event \"Broken\n\"]\n\n*\n"),
        Err(Error::Parse { line: 1, .. })
    ));
}

#[test]
fn test_recovery_finds_indented_tags() {
    for indent in ["  ", "\t", " \t "] {
        let pgn = [
            format!("{indent}[Event \"First\"]\n\n1. e4 e5 1-0\n"),
            format!("{indent}[Event \"Illegal\"]\n\n1. Ke3 *\n"),
            format!("{indent}[Event \"Last\"]\n{indent}[Result \"1-0\"]\n\n1. d4 d5 1-0\n"),
        ]
        .join("\n");
        assert_eq!(events(&pgn), ["First", "error", "Last"], "{indent:?}");

        // A game without a result ends at indented tags too.
        let pgn = format!("{indent}[Event \"A\"]\n\n1. e4 e5\n{indent}[Event \"B\"]\n\n1. d4 *\n");
        assert_eq!(events(&pgn), ["A", "B"], "{indent:?}");
    }
}

#[test]
fn test_recovery_skips_line_comments() {
    let good = "[Event \"Good\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";
    for comment in ["; this brace is ordinary line-comment text: {", "% note {"] {
        let pgn = format!("[Event \"Bad\"]\n\n1. Ke3 *\n{comment}\n\n{good}");
        assert_eq!(events(&pgn), ["error", "Good"], "{comment}");
        assert_eq!(events(&pgn.replace('\n', "\r\n")), ["error", "Good"]);
    }
}

#[test]
fn test_recovery_after_non_tag_line_keeps_next_game() {
    // A line starting with `[` that isn't a tag ends the failed header:
    // the next well-formed tag starts a new game (#157).
    let pgn = "[Note: see below]\n[Event \"Actual\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error", "Actual"]);
    // A malformed line followed by a blank line, which works already.
    let pgn = "[Note: see below]\n\n[Event \"Actual\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error", "Actual"]);
}

#[test]
fn test_recovery_after_malformed_tag_skips_remaining_tags() {
    // A malformed tag doesn't end the failed header: its remaining tags
    // are the failed game's own, and are skipped with it (#157).
    // A missing opening quote.
    let pgn = "[Event \"Bad\"]\n[Site unquoted]\n[White \"W\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A missing value.
    let pgn = "[Event \"Bad\"]\n[Site]\n[White \"W\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A missing value as the first tag, with remaining tags.
    let pgn = "[Site]\n[White \"W\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A variant tag before the malformed tag is lost with the header: the
    // remainder isn't accepted as standard chess.
    let pgn = "[Variant \"Chess960\"]\n[Site unquoted]\n[White \"W\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
}

#[test]
fn test_recovery_after_malformed_multiword_tag_skips_remaining_tags() {
    // A malformed tag in an established header doesn't end it: word count
    // or quote placement alone must not reopen its remaining tags as a new
    // game (#157).
    let good = "[Event \"Next\"]\n\n1. e4 *\n";
    for broken in [
        // Missing quotes around a multiword value.
        "[Event \"Bad\"]\n[Site New York]\n[White \"W\"]\n\n1. e4 *\n",
        // Missing whitespace before a quoted value.
        "[Event \"Bad\"]\n[Site\"Paris\"]\n[White \"W\"]\n\n1. e4 *\n",
        // A variant tag before the malformed tag is lost with the header:
        // the remainder isn't accepted as standard chess.
        "[Variant \"Chess960\"]\n[Site New York]\n[White \"W\"]\n\n1. e4 *\n",
    ] {
        assert_eq!(events(broken), ["error"], "{broken}");
        // The next game after the failed one is still imported.
        assert_eq!(
            events(&[broken, good].join("\n")),
            ["error", "Next"],
            "{broken}"
        );
        // CRLF line endings.
        assert_eq!(events(&broken.replace('\n', "\r\n")), ["error"], "{broken}");
        assert_eq!(
            events(&[broken, good].join("\n").replace('\n', "\r\n")),
            ["error", "Next"],
            "{broken}"
        );
        // Reads as small as one byte.
        assert_eq!(events_chunked(broken, 1), ["error"], "{broken}");
        assert_eq!(
            events_chunked(&[broken, good].join("\n"), 1),
            ["error", "Next"],
            "{broken}"
        );
    }
}

#[test]
fn test_recovery_after_malformed_first_tag_skips_remaining_tags() {
    // A malformed first tag doesn't end the failed header either: word
    // count or quote placement alone must not reopen its remaining tags
    // as a new game (#157).
    let good = "[Event \"Next\"]\n\n1. e4 *\n";
    for broken in [
        // Missing quotes around a multiword value, as the first tag.
        "[Event World Championship]\n[Site \"S\"]\n\n1. e4 *\n",
        // Missing whitespace before a quoted value, as the first tag.
        "[Event\"Bad\"]\n[Site \"S\"]\n\n1. e4 *\n",
        // A multiword value on another Seven Tag Roster tag, as the
        // first tag.
        "[Site New York]\n[White \"W\"]\n\n1. d4 d5 *\n",
        // The same malformed first tags after a bracketed note: the
        // recovery lookahead classifies them the same way.
        "[Note: see below]\n[Event World Championship]\n[Site \"S\"]\n\n1. e4 *\n",
        "[Note: see below]\n[Event\"Bad\"]\n[Site \"S\"]\n\n1. e4 *\n",
    ] {
        assert_eq!(events(broken), ["error"], "{broken}");
        // The next game after the failed one is still imported.
        assert_eq!(
            events(&[broken, good].join("\n")),
            ["error", "Next"],
            "{broken}"
        );
        // CRLF line endings.
        assert_eq!(events(&broken.replace('\n', "\r\n")), ["error"], "{broken}");
        assert_eq!(
            events(&[broken, good].join("\n").replace('\n', "\r\n")),
            ["error", "Next"],
            "{broken}"
        );
        // Reads as small as one byte.
        assert_eq!(events_chunked(broken, 1), ["error"], "{broken}");
        assert_eq!(
            events_chunked(&[broken, good].join("\n"), 1),
            ["error", "Next"],
            "{broken}"
        );
    }
}

#[test]
fn test_recovery_after_broken_header_keeps_nothing() {
    // A broken tag after the header ended starts a broken header: its
    // remaining tags and moves are the failed game's (#157).
    let pgn = "[Note: see below]\n[Event \"Bad tag]\n[Site \"S\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // The next game after the broken header is still imported.
    let pgn =
        "[Note: see below]\n[Event \"Bad tag]\n[Site \"S\"]\n\n1. d4 d5 *\n[Event \"Next\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error", "Next"]);
}

#[test]
fn test_recovery_after_broken_tag_with_unicode_or_custom_name() {
    // A broken tag is recognized by how far the tag parser gets over
    // its line, so a name the parser reads — any characters but
    // whitespace or `]`, as tag names are read — counts, not only an
    // ASCII one (#157).
    // A Unicode name inside a header: the whole failed game is
    // skipped, not revived as a standard-chess fragment.
    let pgn = "[Variant \"Chess960\"]\n[Évaluation \"broken]\n[Site \"S\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A punctuated name inside a header.
    let pgn = "[Event \"Bad\"]\n[Engine-Name \"broken]\n[Site \"S\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A Unicode name missing its quotes, inside a header.
    let pgn = "[Event \"Bad\"]\n[Évaluation unquoted]\n[Site \"S\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A broken Unicode-named tag after a non-tag line, in the recovery
    // lookahead: it starts a broken header, as an ASCII-named one does.
    let pgn = "[Note: see below]\n[Évaluation \"broken]\n[Site \"S\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // A broken punctuated-name tag after a non-tag line.
    let pgn = "[Note: see below]\n[Engine-Name \"broken]\n[Site \"S\"]\n\n1. d4 d5 *\n";
    assert_eq!(events(pgn), ["error"]);
    // The next game after the broken header is still imported.
    let pgn =
        "[Note: see below]\n[Évaluation \"broken]\n[Site \"S\"]\n\n1. d4 d5 *\n[Event \"Next\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error", "Next"]);
}

#[test]
fn test_game_without_result_ends_at_whitespace_indented_tags() {
    // A tag line indented with whitespace other than spaces and tabs ends
    // a game without a result, as text before a game allows any whitespace
    // before `[` (#157).
    for indent in ["\u{b}", "\u{c}", " \u{b} "] {
        let pgn = format!("[Event \"E\"]\n\n1.e4\n{indent}[Event \"B\"]\n\n1.d4 *\n");
        assert_eq!(events(&pgn), ["E", "B"], "{indent:?}");
    }
    // The first game reports its missing result.
    let games = parse_pgn("[Event \"E\"]\n\n1.e4\n\u{b}[Event \"B\"]\n\n1.d4 *\n").unwrap();
    assert_eq!(games.len(), 2);
    assert_eq!(
        warning_kinds(&games[0]),
        [PgnWarningKind::MissingResult { tag: None }]
    );
}

#[test]
fn test_tag_pairs_may_span_lines() {
    for event in [
        "[Event\n \"Good\"]",
        "[Event \"Good\"\n]",
        "[\nEvent\n\"Good\"\n]",
    ] {
        let pgn = format!("{event}\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n");
        for pgn in [pgn.clone(), pgn.replace('\n', "\r\n")] {
            let games = parse_pgn(&pgn).unwrap();
            assert_eq!(games.len(), 1, "{event:?}");
            assert_eq!(games[0].event, "Good", "{event:?}");
            assert_eq!(games[0].result, GameResult::White, "{event:?}");
        }
    }
}

#[test]
fn test_annotated_null_moves() {
    // Like SCID, `--+` is the symbol for a crushing advantage for Black
    // (NAG 21), not a null move.
    assert_eq!(
        parse_sans("1. Z0! null? 2. e4 --+ 3. -- #?! *"),
        ["--", "--", "e4", "--"]
    );
    assert_illegal("", "1. e4 e5 2. Qh5 Nc6 3. Qxf7+ --! *", "--!");
}

#[test]
fn test_unsupported_variant_after_many_tags() {
    let custom: String = (0..40).map(|i| format!("[Custom{i} \"x\"]\n")).collect();
    let variant = "[Variant \"Chess960\"]";
    for tags in [format!("{custom}{variant}"), format!("{variant}\n{custom}")] {
        let pgn = format!("[Event \"Test\"]\n{tags}\n\n1. e4 *\n");
        assert!(
            matches!(
                parse_single_game(&pgn),
                Err(Error::UnsupportedVariant { ref variant, .. }) if variant == "Chess960"
            ),
            "{tags}"
        );
        let next = "[Event \"Next\"]\n\n1. d4 *\n";
        assert_eq!(events(&format!("{pgn}\n{next}")), ["error", "Next"]);
    }
}

#[test]
fn test_largest_fen_move_number() {
    let tags = "[FEN \"4k3/8/8/8/8/8/8/4K3 b - - 0 4294967295\"]";
    let game = parse_single_game(&pgn_game(tags, "4294967295... Kd7 4294967296. Ke2 *")).unwrap();
    assert_eq!(sans(&game), ["Kd7", "Ke2"]);
    assert!(
        game.to_pgn()
            .contains("\n4294967295... Kd7 4294967296. Ke2\n"),
        "{}",
        game.to_pgn()
    );
}

#[test]
fn test_delimiters_attached_to_moves() {
    for movetext in [
        "1. e4; comment\n e5 *",
        "1. e4$1 e5 *",
        "1. e4 e5*",
        "1. e4{c}e5 *",
    ] {
        assert_eq!(parse_sans(movetext), ["e4", "e5"], "{movetext:?}");
        let pgn = pgn_game("", movetext).replace('\n', "\r\n");
        assert_eq!(sans(&parse_single_game(&pgn).unwrap()), ["e4", "e5"]);
    }
    assert_eq!(parse_sans("1. e4*"), ["e4"]);
}

/// The main line's SAN, every NAG in it, the result, and the warnings,
/// without line numbers.
fn summary(game: &Game) -> String {
    let mut nags = Vec::new();
    let mut idx = game.first_move;
    while let Some(i) = idx {
        nags.extend(game.moves[i].nags.iter().map(|nag| format!("${nag}")));
        idx = game.moves[i].next;
    }
    let warnings: Vec<String> = game.warnings.iter().map(|w| w.kind.to_string()).collect();
    format!(
        "{} | {} | {} | {}",
        sans(game).join(" "),
        nags.join(" "),
        game.result,
        warnings.join("; ")
    )
}

/// The reason a game failed.
fn failure(error: &Error) -> String {
    match error {
        Error::PgnGame { source, .. } => failure(source),
        Error::PgnMove { san, source, .. } => format!("error: {san}: {source}"),
        other => format!("error: {other}"),
    }
}

/// Each game in `tests/data/notation.pgn` is a case in `docs/COMPATIBILITY.md`,
/// named by its `Event` tag. The document records how SCID reads the same
/// file.
#[test]
fn test_notation_fixture() {
    let castled = "\"O-O\" castles without the castling right";
    let expected = [
        ("A1 castling with zeros or lowercase", "e4 e5 Nf3 Nf6 Bc4 Bc5 O-O O-O |  | * | ".to_string()),
        ("A2 pawn prefix", "e4 e5 |  | * | ".into()),
        ("A3 missing or extra capture sign", "e4 d5 exd5 Qxd5 Nc3 |  | * | ".into()),
        ("A4 pawn coordinates", "e4 e5 |  | * | ".into()),
        ("A5 null moves", "e4 -- -- -- d4 |  | * | ".into()),
        (
            "A5b null move in check",
            "error: --: Invalid move: a null move is illegal in check in k7/8/8/8/8/8/4r3/4K3 w - - 0 1"
                .into(),
        ),
        ("A6 check and mate signs", "e4 e5 Bc4 Nc6 Qh5 Nf6 Qxf7# |  | * | ".into()),
        ("A7 move numbers without dots", "e4 e5 Nf3 |  | * | ".into()),
        ("A8 double check sign", "e4 f6 d4 g5 Qh5# |  | * | ".into()),
        ("1a pawn capture without a rank", "e4 d5 exd5 |  | * | ".into()),
        ("1b pawn capture without a rank, with x", "e4 d5 exd5 |  | * | ".into()),
        ("1c pawn capture without a rank, en passant", "exd6 |  | * | ".into()),
        ("2 ambiguous pawn capture without a rank", "error: ed: ambiguous san".into()),
        ("3 colon for a capture", "e4 d5 exd5 Qxd5 |  | * | ".into()),
        ("4 hyphen between squares", "e4 e5 Nf3 Nc6 |  | * | ".into()),
        ("5 coordinate piece moves", "Nf3 Nf6 |  | * | ".into()),
        ("6a king moves two squares", "e4 e5 Nf3 Nf6 Bc4 Bc5 O-O O-O |  | * | ".into()),
        ("6b king coordinate castling", "e4 e5 Nf3 Nf6 Bc4 Bc5 O-O O-O |  | * | ".into()),
        ("6c king moves two squares without the castling right", "error: Kg1: illegal san".into()),
        ("7a promotion with no piece", "a8=Q+ |  | * | ".into()),
        ("7b capture promotion with no piece", "axb8=Q+ |  | * | ".into()),
        ("7c coordinate promotion with no piece", "error: a7a8: illegal uci".into()),
        ("8a lowercase promotion piece", "a8=Q+ |  | * | ".into()),
        ("8b lowercase coordinate promotion", "a8=Q+ |  | * | ".into()),
        ("8c lowercase capture promotion without a rank", "axb8=N |  | * | ".into()),
        ("8d lowercase bishop promotion", "a8=B |  | * | ".into()),
        ("8e lowercase coordinate bishop promotion", "a8=B |  | * | ".into()),
        ("9 lowercase piece after equals sign", "a8=N |  | * | ".into()),
        ("10a capture promotion without a rank", "axb8=Q+ |  | * | ".into()),
        ("10b capture promotion without a rank or equals sign", "axb8=Q+ |  | * | ".into()),
        ("11a en passant marker attached", "exd6 |  | * | ".into()),
        ("11b en passant marker after the move", "exd6 |  | * | ".into()),
        ("12 lowercase piece letter", "e4 e5 |  | * | skipped unknown text \"nf3\"".into()),
        ("13 lowercase b for a bishop", "error: bc4: illegal san".into()),
        ("14 castling without dashes", "O-O-O O-O |  | * | ".into()),
        ("15 castling with zeros and no dashes", "O-O-O O-O |  | * | ".into()),
        (
            "16a castling after the king moved",
            format!("e4 e5 Nf3 Nf6 Bc4 Bc5 Ke2 Ke7 Ke1 Ke8 O-O O-O |  | * | {castled}; {castled}"),
        ),
        (
            "16b castling after the rook moved",
            format!("e4 e5 Nf3 Nf6 Bc4 Bc5 Rg1 Rg8 Rh1 Rh8 O-O |  | * | {castled}"),
        ),
        (
            "16c queenside castling without the right in the FEN",
            "O-O-O |  | * | \"O-O-O\" castles without the castling right".into(),
        ),
        (
            "16d castling without the right in a variation",
            format!("e4 e5 Nf3 Nf6 Bc4 Bc5 Ke2 Ke7 Ke1 Ke8 d3 d6 |  | * | {castled}"),
        ),
        ("18a castling with no rook", "error: O-O: illegal san".into()),
        ("18b queenside castling with no rook", "error: O-O-O: illegal san".into()),
        ("19 castling through check", "error: O-O: illegal san".into()),
        (
            "20a kingside castling when only queenside is legal",
            "O-O-O |  | * | read \"O-O\" as O-O-O because only queenside castling is legal".into(),
        ),
        ("20b queenside castling when only kingside is legal", "error: O-O-O: illegal san".into()),
        ("21a annotation symbols attached", "e4 e5 Nf3 Nc6 Bb5 a6 | $1 $2 $3 $4 $5 $6 | * | ".into()),
        (
            "21b annotation symbols after the move",
            "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O Be7 | $1 $2 $14 $15 $16 $17 $18 $19 $10 $13 | * | ".into(),
        ),
        (
            "21c other annotation symbols",
            "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 | $14 $15 $20 $21 $40 $41 $44 $44 | * | ".into(),
        ),
        ("21d annotation symbols after check", "e4 e5 Bc4 Nc6 Qh5 Nf6 Qxf7# | $1 | * | ".into()),
        (
            "22a annotation symbols attached by equals or hyphen",
            "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 | $15 $10 $19 $17 | * | ".into(),
        ),
        ("22b several annotation symbols attached", "e4 e5 | $3 $18 | * | ".into()),
        (
            "22c symbols starting with two hyphens or an arrow attached",
            "e4 e5 Nf3 Nc6 | $21 $41 | * | ".into(),
        ),
        ("23 tilde attached", "e4 e5 | $13 | * | ".into()),
        ("24 letter symbols", "e4 e5 Nf3 Nc6 | $146 $201 $144 | * | ".into()),
        (
            "25a unknown symbols",
            "e4 e5 Nf3 Nc6 |  | * | skipped unknown text \"zz\"; skipped unknown text \"/\\\\\"; skipped unknown text \"Diagram\"".into(),
        ),
        ("25b piece letter on its own", "e4 e5 |  | * | skipped unknown text \"B\"".into()),
        (
            "25c word that starts like a null move",
            "e4 e5 |  | * | skipped unknown text \"nullify\"".into(),
        ),
        ("26a result 1:0", "e4 e5 |  | 1-0 | ".into()),
        ("26b result 0:1", "e4 e5 |  | 0-1 | ".into()),
        ("26c result 1/2", "e4 e5 |  | 1/2-1/2 | ".into()),
        ("26d result 1/2:1/2", "e4 e5 |  | 1/2-1/2 | ".into()),
        (
            "27a result differs from the tag",
            "e4 e5 |  | 0-1 | the result 0-1 after the moves replaces the Result tag 1-0".into(),
        ),
        (
            "27b unknown result with a result tag",
            "e4 e5 |  | * | the result * after the moves replaces the Result tag 1-0".into(),
        ),
        ("27c result with no result tag", "e4 e5 |  | 1-0 | ".into()),
        (
            "27d unrecognized result tag and unknown result",
            "e4 e5 |  | * | ".into(),
        ),
        (
            "28a no result before the next game",
            "e4 e5 |  | 1-0 | the moves don't end with a result, so the Result tag 1-0 is used".into(),
        ),
        (
            "28c no result and no result tag",
            "e4 e5 |  | * | the moves don't end with a result, and there is no Result tag".into(),
        ),
        ("29 move that can't be read", "error: Nf6: illegal san".into()),
        ("30 SetUp without FEN", "e4 |  | * | ".into()),
        (
            "31a FEN castling rights that don't fit",
            "Kd1 |  | * | dropped castling rights \"KQkq\" from the FEN because they don't fit the position".into(),
        ),
        (
            "31b FEN en passant square that doesn't fit",
            "Kd1 |  | * | dropped en passant square e3 from the FEN because no pawn could have just moved past it".into(),
        ),
        ("31c FEN en passant square with no capture", "Kd7 |  | * | ".into()),
        ("32 Variant tag", "error: Unsupported variant: Chess960".into()),
        (
            "28b no result at the end of the input",
            "e4 e5 |  | 0-1 | the moves don't end with a result, so the Result tag 0-1 is used".into(),
        ),
    ];

    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/notation.pgn");
    let pgn = std::fs::read_to_string(path).unwrap();
    let events = pgn
        .lines()
        .filter_map(|line| line.strip_prefix("[Event \"")?.strip_suffix("\"]"));
    let actual: Vec<(String, String)> = events
        .zip(PgnParser::new(&pgn))
        .map(|(event, result)| {
            let outcome = match result {
                Ok(game) => {
                    assert_eq!(game.event, event);
                    summary(&game)
                }
                Err(e) => failure(&e),
            };
            (event.to_string(), outcome)
        })
        .collect();
    let expected: Vec<(String, String)> = expected
        .into_iter()
        .map(|(event, outcome)| (event.to_string(), outcome))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn test_annotation_symbols_match_nags() {
    // Where a NAG attaches is #38; a symbol attaches like its `$n`.
    for (symbols, nags) in [
        (
            "1. e4! e5? 2. Nf3!! Nc6?? 3. Bb5!? a6?! *",
            "1. e4 $1 e5 $2 2. Nf3 $3 Nc6 $4 3. Bb5 $5 a6 $6 *",
        ),
        (
            "1. e4 += e5 =+ 2. Nf3 +/- Nc6 -/+ 3. Bb5 +- a6 -+ 4. Ba4 = Nf6 ~ *",
            "1. e4 $14 e5 $15 2. Nf3 $16 Nc6 $17 3. Bb5 $18 a6 $19 4. Ba4 $10 Nf6 $13 *",
        ),
        (
            "1. e4=+ e5 2. Nf3= Nc6 3. Bb5-+ *",
            "1. e4 $15 e5 2. Nf3 $10 Nc6 3. Bb5 $19 *",
        ),
        ("1. e4~ e5 2. Qh5!!+- *", "1. e4 $13 e5 2. Qh5 $3 $18 *"),
        (
            "1. e4 N e5 D 2. Nf3 R *",
            "1. e4 $146 e5 $201 2. Nf3 $144 *",
        ),
    ] {
        let read = |movetext| {
            let game = parse_single_game(&pgn_game("", movetext)).unwrap();
            let nags: Vec<Vec<u8>> = game.moves.iter().map(|node| node.nags.clone()).collect();
            (sans(&game), nags)
        };
        assert_eq!(read(symbols), read(nags), "{symbols}");
    }
}

#[test]
fn test_words_that_start_like_a_null_move_are_skipped() {
    let game = parse_single_game(&pgn_game("", "1. e4 nullify e5 2. Nf3 *")).unwrap();
    assert_eq!(sans(&game), ["e4", "e5", "Nf3"]);
    assert_eq!(
        warning_kinds(&game),
        [PgnWarningKind::UnknownText {
            text: "nullify".to_string()
        }]
    );
}

#[test]
fn test_warnings_name_the_game_and_line() {
    let pgn = "[Event \"First\"]\n\n1. e4 *\n\n[Event \"Second\"]\n\n1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5\n4. Ke2 Ke7 5. Ke1 Ke8\n6. O-O zz *\n";
    let games: Vec<Game> = PgnParser::new(pgn).map(Result::unwrap).collect();
    assert!(games[0].warnings.is_empty());
    let warnings: Vec<String> = games[1].warnings.iter().map(ToString::to_string).collect();
    assert_eq!(
        warnings,
        [
            "PGN game 2, line 9: \"O-O\" castles without the castling right",
            "PGN game 2, line 9: skipped unknown text \"zz\"",
        ]
    );

    // The FEN warning names the FEN tag's line.
    let pgn = "[Event \"x\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w K - 0 1\"]\n\n1. Kd1 *\n";
    let game = parse_single_game(pgn).unwrap();
    assert_eq!(
        game.warnings[0].to_string(),
        "PGN game 1, line 2: dropped castling rights \"K\" from the FEN because they don't fit the position"
    );
}

#[test]
fn test_rejected_game_reports_only_its_error() {
    let pgn = "[Event \"x\"]\n\n1. e4 zz e5 2. Nf6 *\n\n[Event \"y\"]\n\n1. d4 *\n";
    let results: Vec<_> = PgnParser::new(pgn).collect();
    assert!(matches!(results[0], Err(Error::PgnGame { number: 1, .. })));
    let next = results[1].as_ref().unwrap();
    assert_eq!(next.event, "y");
    assert!(next.warnings.is_empty());
}

/// The first node, in the order the moves were read, that plays `san`.
fn node<'a>(game: &'a Game, san: &str) -> &'a scidtopgn::MoveNode {
    game.moves
        .iter()
        .find(|node| node.san == san)
        .unwrap_or_else(|| panic!("no move {san}"))
}

/// The comment on the start marker of the move `san`'s first variation.
fn variation_comment<'a>(game: &'a Game, san: &str) -> Option<&'a str> {
    let start = node(game, san).var_child.expect("a variation");
    game.moves[start].comment.as_deref()
}

fn parse_movetext(movetext: &str) -> Game {
    parse_single_game(&pgn_game("", movetext)).unwrap()
}

#[test]
fn test_annotations_attach_to_the_move_they_follow() {
    let game = parse_movetext("1. e4 $1 e5 {after e5} 2. Nf3 $2 *");
    assert_eq!(node(&game, "e4").nags, [1]);
    assert_eq!(node(&game, "e4").comment, None);
    assert!(node(&game, "e5").nags.is_empty());
    assert_eq!(node(&game, "e5").comment.as_deref(), Some("after e5"));
    assert_eq!(node(&game, "Nf3").nags, [2]);
}

#[test]
fn test_annotations_in_variations() {
    let game = parse_movetext(
        "1. e4 e5 (1... c5 $1 {Sicilian} (1... e6 ? $14)) (1... d5 {Scandinavian}) 2. Nf3 *",
    );
    assert_eq!(node(&game, "c5").nags, [1]);
    assert_eq!(node(&game, "c5").comment.as_deref(), Some("Sicilian"));
    assert_eq!(node(&game, "e6").nags, [2, 14]);
    assert_eq!(node(&game, "d5").comment.as_deref(), Some("Scandinavian"));
    assert!(node(&game, "e5").nags.is_empty());
    assert_eq!(node(&game, "e5").comment, None);
}

#[test]
fn test_comments_before_the_first_move() {
    let game = parse_movetext("{Intro} 1. e4 ({Or} 1. d4) *");
    let start = game.first_move.unwrap();
    assert_eq!(game.moves[start].comment.as_deref(), Some("Intro"));
    assert_eq!(variation_comment(&game, "e4"), Some("Or"));
    assert_eq!(node(&game, "d4").comment, None);

    // Unlike SCID, a brace comment between tags is ignored.
    let game =
        parse_single_game("[Event \"x\"]\n{between}\n[Site \"y\"]\n\n{Intro} 1. e4 *\n").unwrap();
    assert_eq!(game.site, "y");
    let start = game.first_move.unwrap();
    assert_eq!(game.moves[start].comment.as_deref(), Some("Intro"));
}

#[test]
fn test_annotations_after_a_variation_attach_to_the_varied_move() {
    let game = parse_movetext("1. e4 (1. d4) $1 {King's pawn} e5 *");
    assert_eq!(node(&game, "e4").nags, [1]);
    assert_eq!(node(&game, "e4").comment.as_deref(), Some("King's pawn"));
    assert!(node(&game, "d4").nags.is_empty());
}

#[test]
fn test_comments_after_one_move_are_joined() {
    for (movetext, expected) in [
        ("1. e4 {a} {b} *", "a b"),
        ("1. e4 {a }{b} *", "a b"),
        ("1. e4 {}{b} *", "b"),
        ("1. e4 {a} $1 {b} {c} *", "a b c"),
    ] {
        let game = parse_movetext(movetext);
        assert_eq!(
            node(&game, "e4").comment.as_deref(),
            Some(expected),
            "{movetext}"
        );
    }
    let game = parse_movetext("{a} {b} 1. e4 ({c} {d} 1. d4) *");
    let start = game.first_move.unwrap();
    assert_eq!(game.moves[start].comment.as_deref(), Some("a b"));
    assert_eq!(variation_comment(&game, "e4"), Some("c d"));
}

#[test]
fn test_nags_before_the_first_move_are_dropped() {
    let game = parse_movetext("$1 ! 1. e4 ($2 1. d4 $3) $0 e5 *");
    let nags: Vec<(String, Vec<u8>)> = game
        .moves
        .iter()
        .filter(|node| !node.nags.is_empty())
        .map(|node| (node.san.clone(), node.nags.clone()))
        .collect();
    assert_eq!(nags, [("d4".to_string(), vec![3])]);
    assert!(game.warnings.is_empty());
}

#[test]
fn test_a_move_keeps_at_most_7_nags() {
    // As in SCID, a move keeps its first 7 NAGs. Each one dropped after them
    // is warned about.
    let game = parse_movetext("1. e4 $1 $2 $3 $4 $5 $6 $7 $8 $9 $10 *");
    assert_eq!(node(&game, "e4").nags, [1, 2, 3, 4, 5, 6, 7]);
    let too_many = |nag| PgnWarningKind::TooManyNags { nag };
    assert_eq!(
        warning_kinds(&game),
        [too_many(8), too_many(9), too_many(10)]
    );
    assert_eq!(
        game.warnings[0].to_string(),
        "PGN game 1, line 4: dropped NAG $8 because a move keeps at most 7"
    );
    let exported = game.to_pgn();
    assert!(
        exported.ends_with("\n\n1. e4 ! ? !! ?? !? ?! $7\n*\n"),
        "{exported}"
    );
}

#[test]
fn test_nags_from_symbols_and_after_variations_count_toward_the_limit() {
    // Attached symbols, symbols on their own, `$n`, and NAGs after a
    // variation all count toward one limit, in order. `$0` is dropped
    // without a warning, even on a full move.
    let game = parse_movetext("1. e4!!+- ! $2 (1. d4 $3) $4 = $13\n$0 $14 ?? e5 $1 *");
    assert_eq!(node(&game, "e4").nags, [3, 18, 1, 2, 4, 10, 13]);
    assert_eq!(node(&game, "d4").nags, [3]);
    assert_eq!(node(&game, "e5").nags, [1]);
    let warnings: Vec<(u32, PgnWarningKind)> = game
        .warnings
        .iter()
        .map(|w| (w.line, w.kind.clone()))
        .collect();
    assert_eq!(
        warnings,
        [
            (5, PgnWarningKind::TooManyNags { nag: 14 }),
            (5, PgnWarningKind::TooManyNags { nag: 4 }),
        ]
    );
}

#[test]
fn test_each_move_has_its_own_nag_limit() {
    let nags = "$1 $2 $3 $4 $5 $6 $7";
    let game = parse_movetext(&format!("1. e4 {nags} (1. d4 {nags} $8) e5 {nags} $9 *"));
    for san in ["e4", "d4", "e5"] {
        assert_eq!(node(&game, san).nags, [1, 2, 3, 4, 5, 6, 7], "{san}");
    }
    assert_eq!(
        warning_kinds(&game),
        [
            PgnWarningKind::TooManyNags { nag: 8 },
            PgnWarningKind::TooManyNags { nag: 9 },
        ]
    );
}

/// The comment before each game's first move.
fn first_comments(pgn: &str) -> Vec<Option<String>> {
    parse_pgn(pgn)
        .unwrap()
        .iter()
        .map(|game| game.moves[game.first_move.unwrap()].comment.clone())
        .collect()
}

#[test]
fn test_text_before_a_game_is_its_first_comment() {
    let pgn = "Games from the 2026 club championship.\nDownloaded from example.org.\n\n\
        [Event \"First\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n\n\
        Round 2 starts here.\n\n\
        [Event \"Second\"]\n[Result \"0-1\"]\n\n1. d4 d5 0-1\n";
    let expected = [
        Some("Games from the 2026 club championship.\nDownloaded from example.org.".to_string()),
        Some("Round 2 starts here.".to_string()),
    ];
    for pgn in [pgn.to_string(), pgn.replace('\n', "\r\n")] {
        let games = parse_pgn(&pgn).unwrap();
        assert_eq!(events(&pgn), ["First", "Second"]);
        assert!(games.iter().all(|game| game.warnings.is_empty()));
        assert_eq!(first_comments(&pgn), expected);
    }

    // Text after a result on the same line belongs to the next game.
    let pgn = "[Event \"A\"]\n\n1. e4 1-0  Round 2 starts here.\nMore.\n[Event \"B\"]\n\n1. d4 *\n";
    assert_eq!(
        first_comments(pgn),
        [None, Some("Round 2 starts here.\nMore.".to_string())]
    );
}

#[test]
fn test_pre_game_text_whitespace() {
    for (text, expected) in [
        // Blank lines around the text are dropped, and kept inside it.
        (
            "\n\n  Indented.  \n\nAfter a blank line.\n\n\n",
            Some("  Indented.\n\nAfter a blank line."),
        ),
        ("\u{feff}Notes\n", Some("Notes")),
        ("\u{feff}\n", None),
        (" \t\n \n", None),
        ("", None),
    ] {
        let pgn = format!("{text}[Event \"x\"]\n\n1. e4 *\n");
        assert_eq!(
            first_comments(&pgn),
            [expected.map(String::from)],
            "{text:?}"
        );
    }
}

#[test]
fn test_pre_game_text_comes_before_the_first_comment() {
    // Unlike SCID, a brace comment between tags is ignored. The text is kept.
    let pgn = "Notes\n\n[Event \"x\"]\n{between}\n[Site \"y\"]\n\n{Intro} 1. e4 *\n";
    assert_eq!(first_comments(pgn), [Some("Notes Intro".to_string())]);
}

#[test]
fn test_pre_game_text_with_braces_round_trips() {
    for text in [
        "plain } text",
        "a } 1-0 b",
        "}start",
        "end}",
        "}",
        "}}",
        "a } b } c",
        "a } 1-0 {b",
        "x { open",
        "line one }\n} line two",
        "no braces (or [brackets])",
    ] {
        let pgn = format!(
            "{text}\n\n[Event \"A\"]\n[Result \"*\"]\n\n1. e4 $1 e5 *\n\n\
             [Event \"B\"]\n[Result \"0-1\"]\n\n1. d4 0-1\n"
        );
        let games = parse_pgn(&pgn).unwrap();
        assert_eq!(first_comments(&pgn), [Some(text.to_string()), None]);

        // Each brace is written as a parenthesis, and the rest as it is.
        let replaced = text.replace('{', "(").replace('}', ")");
        let exported: String = games.iter().map(|game| game.to_pgn() + "\n").collect();
        assert!(
            exported.contains(&format!("\n{{{replaced}}} 1. e4 ! e5\n*\n")),
            "{exported}"
        );

        let reimported = parse_pgn(&exported).unwrap();
        assert_eq!(reimported.len(), 2, "{exported}");
        for game in &reimported {
            assert!(game.warnings.is_empty(), "{:?}", game.warnings);
        }
        // Like any comment, the text is read back without its line breaks.
        let expected = replaced.replace('\n', " ");
        assert_eq!(first_comments(&exported), [Some(expected), None]);
        assert_eq!(sans(&reimported[0]), ["e4", "e5"]);
        assert_eq!(node(&reimported[0], "e4").nags, [1]);
        assert_eq!(reimported[0].result, GameResult::None);
        assert_eq!(reimported[1].event, "B");
        assert_eq!(sans(&reimported[1]), ["d4"]);
        assert_eq!(reimported[1].result, GameResult::Black);
    }
}

#[test]
fn test_comments_between_games_are_skipped() {
    for comments in [
        "; a line comment\n",
        "% an escape\n",
        "{A brace comment}\n",
        "{A brace comment\n[Event \"inside the comment\"]\n}\n",
        "{a} {b} ; c\n",
    ] {
        let pgn = format!("[Event \"A\"]\n\n1. e4 *\n{comments}\n[Event \"B\"]\n\n1. d4 *\n");
        assert_eq!(events(&pgn), ["A", "B"], "{comments:?}");
        assert_eq!(first_comments(&pgn), [None, None], "{comments:?}");
    }
    // Text on a comment's line is kept, and the comment's line isn't a blank line.
    let pgn = "A\n{skipped}\n{skipped} B\n; skipped\nC\n[Event \"x\"]\n\n1. e4 *\n";
    assert_eq!(first_comments(pgn), [Some("A\nB\nC".to_string())]);
}

#[test]
fn test_moves_without_tags_are_text() {
    // Like SCID, a game starts at its tags.
    let pgn = "1. c4 c5 *\n\n[Event \"x\"]\n\n1. e4 *\n";
    assert_eq!(first_comments(pgn), [Some("1. c4 c5 *".to_string())]);
    assert!(parse_pgn("1. e4 e5 *\n").unwrap().is_empty());
    // parse_single_game still reads moves without tags.
    assert_eq!(
        sans(&parse_single_game("1. e4 e5 *\n").unwrap()),
        ["e4", "e5"]
    );
}

#[test]
fn test_text_after_the_last_game_is_dropped() {
    for tail in ["The end.\n", "The end.", "1. d4 d5 *\n", "{unterminated\n"] {
        let pgn = format!("[Event \"x\"]\n\n1. e4 1-0\n\n{tail}");
        let games = parse_pgn(&pgn).unwrap();
        assert_eq!(games.len(), 1, "{tail:?}");
        assert_eq!(sans(&games[0]), ["e4"], "{tail:?}");
    }
}

#[test]
fn test_pre_game_text_keeps_game_numbers_and_lines() {
    let pgn = format!("Notes\n\nMore notes.\n\n{ILLEGAL_MOVE}\nBetween.\n\n{VALID}\nBetween.\n\n[Event \"Last\"]\n\n1. e4 zz *\n");
    let results: Vec<_> = PgnParser::new(&pgn).collect();
    assert_eq!(results.len(), 3);
    // The game starts at its first tag line.
    assert!(matches!(
        results[0],
        Err(Error::PgnGame {
            number: 1,
            line: 5,
            ..
        })
    ));
    // Text after a failed game is skipped with it.
    let valid = results[1].as_ref().unwrap();
    assert_eq!(valid.event, "Valid");
    assert_eq!(valid.moves[valid.first_move.unwrap()].comment, None);
    let last = results[2].as_ref().unwrap();
    assert_eq!(
        last.warnings[0].to_string(),
        "PGN game 3, line 19: skipped unknown text \"zz\""
    );
}

#[test]
fn test_parser_gives_the_number_and_line_of_the_last_game() {
    let pgn = format!("Notes\n\n{ILLEGAL_MOVE}\n{VALID}\n");
    let mut parser = PgnParser::new(&pgn);
    assert_eq!((parser.game_number(), parser.game_line()), (0, 0));
    let Some(Err(Error::PgnGame { number, line, .. })) = parser.next() else {
        panic!("the first game should fail");
    };
    assert_eq!((parser.game_number(), parser.game_line()), (number, line));
    assert_eq!((number, line), (1, 3));
    let valid = parser.next().unwrap().unwrap();
    assert_eq!(valid.event, "Valid");
    assert_eq!((parser.game_number(), parser.game_line()), (2, 7));
    // Reaching the end changes neither.
    assert!(parser.next().is_none());
    assert_eq!((parser.game_number(), parser.game_line()), (2, 7));

    // `parse_game` starts a game where it starts reading.
    let mut parser = PgnParser::new("\n[Event \"A\"]\n\n1. e4 *\n");
    parser.parse_game().unwrap();
    assert_eq!((parser.game_number(), parser.game_line()), (1, 1));
}

#[test]
fn test_a_bracket_line_before_a_game_is_a_bad_tag() {
    // SCID also reads the line as a tag and reports an error.
    let pgn = "[Note: see below]\n\n[Event \"x\"]\n\n1. e4 *\n";
    assert_eq!(events(pgn), ["error", "x"]);
}

#[test]
fn test_a_bracket_after_a_result_or_comment_is_text() {
    for (between, text) in [
        ("1-0 [Round 2 starts here.]", "[Round 2 starts here.]"),
        (
            "1-0\n{note} [Round 2 starts here.]",
            "[Round 2 starts here.]",
        ),
        ("1-0 [Event \"Not a game\"]", "[Event \"Not a game\"]"),
    ] {
        let pgn = format!("[Event \"A\"]\n\n1. e4 {between}\n\n[Event \"B\"]\n\n1. d4 *\n");
        let results: Vec<_> = PgnParser::new(&pgn).collect();
        assert!(results.iter().all(Result::is_ok), "{between:?}");
        assert_eq!(events(&pgn), ["A", "B"], "{between:?}");
        assert_eq!(
            first_comments(&pgn),
            [None, Some(text.to_string())],
            "{between:?}"
        );
    }

    // After the last game, the text is dropped instead of starting a game.
    for tail in [
        "1-0 [Event \"Not a game\"]\n",
        "1-0\n{note} [Event \"Not a game\"]\n",
    ] {
        let pgn = format!("[Event \"A\"]\n\n1. e4 {tail}");
        assert_eq!(events(&pgn), ["A"], "{tail:?}");
    }

    // A byte order mark before the first tag still starts a game.
    assert_eq!(events("\u{feff}[Event \"A\"]\n\n1. e4 *\n"), ["A"]);
    assert_eq!(events("\u{feff}  [Event \"A\"]\n\n1. e4 *\n"), ["A"]);
}

#[test]
fn test_long_pre_game_text_is_kept() {
    // SCID drops the lines past 16,000 characters.
    let text = vec!["x".repeat(1000); 20].join("\n");
    let pgn = format!("{text}\n\n[Event \"x\"]\n\n1. e4 *\n");
    assert_eq!(first_comments(&pgn), [Some(text)]);
}

/// The games read from `pgn` bytes, which must all parse.
fn games_from_bytes(pgn: &[u8]) -> Vec<Game> {
    PgnParser::from_bytes(pgn).map(Result::unwrap).collect()
}

fn warning_texts(game: &Game) -> Vec<String> {
    game.warnings.iter().map(ToString::to_string).collect()
}

#[test]
fn test_text_that_isnt_utf8_is_read_as_windows_1252() {
    let pgn = b"[Event \"\xe9v\xe9nement\"]\n[White \"M\xfcller\"]\n\n1. e4 {\x80 \x93quoted\x94 \x81} *\n";
    let games = games_from_bytes(pgn);
    assert_eq!(games[0].event, "événement");
    assert_eq!(games[0].white, "Müller");
    assert_eq!(
        games[0].moves[1].comment.as_deref(),
        Some("€ \u{201C}quoted\u{201D} \u{0081}")
    );
    // One warning for the game, on its first line with such bytes.
    assert_eq!(
        warning_texts(&games[0]),
        ["PGN game 1, line 1: read text that isn't UTF-8 as Windows-1252"]
    );
}

#[test]
fn test_only_bytes_that_arent_utf8_are_converted() {
    // A UTF-8 é and a Latin-1 é on one line. A Latin-1 "Ã©" is valid UTF-8,
    // so it is read as UTF-8, without a warning.
    let games = games_from_bytes(b"[White \"Caf\xc3\xa9 Caf\xe9\"]\n\n1. e4 *\n");
    assert_eq!(games[0].white, "Café Café");
    assert_eq!(warning_kinds(&games[0]), [PgnWarningKind::NotUtf8]);

    let games = games_from_bytes("[White \"Café\"]\n\n1. e4 *\n".as_bytes());
    assert_eq!(games[0].white, "Café");
    assert!(games[0].warnings.is_empty());

    // An incomplete UTF-8 sequence before other text.
    let games = games_from_bytes(b"[White \"\xe2\x82x\"]\n\n1. e4 *\n");
    assert_eq!(games[0].white, "\u{e2}\u{201A}x");
}

#[test]
fn test_not_utf8_warning_names_the_game_with_the_bytes() {
    let pgn = b"[Event \"A\"]\n\n1. e4 *\n\nNotes \xe9\n\n[Event \"B\"]\n\n1. d4 *\n\n[Event \"C\"]\n\n1. c4 zz\n{\xe9} 1-0\n";
    let games = games_from_bytes(pgn);
    assert!(games[0].warnings.is_empty());
    // Text before a game is its first comment, so the game gets the warning.
    assert_eq!(
        games[1].moves[games[1].first_move.unwrap()]
            .comment
            .as_deref(),
        Some("Notes é")
    );
    assert_eq!(
        warning_texts(&games[1]),
        ["PGN game 2, line 5: read text that isn't UTF-8 as Windows-1252"]
    );
    // The warning is in line order among the game's others.
    assert_eq!(
        warning_texts(&games[2]),
        [
            "PGN game 3, line 13: skipped unknown text \"zz\"",
            "PGN game 3, line 14: read text that isn't UTF-8 as Windows-1252",
        ]
    );
}

#[test]
fn test_not_utf8_bytes_outside_a_kept_game_give_no_warning() {
    // In a game that fails to parse, and after the last game.
    let pgn = b"[Event \"\xe9\"]\n\n1. e4 e5 2. Nf6 *\n\n[Event \"B\"]\n\n1. d4 *\n\xe9\n";
    let results: Vec<_> = PgnParser::from_bytes(pgn).collect();
    assert_eq!(results.len(), 2);
    assert!(matches!(results[0], Err(Error::PgnGame { number: 1, .. })));
    assert!(results[1].as_ref().unwrap().warnings.is_empty());
}

#[test]
fn test_not_utf8_bytes_in_line_comments_and_at_the_end() {
    // A line comment, and an incomplete sequence at the end of the input.
    let games = games_from_bytes(b"[Event \"x\"]\n\n1. e4 ; \xe9\ne5 % x\n2. Nf3 ; \xc3");
    assert_eq!(sans(&games[0]), ["e4", "e5", "Nf3"]);
    let warnings: Vec<(u32, PgnWarningKind)> = games[0]
        .warnings
        .iter()
        .map(|w| (w.line, w.kind.clone()))
        .collect();
    assert_eq!(
        warnings,
        [
            (3, PgnWarningKind::NotUtf8),
            (5, PgnWarningKind::MissingResult { tag: None }),
        ]
    );
}

#[test]
fn test_from_bytes_reads_utf8_as_new_does() {
    let pgn = "\u{feff}Notes\n\n[Event \"Événement\"]\n[White \"Müller\"]\n\n1. e4 zz {€} *\n\n[Event \"x\"]\n\n1. d4 Nf6 2. Nf6 *\n";
    let read = |results: Vec<scidtopgn::Result<Game>>| -> Vec<String> {
        results
            .into_iter()
            .map(|result| match result {
                Ok(game) => format!("{game:?}"),
                Err(e) => e.to_string(),
            })
            .collect()
    };
    assert_eq!(
        read(PgnParser::from_bytes(pgn.as_bytes()).collect()),
        read(PgnParser::new(pgn).collect())
    );

    // A byte order mark is still skipped before text that isn't UTF-8.
    let games = games_from_bytes(b"\xef\xbb\xbf[Event \"\xe9\"]\n\n1. e4 *\n");
    assert_eq!(games[0].event, "é");
}

#[test]
fn test_unclosed_comment_runs_to_the_end() {
    // As in SCID, the comment runs to the end of the input, so the game
    // fails and the games after it are inside the comment. The error gives
    // the line where the input ends.
    let pgn = "[Event \"A\"]\n\n1. e4 {open e5 *\n\n[Event \"B\"]\n\n1. d4 *\n";
    let results: Vec<_> = PgnParser::new(pgn).collect();
    assert_eq!(results.len(), 1);
    assert_eq!(
        failure(results[0].as_ref().unwrap_err()),
        "error: Parse error at line 8: Unterminated comment"
    );
}

#[test]
fn test_unclosed_variation_fails_its_game() {
    // As in SCID, the next game's tags or the end of the input end the
    // game with an error, and the next game is read.
    let unclosed = "[Event \"A\"]\n\n1. e4 (1. d4 d5\n";
    let next = "[Event \"B\"]\n\n1. c4 *\n";
    let pgn = format!("{unclosed}\n{next}");
    let results: Vec<_> = PgnParser::new(&pgn).collect();
    assert_eq!(results.len(), 2);
    assert_eq!(
        failure(results[0].as_ref().unwrap_err()),
        "error: Parse error at line 5: Unexpected '['"
    );
    assert_eq!(results[1].as_ref().unwrap().event, "B");

    let results: Vec<_> = PgnParser::new(unclosed).collect();
    assert_eq!(results.len(), 1);
    assert_eq!(
        failure(results[0].as_ref().unwrap_err()),
        "error: Parse error at line 4: Unterminated variation"
    );
}

#[test]
fn test_bracket_inside_moves_fails_the_game() {
    // A `[` that doesn't start a tag line, as SCID also rejects the game.
    let pgn = "[Event \"A\"]\n\n1. e4 [note] e5 *\n\n[Event \"B\"]\n\n1. d4 *\n";
    let results: Vec<_> = PgnParser::new(pgn).collect();
    assert_eq!(
        failure(results[0].as_ref().unwrap_err()),
        "error: Parse error at line 3: Unexpected '['"
    );
    assert_eq!(events(pgn), ["error", "B"]);
}

#[test]
fn test_comment_whitespace_is_single_spaced() {
    // As in SCID, each run of whitespace in a comment is one space, and the
    // ends are trimmed, before the first move, after a move, and in a
    // variation. A no-break space isn't whitespace to SCID, so it is kept.
    let movetext = "{ Intro\n  text } 1. e4 {  line one\n   line two  } \
                    ({\tOr\r\n} 1. d4 {x\u{a0} \x0b\x0c y}) e5 {a}  {\n b } *";
    for pgn in [
        pgn_game("", movetext),
        pgn_game("", movetext).replace('\n', "\r\n"),
    ] {
        let game = parse_single_game(&pgn).unwrap();
        let start = game.first_move.unwrap();
        assert_eq!(game.moves[start].comment.as_deref(), Some("Intro text"));
        assert_eq!(
            node(&game, "e4").comment.as_deref(),
            Some("line one line two")
        );
        assert_eq!(variation_comment(&game, "e4"), Some("Or"));
        assert_eq!(node(&game, "d4").comment.as_deref(), Some("x\u{a0} y"));
        assert_eq!(node(&game, "e5").comment.as_deref(), Some("a b"));
    }

    // A comment of only whitespace is empty, as `{}` is.
    for movetext in ["1. e4 { \n\t } *", "1. e4 {} *"] {
        assert_eq!(
            node(&parse_movetext(movetext), "e4").comment.as_deref(),
            Some(""),
            "{movetext:?}"
        );
    }
}

#[test]
fn test_tag_value_escapes() {
    // `\"` and `\\` are escapes, as in the PGN standard. SCID ends a value
    // at its first `"` and reads `\` as written. A `\` before any other
    // character is kept, as in SCID.
    let tags = "[Site \"a \\\"b\\\" c\"]\n[Round \"x\\\\y\"]\n\
                [White \"C:\\games\\x\"]\n[Black \"a\\\\\"]";
    let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
    assert_eq!(game.site, "a \"b\" c");
    assert_eq!(game.round, "x\\y");
    assert_eq!(game.white, "C:\\games\\x");
    assert_eq!(game.black, "a\\");
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);

    // `\"` doesn't end the value, so a value ending in `\"` has no end,
    // where SCID reads `a \`.
    let pgn = pgn_game("[Annotator \"a \\\"]", "1. e4 *");
    assert_eq!(
        failure(&parse_single_game(&pgn).unwrap_err()),
        "error: Parse error at line 2: Unterminated string"
    );
}

#[test]
fn test_tag_values_with_quotes_and_backslashes_round_trip() {
    let tags = "[Site \"a \\\"b\\\" c\"]\n[White \"C:\\games\"]\n\
                [Black \"\\\"\\\\\"]\n[Annotator \"x\\\\\"]";
    let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
    let exported = game.to_pgn();
    for line in [
        "[Site \"a \\\"b\\\" c\"]",
        "[White \"C:\\\\games\"]",
        "[Black \"\\\"\\\\\"]",
        "[Annotator \"x\\\\\"]",
    ] {
        assert!(exported.contains(line), "{line} in {exported}");
    }

    let reimported = parse_single_game(&exported).unwrap();
    assert_eq!(reimported.site, "a \"b\" c");
    assert_eq!(reimported.white, "C:\\games");
    assert_eq!(reimported.black, "\"\\");
    assert_eq!(reimported.find_tag("Annotator").unwrap(), "x\\");
    assert_eq!(reimported.to_pgn(), exported);
}

#[test]
fn test_a_result_inside_a_variation_is_skipped() {
    // SCID ends the game at the result, drops the rest of the main line,
    // and reads it as text before the next game. The result is skipped
    // instead, with a warning, and the whole game is kept.
    let skipped = |result| PgnWarningKind::ResultInVariation { result };
    for (movetext, results, main_line, result) in [
        (
            "1. e4 (1. d4 1-0) 1... e5 2. Nf3 *",
            vec![GameResult::White],
            "e4 e5 Nf3",
            GameResult::None,
        ),
        (
            "1. e4 (1. d4 *) e5 0-1",
            vec![GameResult::None],
            "e4 e5",
            GameResult::Black,
        ),
        (
            "1. e4 (1. d4 (1. c4 0:1) 1... d5 1/2) e5 1-0",
            vec![GameResult::Black, GameResult::Draw],
            "e4 e5",
            GameResult::White,
        ),
    ] {
        let game = parse_movetext(movetext);
        assert_eq!(sans(&game).join(" "), main_line, "{movetext}");
        let variation = node(&game, "e4").var_child.expect("a variation");
        let first = game.moves[variation].next.expect("a move");
        assert_eq!(game.moves[first].san, "d4", "{movetext}");
        assert_eq!(game.result, result, "{movetext}");
        let expected: Vec<_> = results.into_iter().map(skipped).collect();
        assert_eq!(warning_kinds(&game), expected, "{movetext}");
    }

    let game = parse_movetext("1. e4 (1. d4 d5\n2. c4 1-0) e5 *");
    assert_eq!(game.warnings[0].line, 5);
    assert_eq!(
        game.warnings[0].kind.to_string(),
        "skipped result \"1-0\" inside a variation"
    );

    // A variation that isn't closed still fails at the next game's tags,
    // where SCID keeps `1. e4 (1. d4) 1-0`.
    let pgn = "[Event \"A\"]\n\n1. e4 (1. d4 1-0\n\n[Event \"B\"]\n\n1. c4 *\n";
    let results: Vec<_> = PgnParser::new(pgn).collect();
    assert_eq!(
        failure(results[0].as_ref().unwrap_err()),
        "error: Parse error at line 5: Unexpected '['"
    );
    assert_eq!(results[1].as_ref().unwrap().event, "B");
}

#[test]
fn test_stray_closing_brackets_give_warnings() {
    // SCID warns about a `}` once per game and about each `]`, and drops a
    // move attached after a `]`. Each gives a warning here, and the move
    // after it is read.
    let game = parse_movetext("1. e4 } e5 ] 2. Nf3 }Nc6 3. Bc4 ]Bc5 (3... Nf6 }) *");
    assert_eq!(sans(&game), ["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5"]);
    let unknown = |text: &str| PgnWarningKind::UnknownText {
        text: text.to_string(),
    };
    assert_eq!(warning_kinds(&game), ["}", "]", "}", "]", "}"].map(unknown));
}

#[test]
fn test_stray_closing_brackets_before_first_move_give_warnings() {
    // A `}` or `]` before the first move is skipped by the header loop,
    // without the warning the same character gets after a move (#158).
    for (movetext, expected) in [
        ("} ] e4 e5 *", ["}", "]"].as_slice()),
        ("]e4 e5 *", ["]"].as_slice()),
        ("{Intro} ]e4 e5 *", ["]"].as_slice()),
        ("! ]e4 e5 *", ["]"].as_slice()),
    ] {
        let game = parse_single_game(&pgn_game("", movetext)).unwrap();
        assert_eq!(sans(&game), ["e4", "e5"], "{movetext}");
        let unknown = |text: &str| PgnWarningKind::UnknownText {
            text: text.to_string(),
        };
        assert_eq!(
            warning_kinds(&game),
            expected
                .iter()
                .map(|&text| unknown(text))
                .collect::<Vec<_>>(),
            "{movetext}"
        );
    }
}

#[test]
fn test_line_comments_between_tags_are_skipped() {
    for comment in ["% escape {", "; comment {"] {
        let pgn = format!("[Event \"A\"]\n{comment}\n[Site \"S\"]\n\n1. e4 *\n");
        let game = parse_single_game(&pgn).unwrap();
        assert_eq!(
            (game.event.as_str(), game.site.as_str()),
            ("A", "S"),
            "{comment}"
        );
        assert_eq!(sans(&game), ["e4"], "{comment}");
        assert!(game.warnings.is_empty(), "{comment}");
    }
}

#[test]
fn test_recovery_skips_the_failed_games_indented_tags() {
    let good = "[Event \"Good\"]\n\n1. e4 e5 *\n";
    for indent in ["  ", "\t"] {
        let broken = format!("[Event \"Broken]\n{indent}[Site \"S\"]\n\n1. d4 d5 *\n");
        assert_eq!(
            events(&[broken.as_str(), good].join("\n")),
            ["error", "Good"]
        );
    }
}

#[test]
fn test_text_attached_after_a_moves_symbols() {
    let game = parse_single_game(&pgn_game("", "1. e4!zz e5 *")).unwrap();
    assert_eq!(sans(&game), ["e4", "e5"]);
    assert_eq!(game.moves[1].nags, [1]);
    assert_eq!(
        warning_kinds(&game),
        [PgnWarningKind::UnknownText {
            text: "zz".to_string()
        }]
    );
}

#[test]
fn test_king_moves_that_arent_castling() {
    // Castling with pieces in the way, and a king move along its rank that
    // isn't to the g- or c-file.
    assert_illegal("", "1. O-O *", "O-O");
    assert_illegal("", "1. Ka1 *", "Ka1");
}

#[test]
fn test_dropped_castling_rights_name_the_rook_file() {
    // In standard chess only a rook in the corner can castle, so the
    // b-file right for Black is dropped.
    let tags = "[FEN \"1r2k3/8/8/8/8/8/8/4K3 w b - 0 1\"]";
    let game = parse_single_game(&pgn_game(tags, "1. Kd1 *")).unwrap();
    assert_eq!(
        warning_kinds(&game),
        [PgnWarningKind::FenCastlingRights {
            rights: "b".to_string()
        }]
    );
}

#[test]
fn test_tags_longer_than_255_bytes_are_dropped() {
    let a = |n| "a".repeat(n);
    let pgn = [
        "[Event \"x\"]".to_string(),
        "[Annotator \"first\"]".to_string(),
        // A later duplicate that is dropped leaves the first value.
        format!("[Annotator \"{}\"]", a(256)),
        // Tags read into fields are dropped too, and the field keeps `?`.
        format!("[White \"{}\"]", a(300)),
        format!("[{} \"v\"]", a(256)),
        // The limit is in bytes: 128 two-byte characters are 256 bytes.
        format!("[Opening \"{}\"]", "é".repeat(128)),
        // 255 bytes are kept, measured after escapes are read, with a
        // warning that SCID vs. PC 4.26 can misread them (#150).
        format!("[Source \"{}\"]", a(255)),
        format!("[{} \"{}\\\"\"]", a(255), a(254)),
        // A dropped FEN leaves the standard start, and a dropped Variant
        // standard chess.
        format!("[FEN \"{}\"]", a(256)),
        format!("[Variant \"{}\"]", a(256)),
        String::new(),
        "1. e4 *".to_string(),
    ]
    .join("\n");
    let game = parse_single_game(&pgn).unwrap();

    let tags: Vec<_> = game
        .tags
        .iter()
        .map(|t| (t.name.clone(), t.value.clone()))
        .collect();
    assert_eq!(
        tags,
        [
            ("Annotator".to_string(), "first".to_string()),
            ("Source".to_string(), a(255)),
            (a(255), a(254) + "\""),
        ]
    );
    assert_eq!(game.white, "?");
    assert_eq!(sans(&game), ["e4"]);

    let long_value = |name: &str, length| PgnWarningKind::LongTagValue {
        name: name.to_string(),
        length,
    };
    assert_eq!(
        warning_kinds(&game),
        [
            long_value("Annotator", 256),
            long_value("White", 300),
            PgnWarningKind::LongTagName { length: 256 },
            long_value("Opening", 256),
            PgnWarningKind::TagValueScidMisreads {
                name: "Source".to_string()
            },
            PgnWarningKind::TagValueScidMisreads { name: a(255) },
            long_value("FEN", 256),
            long_value("Variant", 256),
        ]
    );
    assert!(game.start_position.is_none());
    let messages: Vec<String> = game.warnings.iter().map(ToString::to_string).collect();
    assert_eq!(
        messages[0],
        "PGN game 1, line 3: dropped tag \"Annotator\" because its value is 256 bytes, more than 255"
    );
    assert_eq!(
        messages[2],
        "PGN game 1, line 5: dropped a tag because its name is 256 bytes, more than 255"
    );
}

#[test]
fn test_tag_lengths_count_the_utf8_stored() {
    // 200 Latin-1 bytes, read as Windows-1252, are 400 bytes of UTF-8.
    let mut pgn = b"[Event \"x\"]\n[Annotator \"".to_vec();
    pgn.extend([0xe9; 200]);
    pgn.extend(b"\"]\n\n1. e4 *\n");
    let game = &games_from_bytes(&pgn)[0];
    assert!(game.tags.is_empty());
    assert!(warning_kinds(game).contains(&PgnWarningKind::LongTagValue {
        name: "Annotator".to_string(),
        length: 400,
    }));
}

#[test]
fn test_a_tag_value_of_255_bytes_is_kept_with_a_warning() {
    // #150: SCID vs. PC 4.26 overruns a buffer when it reads a value of
    // exactly 255 bytes. 127 two-byte characters are 254 bytes, 85
    // three-byte ones 255, and 128 two-byte ones 256.
    let misreads = |name: &str| PgnWarningKind::TagValueScidMisreads {
        name: name.to_string(),
    };
    for name in ["Annotator", "Custom"] {
        for (value, warnings) in [
            ("a".repeat(254), vec![]),
            ("é".repeat(127), vec![]),
            ("a".repeat(255), vec![misreads(name)]),
            ("€".repeat(85), vec![misreads(name)]),
        ] {
            let game = game_with_tag_lines(&[format!("[{name} \"{value}\"]")]);
            assert_eq!(game.find_tag(name), Some(&value));
            assert_eq!(warning_kinds(&game), warnings);
            assert!(warning_lines(&game).iter().all(|&line| line == 2));
        }
        for value in ["a".repeat(256), "é".repeat(128)] {
            let game = game_with_tag_lines(&[format!("[{name} \"{value}\"]")]);
            assert!(game.tags.is_empty());
            assert_eq!(
                warning_kinds(&game),
                [PgnWarningKind::LongTagValue {
                    name: name.to_string(),
                    length: 256,
                }]
            );
        }
    }

    let game = game_with_tag_lines(&[format!("[Custom \"{}\"]", "a".repeat(255))]);
    assert_eq!(
        game.warnings[0].to_string(),
        "PGN game 1, line 2: kept tag \"Custom\" with a value of 255 bytes, which SCID vs. PC 4.26 can misread"
    );
}

#[test]
fn test_a_255_byte_value_warns_on_each_line_that_sets_it() {
    // The warning is for the tag line, even one a later tag replaces.
    let long = "a".repeat(255);
    let game = game_with_tag_lines(&[
        format!("[Note \"{long}\"]"),
        "[Note \"short\"]".to_string(),
        "[Other \"short\"]".to_string(),
        format!("[Other \"{long}\"]"),
    ]);
    assert_eq!(game.find_tag("Note").map(String::as_str), Some("short"));
    assert_eq!(game.find_tag("Other"), Some(&long));
    let warnings: Vec<(u32, PgnWarningKind)> = game
        .warnings
        .iter()
        .map(|w| (w.line, w.kind.clone()))
        .collect();
    let misreads = |name: &str| PgnWarningKind::TagValueScidMisreads {
        name: name.to_string(),
    };
    assert_eq!(warnings, [(2, misreads("Note")), (5, misreads("Other"))]);
}

#[test]
fn test_a_255_byte_value_dropped_past_the_40th_name_warns_only_once() {
    // The tag isn't stored, so only the warning that drops it is given.
    let mut tags = numbered_tags(40);
    tags.push(format!("[Extra \"{}\"]", "a".repeat(255)));
    let game = game_with_tag_lines(&tags);
    assert!(game.find_tag("Extra").is_none());
    assert_eq!(
        warning_kinds(&game),
        [PgnWarningKind::TooManyTags {
            name: "Extra".to_string(),
        }]
    );
}

#[test]
fn test_a_255_byte_value_outside_the_tags_gives_no_warning() {
    // These are stored as names or in the index, not as tags, so SCID's
    // overrun doesn't apply. A later rating tag is an ordinary tag.
    let long = "a".repeat(255);
    let mut tags: Vec<String> = ["Site", "Round", "White", "Black", "Date"]
        .iter()
        .map(|name| format!("[{name} \"{long}\"]"))
        .collect();
    tags.push("[WhiteElo \"2000\"]".to_string());
    tags.push(format!("[WhiteElo \"{long}\"]"));
    let pgn = format!("[Event \"{long}\"]\n{}\n\n1. e4 *\n", tags.join("\n"));
    let game = parse_single_game(&pgn).unwrap();
    assert_eq!(game.event, long);
    assert_eq!(game.white, long);
    assert_eq!(game.find_tag("WhiteElo"), Some(&long));
    assert_eq!(
        warning_kinds(&game),
        [PgnWarningKind::TagValueScidMisreads {
            name: "WhiteElo".to_string(),
        }]
    );
}

#[test]
fn test_a_value_255_bytes_after_conversion_warns() {
    // `a` and 127 Latin-1 bytes, read as Windows-1252, are 255 bytes of
    // UTF-8.
    let mut pgn = b"[Event \"x\"]\n[Annotator \"a".to_vec();
    pgn.extend([0xe9; 127]);
    pgn.extend(b"\"]\n\n1. e4 *\n");
    let game = &games_from_bytes(&pgn)[0];
    assert_eq!(game.find_tag("Annotator").map(String::len), Some(255));
    assert_eq!(
        warning_kinds(game),
        [
            PgnWarningKind::TagValueScidMisreads {
                name: "Annotator".to_string(),
            },
            PgnWarningKind::NotUtf8,
        ]
    );
}

/// A game whose tags are `Event` on line 1, then `tags`, one a line from
/// line 2, and whose only move is `e4`.
fn game_with_tag_lines(tags: &[String]) -> Game {
    let pgn = format!("[Event \"x\"]\n{}\n\n1. e4 *\n", tags.join("\n"));
    parse_single_game(&pgn).unwrap()
}

/// `count` tags named `T00`, `T01`, and so on, with the value `v`.
fn numbered_tags(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("[T{i:02} \"v\"]")).collect()
}

#[test]
fn test_a_game_keeps_tags_of_40_names() {
    let game = game_with_tag_lines(&numbered_tags(40));
    assert_eq!(game.tags.len(), 40);
    assert!(game.warnings.is_empty());
}

#[test]
fn test_a_tag_with_a_41st_name_is_dropped_with_a_warning() {
    // #155: SCID crashes at the 41st name, and scidtopgn dropped it silently.
    let mut tags = numbered_tags(41);
    tags.push("[T40 \"again\"]".to_string());
    tags.push("[Last \"v\"]".to_string());
    let game = game_with_tag_lines(&tags);
    let expected: Vec<String> = (0..40).map(|i| format!("T{i:02}")).collect();
    assert_eq!(tag_names(&game), expected);
    let dropped = |name: &str| PgnWarningKind::TooManyTags {
        name: name.to_string(),
    };
    let warnings: Vec<(u32, PgnWarningKind)> = game
        .warnings
        .iter()
        .map(|w| (w.line, w.kind.clone()))
        .collect();
    assert_eq!(
        warnings,
        [
            (42, dropped("T40")),
            (43, dropped("T40")),
            (44, dropped("Last"))
        ]
    );
    assert_eq!(
        game.warnings[0].to_string(),
        "PGN game 1, line 42: dropped tag \"T40\" because a game keeps at most 40 tags besides those SCID stores in its index"
    );
    assert_eq!(game.to_pgn().matches("\n[T").count(), 40);
}

#[test]
fn test_a_repeated_tag_replaces_its_value_at_the_limit() {
    let mut tags = numbered_tags(40);
    tags.push("[T00 \"first\"]".to_string());
    tags.push("[T39 \"last\"]".to_string());
    let game = game_with_tag_lines(&tags);
    assert_eq!(game.tags.len(), 40);
    assert_eq!(game.find_tag("T00").map(String::as_str), Some("first"));
    assert_eq!(game.find_tag("T39").map(String::as_str), Some("last"));
    assert!(game.warnings.is_empty());
}

#[test]
fn test_tags_kept_elsewhere_or_dropped_dont_count_toward_the_limit() {
    // Tags with fields of their own, FEN, the first rating tag with a
    // rating, and tags dropped for their length aren't in `Game::tags`.
    let fen = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";
    let mut tags = numbered_tags(40);
    tags.extend(
        [
            "[Site \"s\"]",
            "[Date \"2024.01.02\"]",
            "[Round \"1\"]",
            "[White \"w\"]",
            "[Black \"b\"]",
            "[Result \"*\"]",
            "[ECO \"A00\"]",
            "[EventDate \"2024.01.01\"]",
            "[WhiteElo \"2000\"]",
            "[BlackUSCF \"2100\"]",
        ]
        .map(String::from),
    );
    tags.push(format!("[FEN \"{fen}\"]"));
    tags.push(format!("[Long \"{}\"]", "a".repeat(256)));
    tags.push("[SetUp \"1\"]".to_string());
    let pgn = format!("[Event \"x\"]\n{}\n\n1. Kd2 *\n", tags.join("\n"));
    let game = parse_single_game(&pgn).unwrap();
    assert_eq!(game.tags.len(), 40);
    assert_eq!(
        warning_kinds(&game),
        [
            PgnWarningKind::LongTagValue {
                name: "Long".to_string(),
                length: 256,
            },
            PgnWarningKind::TooManyTags {
                name: "SetUp".to_string(),
            },
        ]
    );
    // Dropping SetUp leaves the start position, which FEN sets on its own.
    assert_eq!(
        game.start_position
            .as_ref()
            .map(|p| Fen::from_position(p, EnPassantMode::Legal).to_string()),
        Some(fen.to_string())
    );
    assert_eq!(game.white_elo, Some(2000));
    assert_eq!(game.black_elo, Some(2100));
    assert_eq!(game.black_rating_type, RatingType::Uscf);
}

/// Each player's rating and its kind.
fn ratings(game: &Game) -> [Option<(u16, RatingType)>; 2] {
    [
        game.white_elo.map(|elo| (elo, game.white_rating_type)),
        game.black_elo.map(|elo| (elo, game.black_rating_type)),
    ]
}

fn tag_names(game: &Game) -> Vec<&str> {
    game.tags.iter().map(|tag| tag.name.as_str()).collect()
}

#[test]
fn test_player_names_are_tidied() {
    // As SCID's `standardPlayerName` does, as `pgn_probe` showed.
    for (written, stored) in [
        ("Carlsen,Magnus", "Carlsen, Magnus"),
        ("Anand,  V", "Anand, V"),
        (" Doe,John", "Doe, John"),
        ("Doe ,  John  ", "Doe , John"),
        ("Carlsen,", "Carlsen,"),
        ("A  B,C", "A  B, C"),
        ("Smith,\tJ\t", "Smith, \tJ"),
        ("a,,b", "a,, b"),
        ("", ""),
        // SCID writes Dutch prefixes as `Van der`.
        ("van der Wiel", "van der Wiel"),
        ("Van Der Sterren", "Van Der Sterren"),
    ] {
        let tags = format!("[White \"{written}\"]\n[Black \"{written}\"]");
        let game = parse_single_game(&pgn_game(&tags, "1. e4 *")).unwrap();
        assert_eq!(game.white, stored, "{written:?}");
        assert_eq!(game.black, stored, "{written:?}");
    }

    // Other tags aren't tidied.
    let game = parse_single_game(&pgn_game("[Site \"Oslo,Norway \"]", "1. e4 *")).unwrap();
    assert_eq!(game.site, "Oslo,Norway ");
}

#[test]
fn test_rating_in_a_player_name() {
    let elo = |rating| Some((rating, RatingType::Elo));
    for (written, stored, rating) in [
        ("Carlsen, Magnus (2850)", "Carlsen, Magnus", elo(2850)),
        ("A (2850)", "A", elo(2850)),
        ("Carlsen, (2850)", "Carlsen,", elo(2850)),
        // SCID finds no rating in these three, because tidying the name
        // changes its length.
        ("Carlsen,Magnus (2850)", "Carlsen, Magnus", elo(2850)),
        ("Anand,  V (2800)", "Anand, V", elo(2800)),
        ("Kasparov (2851) ", "Kasparov", elo(2851)),
        // SCID keeps the second space, as `Carlsen `.
        ("Carlsen  (2850)", "Carlsen", elo(2850)),
        ("B (0000)", "B", None),
        ("Smith (GM)", "Smith (GM)", None),
        ("(123)", "(123)", None),
        ("X (123)", "X (123)", None),
        ("X (12345)", "X (12345)", None),
        ("X(2850)", "X(2850)", None),
        (" (2850)", "(2850)", None),
        ("X (2850)!", "X (2850)!", None),
        ("Y (２８５０)", "Y (２８５０)", None),
    ] {
        let tags = format!("[White \"{written}\"]\n[Black \"{written}\"]");
        let game = parse_single_game(&pgn_game(&tags, "1. e4 *")).unwrap();
        assert_eq!(game.white, stored, "{written:?}");
        assert_eq!(game.black, stored, "{written:?}");
        assert_eq!(ratings(&game), [rating, rating], "{written:?}");
        assert!(game.warnings.is_empty(), "{written:?}: {:?}", game.warnings);
    }
}

#[test]
fn test_rating_tags() {
    // Each case's tags, White's and Black's ratings, and the tags kept as
    // ordinary tags, as `pgn_probe` showed SCID reading them.
    let rating = |elo, kind| Some((elo, kind));
    for (tags, expected, ordinary) in [
        (
            "[WhiteUSCF \"2400\"]\n[BlackDWZ \"2100\"]",
            [
                rating(2400, RatingType::Uscf),
                rating(2100, RatingType::Dwz),
            ],
            vec![],
        ),
        (
            "[WhiteRating \"2000\"]\n[BlackRapid \"2300\"]",
            [
                rating(2000, RatingType::Rating),
                rating(2300, RatingType::Rapid),
            ],
            vec![],
        ),
        (
            "[WhiteICCF \"2500\"]\n[BlackECF \"200\"]",
            [rating(2500, RatingType::Iccf), rating(200, RatingType::Ecf)],
            vec![],
        ),
        // The first rating wins, and later ones are ordinary tags.
        (
            "[White \"Kasparov (2851)\"]\n[WhiteElo \"2700\"]\n\
             [BlackUSCF \"2400\"]\n[BlackElo \"2500\"]",
            [
                rating(2851, RatingType::Elo),
                rating(2400, RatingType::Uscf),
            ],
            vec!["WhiteElo", "BlackElo"],
        ),
        // A rating in the name replaces one read before it.
        (
            "[WhiteElo \"2700\"]\n[White \"X (2600)\"]",
            [rating(2600, RatingType::Elo), None],
            vec![],
        ),
        // A rating of 0, or with no digits, is dropped, and a later rating
        // tag sets the rating.
        (
            "[WhiteDWZ \"?\"]\n[WhiteRating \"2100x\"]\n\
             [Black \"B (0000)\"]\n[BlackRapid \"2300\"]",
            [
                rating(2100, RatingType::Rating),
                rating(2300, RatingType::Rapid),
            ],
            vec![],
        ),
        // Case matters, and FIDE isn't one of SCID's kinds.
        (
            "[WhiteUscf \"2400\"]\n[BlackFIDE \"2400\"]\n[WhiteTitle \"GM\"]",
            [None, None],
            vec!["WhiteUscf", "BlackFIDE", "WhiteTitle"],
        ),
        // Leading whitespace and `+` are skipped. A negative value is no
        // rating, where SCID reads it as 4,000.
        (
            "[WhiteElo \"-5\"]\n[BlackElo \" +2400\"]",
            [None, rating(2400, RatingType::Elo)],
            vec![],
        ),
        ("[WhiteElo \"\"]\n[BlackElo \"-\"]", [None, None], vec![]),
    ] {
        let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
        assert_eq!(ratings(&game), expected, "{tags}");
        assert_eq!(tag_names(&game), ordinary, "{tags}");
        assert!(game.warnings.is_empty(), "{tags}: {:?}", game.warnings);
    }

    // The kind of a rating tag that sets no rating is kept, as SCID keeps
    // it in the index.
    let game = parse_single_game(&pgn_game("[WhiteDWZ \"?\"]", "1. e4 *")).unwrap();
    assert_eq!(game.white_elo, None);
    assert_eq!(game.white_rating_type, RatingType::Dwz);
    assert!(game.tags.is_empty());
}

#[test]
fn test_ratings_above_the_maximum() {
    let tags = "[White \"A (4500)\"]\n[BlackICCF \"4001\"]\n[Annotator \"x\"]\n\
                [WhiteElo \"2000\"]\n[Black \"B\"]";
    let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
    assert_eq!(game.white, "A");
    assert_eq!(
        ratings(&game),
        [
            Some((4000, RatingType::Elo)),
            Some((4000, RatingType::Iccf))
        ]
    );
    let too_large = |tag: &str, rating: &str| PgnWarningKind::RatingTooLarge {
        tag: tag.to_string(),
        rating: rating.to_string(),
    };
    assert_eq!(
        warning_kinds(&game),
        [too_large("White", "4500"), too_large("BlackICCF", "4001")]
    );
    assert_eq!(
        game.warnings[1].to_string(),
        "PGN game 1, line 3: read rating \"4001\" in tag \"BlackICCF\" as 4000, \
         the highest rating SCID stores"
    );

    // A value too large for SCID's 32-bit number is also 4,000.
    for value in ["4294967296", "99999999999999999999999"] {
        let tags = format!("[WhiteElo \"{value}\"]");
        let game = parse_single_game(&pgn_game(&tags, "1. e4 *")).unwrap();
        assert_eq!(game.white_elo, Some(4000), "{value}");
        assert_eq!(warning_kinds(&game), [too_large("WhiteElo", value)]);
    }
}

#[test]
fn test_ratings_are_exported_with_their_kind() {
    let tags = "[WhiteUSCF \"2400\"]\n[WhiteElo \"2500\"]\n[Black \"B (2600)\"]\n\
                [BlackElo \"2700\"]\n[BlackDWZ \"2100\"]";
    let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
    let exported = game.to_pgn();
    // `BlackElo "2700"` would repeat the rating tag written for Black, so it
    // isn't written. SCID writes both.
    let rating_lines: Vec<&str> = exported
        .lines()
        .filter(|line| line.starts_with("[White") || line.starts_with("[Black"))
        .collect();
    assert_eq!(
        rating_lines,
        [
            "[White \"?\"]",
            "[Black \"B\"]",
            "[WhiteUSCF \"2400\"]",
            "[BlackElo \"2600\"]",
            "[WhiteElo \"2500\"]",
            "[BlackDWZ \"2100\"]",
        ]
    );

    let reimported = parse_single_game(&exported).unwrap();
    assert_eq!(ratings(&reimported), ratings(&game));
    assert_eq!(reimported.to_pgn(), exported);
}

#[test]
fn test_rating_tags_that_would_change_the_rating_are_not_exported() {
    // `(0000)` clears the USCF rating, and `WhiteElo` came after a rating,
    // so it is an ordinary tag. Written out, it would become White's rating
    // when read back, so it isn't written. SCID writes it.
    let tags = "[WhiteUSCF \"2400\"]\n[WhiteElo \"2500\"]\n[White \"A (0000)\"]\n\
                [BlackUSCF \"2400\"]\n[BlackElo \"2500\"]";
    let game = parse_single_game(&pgn_game(tags, "1. e4 *")).unwrap();
    assert_eq!(ratings(&game), [None, Some((2400, RatingType::Uscf))]);
    assert_eq!(tag_names(&game), ["WhiteElo", "BlackElo"]);

    let exported = game.to_pgn();
    assert!(!exported.contains("[WhiteElo"), "{exported}");
    assert!(exported.contains("[BlackElo \"2500\"]\n"), "{exported}");
    let reimported = parse_single_game(&exported).unwrap();
    assert_eq!(ratings(&reimported), ratings(&game));
    assert_eq!(reimported.to_pgn(), exported);
}

#[test]
fn test_a_name_still_ending_in_a_rating_loses_it_on_reimport() {
    // Only one rating is removed from a name, as in SCID. The rest of the
    // name still ends in a rating, which reading the export back removes.
    let game = parse_single_game(&pgn_game("[White \"X (2850) (1234)\"]", "1. e4 *")).unwrap();
    assert_eq!(game.white, "X (2850)");
    assert_eq!(ratings(&game)[0], Some((1234, RatingType::Elo)));

    let reimported = parse_single_game(&game.to_pgn()).unwrap();
    assert_eq!(reimported.white, "X");
    assert_eq!(ratings(&reimported)[0], Some((2850, RatingType::Elo)));
}

#[test]
fn test_player_names_are_limited_to_255_bytes_after_tidying() {
    let long_value = |length| PgnWarningKind::LongTagValue {
        name: "White".to_string(),
        length,
    };

    // 255 bytes as written, 256 once tidying adds a space after the comma.
    // The tag is dropped, as a longer tag would be, so the export can be
    // read back.
    let name = format!("{},B", "A".repeat(253));
    let game = parse_single_game(&pgn_game(&format!("[White \"{name}\"]"), "1. e4 *")).unwrap();
    assert_eq!(game.white, "?");
    assert_eq!(warning_kinds(&game), [long_value(256)]);

    // 255 bytes after tidying.
    let name = format!("{},B", "A".repeat(252));
    let game = parse_single_game(&pgn_game(&format!("[White \"{name}\"]"), "1. e4 *")).unwrap();
    assert_eq!(game.white.len(), 255);
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);
    let reimported = parse_single_game(&game.to_pgn()).unwrap();
    assert_eq!(reimported.white, game.white);
    assert!(reimported.warnings.is_empty(), "{:?}", reimported.warnings);

    // The limit applies to the name stored, after its rating is removed.
    let name = format!("{},B (2850)", "A".repeat(246));
    let game = parse_single_game(&pgn_game(&format!("[White \"{name}\"]"), "1. e4 *")).unwrap();
    assert_eq!(game.white, format!("{}, B", "A".repeat(246)));
    assert_eq!(ratings(&game)[0], Some((2850, RatingType::Elo)));
    assert!(game.warnings.is_empty(), "{:?}", game.warnings);

    // A dropped name sets no rating, and leaves the name read before it.
    // 254 bytes as written, and 370 once tidied without its rating.
    let tags = format!("[White \"Kept\"]\n[White \"{}B (2850)\"]", "A,".repeat(123));
    let game = parse_single_game(&pgn_game(&tags, "1. e4 *")).unwrap();
    assert_eq!(game.white, "Kept");
    assert_eq!(game.white_elo, None);
    assert_eq!(warning_kinds(&game), [long_value(370)]);
}

/// A reader that returns at most `size` bytes at a time.
struct Chunked {
    bytes: Vec<u8>,
    pos: usize,
    size: usize,
}

impl std::io::Read for Chunked {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.size.min(buf.len()).min(self.bytes.len() - self.pos);
        buf[..n].copy_from_slice(&self.bytes[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// Each result `parser` yields, with the game number and first line it
/// gives after it.
fn read_all(mut parser: PgnParser) -> Vec<String> {
    let mut results = Vec::new();
    while let Some(result) = parser.next() {
        results.push(format!(
            "{} {} {result:?}",
            parser.game_number(),
            parser.game_line()
        ));
    }
    results
}

/// Every PGN fixture, followed by games written so that read boundaries fall
/// inside UTF-8 characters, bytes that aren't UTF-8, comments, tags, and
/// CRLF line endings, and repeated so that the parser drops the text of the
/// games it has read several times.
fn streaming_corpus() -> Vec<u8> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "pgn"))
        .collect();
    paths.sort();
    let mut once = Vec::new();
    for path in paths {
        once.extend(std::fs::read(path).unwrap());
        once.push(b'\n');
    }
    once.extend_from_slice(
        b"\xEF\xBB\xBFNotes before a game\r\n\
          [Event \"CRLF\"]\r\n[White \"Caf\xE9\"]\r\n\r\n\
          1. e4 {a comment\n[Event \"Not a game\"]\n} e5 (1... c5 {\xF0\x9F\x98\x80}) 2. Nf3 *\r\n\
          \t [Event \"Indented\"]\n\n1. d4 ; a line comment {\n d5 {\xE2\x82\xAC} *\n\
          [Event \"Bad tag]\n[Site \"?\"]\n\n1. d4 d5 1-0\n\
          [Event \"No result\"]\n\n1. c4 \x80\x81\n",
    );
    once.repeat(8)
}

#[test]
fn test_reading_a_stream_matches_reading_bytes() {
    let pgn = streaming_corpus();
    assert!(pgn.len() > 4 * 64 * 1024, "{}", pgn.len());
    let expected = read_all(PgnParser::from_bytes(&pgn));
    // The corpus has failed games, warnings for bytes that aren't UTF-8, and
    // a tag line in a comment.
    assert!(expected.iter().any(|r| r.contains("Err(PgnGame")));
    assert!(expected.iter().any(|r| r.contains("NotUtf8")));
    assert!(expected.iter().any(|r| r.contains("Not a game")));
    assert!(!expected.iter().any(|r| r.contains("Err(Io")));

    for size in [1, 2, 3, 5, 7, 64, 1000, 65_535, 65_537, usize::MAX] {
        let reader = Chunked {
            bytes: pgn.clone(),
            pos: 0,
            size,
        };
        let results = read_all(PgnParser::from_reader(reader));
        assert!(results == expected, "reads of {size} bytes differ");
    }
}

/// A reader that returns `bytes`, then fails.
struct FailingAfter(&'static [u8]);

impl std::io::Read for FailingAfter {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.0.is_empty() {
            return Err(std::io::Error::other("disk on fire"));
        }
        let n = buf.len().min(self.0.len());
        buf[..n].copy_from_slice(&self.0[..n]);
        self.0 = &self.0[n..];
        Ok(n)
    }
}

#[test]
fn test_read_error_ends_the_games() {
    let reader = FailingAfter(b"[Event \"A\"]\n\n1. e4 *\n\n[Event \"B\"]\n\n1. d4");
    let mut parser = PgnParser::from_reader(reader);
    assert_eq!(parser.next().unwrap().unwrap().event, "A");
    // The game being read when the read failed isn't returned.
    match parser.next() {
        Some(Err(Error::Io(err))) => assert_eq!(err.to_string(), "disk on fire"),
        other => panic!("expected a read error, got {other:?}"),
    }
    assert!(parser.next().is_none());

    let mut parser = PgnParser::from_reader(FailingAfter(b"1. e4 e5"));
    assert!(matches!(parser.parse_game(), Err(Error::Io(_))));
}

#[test]
fn test_dates_with_unknown_parts_round_trip() {
    // Every combination of known and unknown parts, for both the game's
    // date and its event date, survives export and import, written as SCID
    // writes them: digits for a known part, `?`s for an unknown one.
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
            "[Event \"E\"]\n[Date \"{text}\"]\n[White \"W\"]\n[Black \"B\"]\n[Result \"*\"]\n[EventDate \"{text}\"]\n\n1. e4 *\n"
        );
        let game = parse_single_game(&pgn).unwrap();
        assert_eq!(game.date, Date::from_string(text), "{text}");
        assert_eq!(game.event_date, Some(Date::from_string(text)), "{text}");

        let exported = game.to_pgn();
        assert!(
            exported.contains(&format!("[Date \"{text}\"]")),
            "{text}: exported as {exported}"
        );
        assert!(
            exported.contains(&format!("[EventDate \"{text}\"]")),
            "{text}: exported as {exported}"
        );

        let reimported = parse_single_game(&exported).unwrap();
        assert_eq!(reimported.date, game.date, "{text}");
        assert_eq!(reimported.event_date, game.event_date, "{text}");
    }
}
