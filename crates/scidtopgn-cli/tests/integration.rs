use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

fn get_workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crate should be two levels below the workspace root")
        .to_path_buf()
}

/// Returns a command for the CLI binary, run from the workspace root so the
/// fixture paths under `tests/data` resolve.
fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_scidtopgn"));
    cmd.current_dir(get_workspace_root());
    cmd
}

#[test]
fn test_cli_count() {
    let output = cli()
        .args(["tests/data/one", "--count"])
        .output()
        .expect("Failed to run CLI");

    assert!(output.status.success(), "--count should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("1 games"),
        "Expected '1 games' in output, got: {}",
        stdout
    );
}

#[test]
fn test_cli_version() {
    let output = cli().arg("--version").output().expect("Failed to run CLI");

    assert!(output.status.success(), "--version should succeed");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("scidtopgn {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn test_cli_output() {
    let output = cli()
        .arg("tests/data/one")
        .output()
        .expect("Failed to run CLI");

    assert!(output.status.success(), "export should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("[Event \"47th ch-Bangahbandhu 2022\"]"));
    assert!(stdout.contains("[White \"Hossain, Enam\"]"));
    assert!(stdout.contains("1. e4 c5"));
    assert!(stdout.contains("1/2-1/2"));
}

#[test]
fn test_cli_five_games() {
    let output = cli()
        .arg("tests/data/five")
        .output()
        .expect("Failed to run CLI");

    assert!(output.status.success(), "export should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let game_count = stdout.matches("[Event \"").count();
    assert_eq!(game_count, 5, "Expected 5 games, found {}", game_count);
}

#[test]
fn test_cli_output_to_file() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let output_path = temp.path().join("output.pgn");

    let output = cli()
        .args(["tests/data/one", "-o"])
        .arg(&output_path)
        .output()
        .expect("Failed to run CLI");

    assert!(output.status.success(), "CLI should succeed");
    assert!(output_path.exists(), "Output file should exist");

    let contents = std::fs::read_to_string(&output_path).expect("Failed to read output");
    assert!(contents.contains("[Event \"47th ch-Bangahbandhu 2022\"]"));
}

#[test]
fn test_cli_import() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = temp.path().join("imported");

    let output = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");

    assert!(
        output.status.success(),
        "Import should succeed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );

    let mut db = scidtopgn::Database::open(&db_path).expect("Failed to open imported database");
    assert_eq!(db.num_games(), 1, "Should have 1 game");

    let game = db.get_game(0).expect("Failed to get game");
    assert_eq!(game.white, "Hossain, Enam");
    assert_eq!(game.black, "Murshed, N");
    assert!(game.eco.is_some(), "ECO should be preserved");

    let pgn = game.to_pgn();
    assert!(
        pgn.contains("1. e4 c5"),
        "Moves should be preserved: {}",
        pgn
    );
}

#[test]
fn test_cli_import_append() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = temp.path().join("append_test");

    let output1 = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(output1.status.success());

    let output2 = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(output2.status.success());

    let db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    assert_eq!(db.num_games(), 2, "Should have 2 games after append");
}

#[test]
fn test_cli_import_overwrite() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = temp.path().join("overwrite_test");

    let output1 = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(output1.status.success());

    let output2 = cli()
        .args(["import", "tests/data/one.pgn", "--overwrite", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(
        output2.status.success(),
        "Overwrite should succeed: {:?}",
        String::from_utf8_lossy(&output2.stderr)
    );

    let db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    assert_eq!(db.num_games(), 1, "Should have 1 game after overwrite");
}

#[test]
fn test_cli_import_removes_the_tree_cache_only_when_it_overwrites() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = temp.path().join("db");
    let stc = db.with_extension("stc");
    let import = |overwrite: &[&str]| {
        let output = cli()
            .args(["import", "tests/data/one.pgn", "-o"])
            .arg(&db)
            .args(overwrite)
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success(), "{output:?}");
    };

    import(&[]);
    std::fs::write(&stc, "cache").expect("Failed to write tree cache");
    import(&[]);
    assert_eq!(std::fs::read(&stc).unwrap(), b"cache", "appending keeps it");

    import(&["--overwrite"]);
    assert!(!stc.exists());
}

const EMPTY_INFO: &str = "Total games: 0\nDeleted games: 0\nActive games: 0\n\
    Player names: 0\nEvent names: 0\nSite names: 0\nRound names: 0\n\
    Years of active games: unknown\n";

#[test]
fn test_cli_import_without_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    for (name, pgn) in [
        ("text", "just text\n"),
        ("open_comment", "[White \"Anand\"]\n\n1. e4 {never closed\n"),
    ] {
        let pgn_path = temp.path().join(name).with_extension("pgn");
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        let db = temp.path().join(name);

        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .arg("-o")
            .arg(&db)
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success(), "{name}: {output:?}");

        let output = cli()
            .arg(&db)
            .arg("--count")
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success(), "{name}: {output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "0 games\n",
            "{name}"
        );
        assert_eq!(info(&db), EMPTY_INFO, "{name}");
    }
}

#[test]
fn test_cli_import_overwrite_without_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = temp.path().join("db");
    let pgn_path = temp.path().join("none.pgn");
    std::fs::write(&pgn_path, "just text\n").expect("Failed to write PGN");

    for pgn in [Path::new("tests/data/one.pgn"), &pgn_path] {
        let output = cli()
            .arg("import")
            .arg(pgn)
            .arg("--overwrite")
            .arg("-o")
            .arg(&db)
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success(), "{output:?}");
    }

    assert_eq!(info(&db), EMPTY_INFO);
}

#[test]
fn test_cli_pgn_roundtrip() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = temp.path().join("roundtrip");
    let pgn_path = temp.path().join("exported.pgn");

    let import_output = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run import");
    assert!(import_output.status.success());

    let export_output = cli()
        .arg("export")
        .arg(&db_path)
        .arg("-o")
        .arg(&pgn_path)
        .output()
        .expect("Failed to run export");
    assert!(export_output.status.success());

    let exported = std::fs::read_to_string(&pgn_path).expect("Failed to read exported");

    assert!(exported.contains("[Event \"47th ch-Bangahbandhu 2022\"]"));
    assert!(exported.contains("[White \"Hossain, Enam\"]"));
    assert!(exported.contains("[ECO \"B36f\"]"));
    assert!(exported.contains("1. e4 c5"));
    assert!(exported.contains("19. Nxe6"));

    let source = std::fs::read_to_string(get_workspace_root().join("tests/data/one.pgn"))
        .expect("Failed to read one.pgn");
    let source = scidtopgn::parse_single_game(&source).expect("Failed to parse one.pgn");
    let reread = scidtopgn::parse_single_game(&exported).expect("Failed to parse exported");
    assert_eq!(reread.result, scidtopgn::GameResult::Draw);
    assert_eq!(reread.white_elo, Some(2372));
    assert_eq!(reread.num_half_moves, source.num_half_moves);
    assert_eq!(reread.to_pgn(), source.to_pgn());
}

// The layout of a .si4 index file, as docs/SI4_FORMAT.md describes
// it. Numbers are big-endian.
const INDEX_HEADER_SIZE: usize = 182;
const INDEX_ENTRY_SIZE: usize = 47;
// Byte offsets in the header of the base type (u32), the auto-load game
// (u24), the description, and the custom flag descriptions, which end the
// header.
const HEADER_BASE_TYPE: usize = 10;
const HEADER_AUTO_LOAD: usize = 17;
const HEADER_DESCRIPTION: usize = 20;
const HEADER_CUSTOM_FLAGS: usize = 128;
// Byte offset of the low byte of an index entry's big-endian flags field
// (offset u32, length u16, length-high u8, then flags u16).
const ENTRY_FLAGS_LOW_BYTE: usize = 8;
// The logical delete flag in that byte.
const ENTRY_DELETE_FLAG: u8 = 1 << 3;
// Byte offset of an index entry's big-endian game-file offset.
const ENTRY_OFFSET: usize = 0;
// Byte offsets of the byte whose low two bits are the high bits of an index
// entry's round ID, and of the ID's low 16 bits.
const ENTRY_ROUND_HIGH: usize = 14;
const ENTRY_ROUND_LOW: usize = 19;
// Byte offset of the low 16 bits of an index entry's White name ID.
const ENTRY_WHITE_LOW: usize = 10;

/// The position of entry `n`, counting from 0, in an index file.
fn entry_pos(n: u32) -> usize {
    INDEX_HEADER_SIZE + n as usize * INDEX_ENTRY_SIZE
}

/// The offset and length of game `n`'s record in the game file of the
/// database at `db`, read from its index entry.
fn record_location(db: &Path, n: u32) -> (u32, u32) {
    let index = std::fs::read(db.with_extension("si4")).expect("Failed to read index");
    let entry = &index[entry_pos(n)..entry_pos(n + 1)];
    let offset = u32::from_be_bytes(entry[ENTRY_OFFSET..ENTRY_OFFSET + 4].try_into().unwrap());
    // The length's 17th bit is the top bit of the byte after its low 16.
    let length =
        u32::from(u16::from_be_bytes([entry[4], entry[5]])) | (u32::from(entry[6] & 0x80) << 9);
    (offset, length)
}

/// Copies a test database into `dir` and sets the logical delete flag on the
/// given entries directly in the copied .si4, leaving every record in place.
fn copy_with_deleted(dir: &std::path::Path, name: &str, deleted: &[u32]) -> std::path::PathBuf {
    let src = get_workspace_root().join("tests/data").join(name);
    let dst = dir.join(name);
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(src.with_extension(ext), dst.with_extension(ext))
            .expect("Failed to copy database");
    }
    set_deleted(&dst, deleted);
    dst
}

/// Sets the logical delete flag on the given entries of the database at
/// `db`, directly in its .si4. No other entry may already be deleted.
fn set_deleted(db: &Path, deleted: &[u32]) {
    let si4 = db.with_extension("si4");
    let mut bytes = std::fs::read(&si4).expect("Failed to read index");
    for &n in deleted {
        bytes[entry_pos(n) + ENTRY_FLAGS_LOW_BYTE] |= ENTRY_DELETE_FLAG;
    }
    std::fs::write(&si4, bytes).expect("Failed to write index");

    let db = scidtopgn::Database::open(db).expect("Failed to open database");
    for n in 0..db.num_games() {
        assert_eq!(
            db.get_entry(n).unwrap().get_delete_flag(),
            deleted.contains(&n)
        );
    }
}

fn database_bytes(db: &std::path::Path) -> Vec<Vec<u8>> {
    ["si4", "sn4", "sg4"]
        .iter()
        .map(|ext| std::fs::read(db.with_extension(ext)).expect("Failed to read database file"))
        .collect()
}

/// Runs the default invocation and the explicit export subcommand, asserting
/// both succeed with identical stdout, and returns that output.
fn export_both_ways(db: &std::path::Path) -> String {
    let bin = env!("CARGO_BIN_EXE_scidtopgn");
    let default = Command::new(bin)
        .arg(db)
        .output()
        .expect("Failed to run CLI");
    let explicit = Command::new(bin)
        .arg("export")
        .arg(db)
        .output()
        .expect("Failed to run CLI");

    for output in [&default, &explicit] {
        assert!(
            output.status.success(),
            "Export should succeed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stdout = String::from_utf8(default.stdout).expect("Output should be UTF-8");
    assert_eq!(
        stdout,
        String::from_utf8_lossy(&explicit.stdout),
        "Both invocations should match"
    );
    stdout
}

#[test]
fn test_cli_export_skips_deleted_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let deleted = [1, 3];
    let db_path = copy_with_deleted(temp.path(), "five", &deleted);
    let before = database_bytes(&db_path);

    let stdout = export_both_ways(&db_path);

    let mut db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    let expected: String = (0..db.num_games())
        .filter(|n| !deleted.contains(n))
        .map(|n| format!("{}\n", db.get_game(n).unwrap().to_pgn()))
        .collect();
    assert_eq!(stdout.matches("[Event \"").count(), 3);
    assert_eq!(
        stdout, expected,
        "Nondeleted games should export in order, unchanged"
    );

    assert_eq!(db.num_games(), 5, "Deleted records should remain");
    assert!(
        database_bytes(&db_path) == before,
        "Export should not modify the database"
    );
}

#[test]
fn test_cli_export_all_deleted() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = copy_with_deleted(temp.path(), "five", &[0, 1, 2, 3, 4]);
    let before = database_bytes(&db_path);

    let stdout = export_both_ways(&db_path);

    assert!(stdout.is_empty(), "Expected no games, got: {}", stdout);
    assert!(
        database_bytes(&db_path) == before,
        "Export should not modify the database"
    );
}

#[test]
fn test_cli_skips_games_the_library_deletes() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = copy_with_deleted(temp.path(), "five", &[]);
    let mut db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    let expected: String = [0, 2, 4]
        .map(|n| format!("{}\n", db.get_game(n).unwrap().to_pgn()))
        .concat();
    db.delete_game(1).expect("Failed to delete game");
    db.delete_game(3).expect("Failed to delete game");
    db.close().expect("Failed to close database");

    assert_eq!(export_both_ways(&db_path), expected);
    assert!(info(&db_path).starts_with("Total games: 5\nDeleted games: 2\nActive games: 3\n"));
}

/// The main lines of the games in `pgn`, in SAN.
fn main_lines(pgn: &str) -> Vec<Vec<String>> {
    scidtopgn::parse_pgn(pgn)
        .expect("PGN should parse")
        .iter()
        .map(|game| {
            let mut sans = Vec::new();
            let mut idx = game.first_move;
            while let Some(i) = idx {
                if game.moves[i].move_data.is_some() {
                    sans.push(game.moves[i].san.clone());
                }
                idx = game.moves[i].next;
            }
            sans
        })
        .collect()
}

#[test]
fn test_cli_import_five_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db_path = temp.path().join("five");

    let output = cli()
        .args(["import", "tests/data/five.pgn", "--on-error", "abort", "-o"])
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
    assert!(exported.status.success());
    let source = std::fs::read_to_string(get_workspace_root().join("tests/data/five.pgn"))
        .expect("Failed to read five.pgn");
    let exported = String::from_utf8_lossy(&exported.stdout);
    assert_eq!(main_lines(&exported), main_lines(&source));
    assert_eq!(main_lines(&exported).len(), 5);
}

const VALID_GAME: &str = "[Event \"Valid\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";
const ILLEGAL_GAME: &str = "[Event \"Illegal\"]\n[Result \"1-0\"]\n\n1. e4 e5 2. Ke3 1-0\n";

fn write_mixed_pgn(dir: &Path) -> PathBuf {
    let path = dir.join("mixed.pgn");
    std::fs::write(&path, [VALID_GAME, ILLEGAL_GAME, VALID_GAME].join("\n"))
        .expect("Failed to write PGN");
    path
}

#[test]
fn test_cli_import_skips_invalid_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = write_mixed_pgn(temp.path());
    let db_path = temp.path().join("mixed");

    let output = cli()
        .arg("import")
        .arg(&pgn)
        .arg("-o")
        .arg(&db_path)
        .arg("--verbose")
        .output()
        .expect("Failed to run CLI");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(
        stderr.contains("Warning: skipping PGN game 2, starting at line 6"),
        "{stderr}"
    );
    assert!(stderr.contains("\"Ke3\""), "{stderr}");
    assert!(stderr.contains("2 games imported, 1 skipped"), "{stderr}");

    let db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    assert_eq!(db.num_games(), 2);
}

#[test]
fn test_cli_import_aborts_on_invalid_game() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = write_mixed_pgn(temp.path());
    let db_path = temp.path().join("mixed");

    let output = cli()
        .arg("import")
        .arg(&pgn)
        .arg("-o")
        .arg(&db_path)
        .args(["--on-error", "abort"])
        .output()
        .expect("Failed to run CLI");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("PGN game 2"), "{stderr}");
    assert!(
        !db_path.with_extension("si4").exists(),
        "an aborted import shouldn't create the database"
    );
}

/// A game whose record, 140,007 bytes long, is too large to store.
fn too_large_game() -> String {
    format!(
        "[Event \"Big\"]\n\n1. d4 {{{}}} d5 *\n",
        "x".repeat(140_000)
    )
}

const TOO_LARGE: &str = "Game is 140007 bytes long; at most 131071 bytes fit";

/// The names of the files in `dir`, sorted.
fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("Failed to read directory")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn test_cli_import_warns_about_games_too_large_to_store() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = temp.path().join("input.pgn");
    let too_large = too_large_game();
    std::fs::write(
        &pgn,
        [ILLEGAL_GAME, VALID_GAME, &too_large, VALID_GAME].join("\n"),
    )
    .expect("Failed to write PGN");
    let import = |db: &str, args: &[&str]| {
        cli()
            .arg("import")
            .arg(&pgn)
            .arg("-o")
            .arg(temp.path().join(db))
            .args(args)
            .output()
            .expect("Failed to run CLI")
    };
    // Numbered with the game before it that failed to parse.
    let warning = format!("skipping PGN game 3, starting at line 11: {TOO_LARGE}");

    let output = import("db", &[]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "Warning: skipping PGN game 1, starting at line 1: Invalid move \"Ke3\" at line 4: illegal san",
            &format!("Warning: {warning}"),
        ]
    );
    assert_eq!(imported_events(&temp.path().join("db")), ["Valid", "Valid"]);

    let output = import("verbose", &["--verbose"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("2 games imported, 2 skipped"), "{stderr}");

    let log = temp.path().join("import.log");
    let output = import("quiet", &["--quiet", "--log", log.to_str().unwrap()]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(
        log_messages(&log).contains(&format!("warning: {warning}")),
        "{:?}",
        log_messages(&log)
    );

    // The new databases' files were moved into place, leaving nothing else.
    let mut expected = vec!["import.log".to_owned(), "input.pgn".to_owned()];
    for db in ["db", "quiet", "verbose"] {
        expected.extend(["sg4", "si4", "sn4"].map(|ext| format!("{db}.{ext}")));
    }
    expected.sort();
    assert_eq!(file_names(temp.path()), expected);
}

#[test]
fn test_cli_import_abort_leaves_the_database_as_it_was() {
    let too_large = too_large_game();
    // A game that can't be stored, and one that can't be read, as the first,
    // a middle, and the last game of the file.
    for (bad, cause) in [
        (&too_large[..], TOO_LARGE),
        (ILLEGAL_GAME, "Invalid move \"Ke3\" at line"),
    ] {
        for position in 0..3 {
            let mut games = vec![VALID_GAME; 2];
            games.insert(position, bad);
            let pgn = games.join("\n");
            let number = position + 1;
            for args in [
                &["--on-error", "abort"][..],
                &["--on-error", "abort", "--overwrite"],
            ] {
                for existing in [false, true] {
                    let case = format!("game {number}, {args:?}, existing {existing}");
                    let temp = TempDir::new().expect("Failed to create temp dir");
                    let db_path = temp.path().join("db");
                    let pgn_path = temp.path().join("input.pgn");
                    if existing {
                        std::fs::write(&pgn_path, VALID_GAME).expect("Failed to write PGN");
                        let output = cli()
                            .arg("import")
                            .arg(&pgn_path)
                            .arg("-o")
                            .arg(&db_path)
                            .output()
                            .expect("Failed to run CLI");
                        assert!(output.status.success());
                    }
                    std::fs::write(&pgn_path, &pgn).expect("Failed to write PGN");
                    let names = file_names(temp.path());
                    let bytes = existing.then(|| database_bytes(&db_path));

                    let output = cli()
                        .arg("import")
                        .arg(&pgn_path)
                        .arg("-o")
                        .arg(&db_path)
                        .args(args)
                        .output()
                        .expect("Failed to run CLI");

                    let stderr = String::from_utf8_lossy(&output.stderr);
                    assert_eq!(output.status.code(), Some(1), "{case}: {stderr}");
                    assert!(
                        stderr.starts_with(&format!("Error: PGN game {number}, ")),
                        "{case}: {stderr}"
                    );
                    assert!(stderr.contains(cause), "{case}: {stderr}");
                    assert_eq!(file_names(temp.path()), names, "{case}");
                    if let Some(bytes) = bytes {
                        assert_eq!(database_bytes(&db_path), bytes, "{case}");
                    }
                }
            }
        }
    }

    // The message for a game that can't be stored names it.
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn_path = temp.path().join("input.pgn");
    std::fs::write(&pgn_path, [VALID_GAME, &too_large, VALID_GAME].join("\n"))
        .expect("Failed to write PGN");
    let output = cli()
        .arg("import")
        .arg(&pgn_path)
        .arg("-o")
        .arg(temp.path().join("db"))
        .args(["--on-error", "abort"])
        .output()
        .expect("Failed to run CLI");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("Error: PGN game 2, starting at line 6\n\nCaused by:\n    {TOO_LARGE}\n")
    );
}

#[test]
fn test_cli_import_stops_when_the_input_cant_be_read() {
    // On Unix, a directory opens, and reading it fails.
    for mode in ["skip", "abort"] {
        for existing in [false, true] {
            let case = format!("{mode}, existing {existing}");
            let temp = TempDir::new().expect("Failed to create temp dir");
            let db_path = temp.path().join("db");
            if existing {
                let pgn_path = temp.path().join("input.pgn");
                std::fs::write(&pgn_path, VALID_GAME).expect("Failed to write PGN");
                let output = cli()
                    .arg("import")
                    .arg(&pgn_path)
                    .arg("-o")
                    .arg(&db_path)
                    .output()
                    .expect("Failed to run CLI");
                assert!(output.status.success());
            }
            let input = temp.path().join("input");
            std::fs::create_dir(&input).expect("Failed to create directory");
            let names = file_names(temp.path());
            let bytes = existing.then(|| database_bytes(&db_path));

            let output = cli()
                .arg("import")
                .arg(&input)
                .arg("-o")
                .arg(&db_path)
                .args(["--on-error", mode])
                .output()
                .expect("Failed to run CLI");

            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{case}: {stderr}");
            #[cfg(unix)]
            assert!(
                stderr.starts_with(&format!("Error: Failed to read '{}'", input.display())),
                "{case}: {stderr}"
            );
            assert_eq!(file_names(temp.path()), names, "{case}");
            if let Some(bytes) = bytes {
                assert_eq!(database_bytes(&db_path), bytes, "{case}");
            }
        }
    }
}

#[test]
fn test_cli_import_reads_stdin_as_it_reads_a_file() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn_path = temp.path().join("input.pgn");
    let pgn: String = [VALID_GAME, ILLEGAL_GAME, VALID_GAME].join("\n");
    std::fs::write(&pgn_path, &pgn).expect("Failed to write PGN");
    let mut stderrs = Vec::new();
    for (input, name) in [(pgn_path.as_os_str(), "file"), ("-".as_ref(), "stdin")] {
        let db_path = temp.path().join(name);
        let output = cli()
            .arg("import")
            .arg(input)
            .arg("-o")
            .arg(&db_path)
            .arg("--verbose")
            .stdin(std::fs::File::open(&pgn_path).expect("Failed to open PGN"))
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{name}: {stderr}");
        assert_eq!(imported_events(&db_path), ["Valid", "Valid"], "{name}");
        // Progress aside, the messages are the same.
        let messages: Vec<_> = stderr
            .lines()
            .filter(|line| !line.starts_with("Processed "))
            .map(str::to_owned)
            .collect();
        stderrs.push((messages, stderr));
    }
    let (file, stdin) = (&stderrs[0], &stderrs[1]);
    assert_eq!(file.0, stdin.0);
    assert!(
        file.0
            .last()
            .is_some_and(|line| line.starts_with("Done. 2 games imported, 1 skipped.")),
        "{}",
        file.1
    );
    // A file reports its tenths. Stdin, whose size isn't known, reports the
    // games read once a second, so not in an import this short.
    assert_eq!(import_progress(&file.1).len(), 10, "{}", file.1);
    assert!(!stdin.1.contains("Processed"), "{}", stdin.1);
}

/// Returns the length of the tags at the start of game record `record`:
/// the compact event date (255), common tags stored by code (241 to 254),
/// and tags stored by name, up to and including the 0 that ends them.
fn tags_len(record: &[u8]) -> usize {
    let mut pos = 0;
    loop {
        let code = record[pos];
        pos += 1;
        match code {
            0 => return pos,
            255 => pos += 3,
            code if code > 240 => pos += 1 + usize::from(record[pos]),
            name_len => {
                pos += usize::from(name_len);
                pos += 1 + usize::from(record[pos]);
            }
        }
    }
}

/// Replaces the first move of game `game`, counting from 0, which starts
/// with 1.e4 (piece 12, value 15), with the illegal exf3. Returns the
/// position of the changed byte in the game's record.
fn corrupt_first_move(db: &Path, game: u32) -> usize {
    let offset = record_location(db, game).0 as usize;
    let sg4 = db.with_extension("sg4");
    let mut bytes = std::fs::read(&sg4).expect("Failed to read .sg4");
    // The flags byte comes before the first move.
    let first_move = offset + tags_len(&bytes[offset..]) + 1;
    assert_eq!(bytes[first_move], 0xCF, "game {game} starts with 1.e4");
    bytes[first_move] = 0xC2;
    std::fs::write(&sg4, bytes).expect("Failed to write .sg4");
    first_move - offset
}

#[test]
fn test_cli_export_names_corrupt_game() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "one", &[]);
    let byte = corrupt_first_move(&db, 0);

    let output = cli().arg(&db).output().expect("Failed to run CLI");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("SCID game 1"), "{stderr}");
    let damaged = format!("Damaged game data at byte {byte}");
    assert!(stderr.contains(&damaged), "{stderr}");
    assert!(stderr.contains("invalid move byte 0xc2"), "{stderr}");
}

#[test]
fn test_cli_rejects_other_versions() {
    for version in [300u16, 401] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let db = copy_with_deleted(temp.path(), "five", &[]);
        let si4 = db.with_extension("si4");
        let mut bytes = std::fs::read(&si4).expect("Failed to read index");
        bytes[8..10].copy_from_slice(&version.to_be_bytes());
        std::fs::write(&si4, bytes).expect("Failed to write index");
        let before = database_bytes(&db);
        let merged = temp.path().join("merged");

        let db_arg = db.to_str().expect("temp path should be UTF-8");
        let merged_arg = merged.to_str().expect("temp path should be UTF-8");
        let runs: [&[&str]; 6] = [
            &[db_arg],
            &["export", db_arg, "--count"],
            &["info", db_arg],
            &["validate", db_arg],
            &["merge", db_arg, "-o", merged_arg],
            &["import", "tests/data/five.pgn", "-o", db_arg],
        ];
        for args in runs {
            let output = cli().args(args).output().expect("Failed to run CLI");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{args:?}: {stderr}");
            for expected in [
                db_arg,
                "index file (.si4)",
                &format!("Unsupported SCID format version {version}"),
                "only SCID vs. PC 4 databases (version 400) are supported",
            ] {
                assert!(stderr.contains(expected), "{args:?}: {stderr}");
            }
            assert_eq!(database_bytes(&db), before, "{args:?} changed the database");
        }
        assert!(
            !merged.with_extension("si4").exists(),
            "merge created its output"
        );
    }
}

/// Imports `pgn` with `--verbose` and returns the database and stderr.
fn import_pgn(dir: &Path, pgn: &str) -> (PathBuf, String) {
    let pgn_path = dir.join("input.pgn");
    std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
    let db_path = dir.join("imported");
    let output = cli()
        .arg("import")
        .arg(&pgn_path)
        .arg("-o")
        .arg(&db_path)
        .arg("--verbose")
        .output()
        .expect("Failed to run CLI");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");
    (db_path, stderr)
}

fn imported_events(db_path: &Path) -> Vec<String> {
    let mut db = scidtopgn::Database::open(db_path).expect("Failed to open database");
    db.games()
        .map(|game| game.expect("Failed to read game").event)
        .collect()
}

#[test]
fn test_cli_import_keeps_game_after_unterminated_tag() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn =
        "[Event \"Broken]\n\n1. d4 d5 *\n\n[Event \"Good\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";
    let (db_path, stderr) = import_pgn(temp.path(), pgn);
    assert!(stderr.contains("Warning: skipping PGN game 1"), "{stderr}");
    assert!(stderr.contains("1 games imported, 1 skipped"), "{stderr}");
    assert_eq!(imported_events(&db_path), ["Good"]);
}

#[test]
fn test_cli_import_recovers_at_indented_tags() {
    for indent in ["  ", "\t"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn = [
            format!("{indent}[Event \"First\"]\n\n1. e4 e5 1-0\n"),
            format!("{indent}[Event \"Illegal\"]\n\n1. Ke3 *\n"),
            format!("{indent}[Event \"Last\"]\n{indent}[Result \"1-0\"]\n\n1. d4 d5 1-0\n"),
        ]
        .join("\n");
        let (db_path, stderr) = import_pgn(temp.path(), &pgn);
        assert!(stderr.contains("Warning: skipping PGN game 2"), "{stderr}");
        assert!(stderr.contains("2 games imported, 1 skipped"), "{stderr}");
        assert_eq!(imported_events(&db_path), ["First", "Last"]);
    }
}

#[test]
fn test_cli_import_recovers_past_line_comments() {
    for comment in ["; brace in a line comment: {", "% note {"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn = format!(
            "[Event \"Bad\"]\n\n1. Ke3 *\n{comment}\n\n[Event \"Good\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n"
        );
        let (db_path, stderr) = import_pgn(temp.path(), &pgn);
        assert!(stderr.contains("Warning: skipping PGN game 1"), "{stderr}");
        assert!(stderr.contains("1 games imported, 1 skipped"), "{stderr}");
        assert_eq!(imported_events(&db_path), ["Good"]);
    }
}

#[test]
fn test_cli_import_keeps_text_before_games() {
    let pgn = "Games from the 2026 club championship.\nDownloaded from example.org.\n\n\
        [Event \"First\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0 [Round 2 notes]\n\n\
        Round 2 starts here.\n\n\
        [Event \"Second\"]\n[Result \"0-1\"]\n\n1. d4 zz d5 0-1\n";
    for mode in ["skip", "abort"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn_path = temp.path().join("pregame.pgn");
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        let db_path = temp.path().join("pregame");
        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .arg("-o")
            .arg(&db_path)
            .args(["--on-error", mode, "--verbose"])
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode}: {stderr}");
        assert!(
            stderr.contains("Warning: PGN game 2, line 14: skipped unknown text \"zz\""),
            "{mode}: {stderr}"
        );
        assert!(
            stderr.contains("2 games imported, 0 skipped"),
            "{mode}: {stderr}"
        );
        assert_eq!(imported_events(&db_path), ["First", "Second"]);

        // The text is stored and exported as each game's first comment.
        let output = cli().arg(&db_path).output().expect("Failed to run CLI");
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains(
                "{Games from the 2026 club championship.\nDownloaded from example.org.} 1. e4 e5"
            ),
            "{stdout}"
        );
        assert!(
            stdout.contains("{[Round 2 notes]\n\nRound 2 starts here.} 1. d4 d5"),
            "{stdout}"
        );
    }
}

#[test]
fn test_cli_export_of_a_comment_with_braces_imports_again() {
    let pgn = "a } 1-0 {b\n\n[Event \"A\"]\n[Result \"*\"]\n\n1. e4 *\n\n\
               [Event \"B\"]\n[Result \"0-1\"]\n\n1. d4 0-1\n";
    let export = |db: &Path| {
        let output = cli().arg(db).output().expect("Failed to run CLI");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("PGN should be UTF-8")
    };

    let first = TempDir::new().expect("Failed to create temp dir");
    let (db_path, _) = import_pgn(first.path(), pgn);
    let exported = export(&db_path);
    assert!(exported.contains("{a ) 1-0 (b} 1. e4\n*\n"), "{exported}");

    // The export imports without warnings, as the same games.
    let second = TempDir::new().expect("Failed to create temp dir");
    let (db_path, stderr) = import_pgn(second.path(), &exported);
    assert!(!stderr.contains("Warning"), "{stderr}");
    assert!(stderr.contains("2 games imported, 0 skipped"), "{stderr}");
    assert_eq!(imported_events(&db_path), ["A", "B"]);
    assert_eq!(export(&db_path), exported);
}

#[test]
fn test_cli_export_of_a_name_with_a_line_feed_imports_again() {
    // Issue #153's reproduction: `one` with a name file whose first player
    // is `A`, a line feed, and `B`. Its export used to lose White, the event,
    // and the site when it was imported again.
    let temp = TempDir::new().expect("Failed to create temp dir");
    let source = temp.path().join("lf");
    for ext in ["si4", "sg4"] {
        std::fs::copy(
            get_workspace_root().join(format!("tests/data/one.{ext}")),
            source.with_extension(ext),
        )
        .expect("Failed to copy fixture");
    }
    let mut names = b"Scid.sn\0".to_vec();
    names.extend([0; 4]);
    for n in [2u32, 1, 1, 1, 1, 1, 1, 1] {
        names.extend_from_slice(&n.to_be_bytes()[1..]);
    }
    names.extend_from_slice(b"\0\0\x01\x03A\nB\0\x01\x01\x01\0Z");
    names.extend_from_slice(b"\0\0\x01\x01E\0\0\x01\x01S\0\0\x01\x011");
    std::fs::write(source.with_extension("sn4"), &names).expect("Failed to write names");

    let output = cli().arg(&source).output().expect("Failed to run CLI");
    assert!(output.status.success());
    let exported = String::from_utf8(output.stdout).expect("PGN should be UTF-8");
    assert!(exported.contains("[White \"A B\"]\n"), "{exported}");
    assert_eq!(
        std::fs::read(source.with_extension("sn4")).expect("Failed to read names"),
        names,
        "export doesn't change the name file"
    );

    let (db_path, stderr) = import_pgn(temp.path(), &exported);
    assert!(!stderr.contains("Warning"), "{stderr}");
    assert!(stderr.contains("1 games imported, 0 skipped"), "{stderr}");
    let game = scidtopgn::Database::open(&db_path)
        .expect("Failed to open database")
        .get_game(0)
        .expect("Failed to read game");
    assert_eq!(
        [game.white, game.black, game.event, game.site, game.round],
        ["A B", "Z", "E", "S", "1"]
    );
}

#[test]
fn test_cli_import_accepts_tag_pairs_across_lines() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn_path = temp.path().join("split.pgn");
    std::fs::write(
        &pgn_path,
        "[Event\r\n \"Good\"]\r\n[Result \"1-0\"\r\n]\r\n\r\n1. e4 e5 1-0\r\n",
    )
    .expect("Failed to write PGN");
    let db_path = temp.path().join("split");
    let output = cli()
        .arg("import")
        .arg(&pgn_path)
        .arg("-o")
        .arg(&db_path)
        .args(["--on-error", "abort"])
        .output()
        .expect("Failed to run CLI");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(imported_events(&db_path), ["Good"]);
    let mut db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
    assert_eq!(
        db.get_game(0).expect("Failed to read game").result,
        scidtopgn::GameResult::White
    );
}

#[test]
fn test_cli_import_accepts_delimiters_attached_to_moves() {
    let pgn = "[Event \"A\"]\n\n1. e4; comment\n e5 *\n\n[Event \"B\"]\n\n1. d4$1 d5*\n";
    for mode in ["skip", "abort"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn_path = temp.path().join("adjacent.pgn");
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        let db_path = temp.path().join("adjacent");
        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .arg("-o")
            .arg(&db_path)
            .args(["--on-error", mode])
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode}: {stderr}");
        assert!(!stderr.contains("Warning"), "{mode}: {stderr}");
        let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
        assert!(exported.status.success(), "{mode}");
        assert_eq!(
            main_lines(&String::from_utf8_lossy(&exported.stdout)),
            [["e4", "e5"], ["d4", "d5"]],
            "{mode}"
        );
    }
}

#[test]
fn test_cli_import_prints_warnings_and_keeps_the_game() {
    let pgn = "[Event \"Castled\"]\n[Result \"1-0\"]\n\n1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5\n4. Ke2 Ke7 5. Ke1 Ke8 6. O-O zz 1-0\n\n[Event \"Plain\"]\n\n1. d4 d5 *\n";
    for mode in ["skip", "abort"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn_path = temp.path().join("input.pgn");
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        let db_path = temp.path().join("imported");
        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .arg("-o")
            .arg(&db_path)
            .args(["--on-error", mode, "--verbose"])
            .output()
            .expect("Failed to run CLI");

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode}: {stderr}");
        assert!(
            stderr.contains(
                "Warning: PGN game 1, line 5: \"O-O\" castles without the castling right"
            ),
            "{mode}: {stderr}"
        );
        assert!(
            stderr.contains("Warning: PGN game 1, line 5: skipped unknown text \"zz\""),
            "{mode}: {stderr}"
        );
        assert!(
            stderr.contains("2 games imported, 0 skipped"),
            "{mode}: {stderr}"
        );
        assert_eq!(imported_events(&db_path), ["Castled", "Plain"]);

        // The castle is exported like any other.
        let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
        assert!(exported.status.success());
        let exported = String::from_utf8_lossy(&exported.stdout);
        assert!(exported.contains("6. O-O"), "{exported}");
    }
}

#[test]
fn test_cli_import_reads_text_that_isnt_utf8_as_windows_1252() {
    let pgn = b"[Event \"\xe9v\xe9nement\"]\n[White \"M\xfcller\"]\n\n1. e4 *\n";
    for mode in ["skip", "abort"] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let pgn_path = temp.path().join("latin1.pgn");
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        // From a file, and from stdin.
        for (input, name) in [(pgn_path.as_os_str(), "file"), ("-".as_ref(), "stdin")] {
            let db_path = temp.path().join(name);
            let output = cli()
                .arg("import")
                .arg(input)
                .arg("-o")
                .arg(&db_path)
                .args(["--on-error", mode])
                .stdin(std::fs::File::open(&pgn_path).expect("Failed to open PGN"))
                .output()
                .expect("Failed to run CLI");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{mode} {name}: {stderr}");
            assert_eq!(
                stderr, "Warning: PGN game 1, line 1: read text that isn't UTF-8 as Windows-1252\n",
                "{mode} {name}"
            );

            let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
            assert!(exported.status.success(), "{mode} {name}");
            let exported = String::from_utf8(exported.stdout).expect("Output should be UTF-8");
            assert!(
                exported.contains("[Event \"événement\"]\n"),
                "{mode} {name}: {exported}"
            );
            assert!(
                exported.contains("[White \"Müller\"]\n"),
                "{mode} {name}: {exported}"
            );
        }
    }
}

/// The warnings for the names of `tests/data/mixed` that aren't UTF-8.
const MIXED_WARNINGS: &str =
    "Warning: read player name \"Müller, Hans\" that isn't UTF-8 as Windows-1252\n\
    Warning: read event name \"Événement\" that isn't UTF-8 as Windows-1252\n";

#[test]
fn test_cli_reads_names_that_arent_utf8() {
    // #49: export, append, and info failed for these databases.
    let output = cli()
        .arg("tests/data/mixed")
        .output()
        .expect("Failed to run CLI");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(stderr, MIXED_WARNINGS);
    let exported = String::from_utf8(output.stdout).expect("Output should be UTF-8");
    assert_eq!(exported.matches("Müller, Hans\"]").count(), 3, "{exported}");
    assert_eq!(
        exported.matches("[Event \"Événement\"]").count(),
        2,
        "{exported}"
    );

    let output = cli()
        .args(["info", "tests/data/mixed"])
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), MIXED_WARNINGS);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Player names: 4\n"), "{stdout}");

    assert_eq!(
        validate(&get_workspace_root().join("tests/data/mixed"), &[]),
        (
            Some(0),
            format!("{MIXED_WARNINGS}3 games checked, 0 damaged, 0 name problems\n")
        )
    );

    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = temp.path().join("mixed");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::copy(
            get_workspace_root()
                .join("tests/data/mixed")
                .with_extension(ext),
            db.with_extension(ext),
        )
        .expect("Failed to copy fixture");
    }
    let output = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db)
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), MIXED_WARNINGS);

    // The names were written as UTF-8, and the two Müllers merged.
    let stdout = info(&db);
    assert!(stdout.contains("Total games: 4\n"), "{stdout}");
    assert!(stdout.contains("Player names: 5\n"), "{stdout}");
    assert!(stdout.contains("Event names: 3\n"), "{stdout}");
}

#[test]
fn test_cli_import_drops_tags_too_long_to_store() {
    // #53: these imported, but the database couldn't be read back.
    let long_tag = format!(
        "[Event \"x\"]\n[Annotator \"{}\"]\n\n1. e4 e5 *\n",
        "y".repeat(300)
    );
    let long_name = format!(
        "[Event \"x\"]\n[White \"{}\"]\n\n1. e4 e5 *\n",
        "é".repeat(200)
    );
    let temp = TempDir::new().expect("Failed to create temp dir");
    for (name, pgn, warning) in [
        (
            "long-tag",
            long_tag,
            "dropped tag \"Annotator\" because its value is 300 bytes, more than 255",
        ),
        (
            "long-name",
            long_name,
            "dropped tag \"White\" because its value is 400 bytes, more than 255",
        ),
    ] {
        let pgn_path = temp.path().join(format!("{name}.pgn"));
        std::fs::write(&pgn_path, pgn).expect("Failed to write PGN");
        let db_path = temp.path().join(name);
        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .arg("-o")
            .arg(&db_path)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{name}: {stderr}");
        assert_eq!(
            stderr,
            format!("Warning: PGN game 1, line 2: {warning}\n"),
            "{name}"
        );

        let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
        let stdout = String::from_utf8(exported.stdout).expect("Output should be UTF-8");
        assert!(exported.status.success(), "{name}: {stdout}");
        assert!(stdout.contains("[White \"?\"]\n"), "{name}: {stdout}");
        assert!(!stdout.contains("Annotator"), "{name}: {stdout}");
        assert!(stdout.contains("1. e4 e5"), "{name}: {stdout}");
    }
}

#[test]
fn test_cli_round_trip_keeps_annotations_and_variations() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn_path = temp.path().join("nag.pgn");
    std::fs::write(
        &pgn_path,
        "[Event \"x\"]\n\n1. e4 $1 e5 {after e5} 2. Nf3 $2 (2. f4 $5) *\n",
    )
    .expect("Failed to write PGN");
    let db_path = temp.path().join("nag");
    let output = cli()
        .arg("import")
        .arg(&pgn_path)
        .arg("-o")
        .arg(&db_path)
        .output()
        .expect("Failed to run CLI");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
    assert!(exported.status.success());
    let stdout = String::from_utf8_lossy(&exported.stdout);
    assert!(stdout.contains("[Event \"x\"]\n"), "{stdout}");
    assert!(
        stdout.contains("1. e4 ! e5 {after e5} 2. Nf3 ? (2. f4 !?)\n*\n"),
        "{stdout}"
    );
}

#[test]
fn test_cli_without_arguments() {
    let output = cli().output().expect("Failed to run CLI");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr
            .contains("Specify a database or use a subcommand (export/import/info/validate/merge)"),
        "{stderr}"
    );
}

#[test]
fn test_cli_export_keeps_an_existing_output_file() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let output_path = temp.path().join("out.pgn");
    std::fs::write(&output_path, "keep").expect("Failed to write file");

    for args in [&["tests/data/one"][..], &["export", "tests/data/one"]] {
        let output = cli()
            .args(args)
            .arg("-o")
            .arg(&output_path)
            .output()
            .expect("Failed to run CLI");
        assert!(!output.status.success(), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("exists. Use --overwrite to replace."),
            "{stderr}"
        );
        assert_eq!(std::fs::read_to_string(&output_path).unwrap(), "keep");
    }

    let output = cli()
        .args(["export", "tests/data/one", "--overwrite", "-o"])
        .arg(&output_path)
        .output()
        .expect("Failed to run CLI");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pgn = std::fs::read_to_string(&output_path).unwrap();
    assert!(pgn.starts_with("[Event "), "{pgn}");
}

#[test]
fn test_cli_missing_inputs() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let missing = temp.path().join("missing");

    let output = cli().arg(&missing).output().expect("Failed to run CLI");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Failed to open database"), "{stderr}");

    let output = cli()
        .arg("import")
        .arg(missing.with_extension("pgn"))
        .arg("-o")
        .arg(temp.path().join("db"))
        .output()
        .expect("Failed to run CLI");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The message differs by platform; the error code doesn't.
    assert!(stderr.contains("(os error 2)"), "{stderr}");
    assert!(!temp.path().join("db.si4").exists());
}

#[test]
fn test_cli_redirected_progress_matches_piped_progress() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("stderr.txt");
    let piped = cli()
        .args(["tests/data/five", "--verbose"])
        .output()
        .unwrap();
    let redirected = cli()
        .args(["tests/data/five", "--verbose"])
        .stderr(std::fs::File::create(&path).unwrap())
        .output()
        .unwrap();
    assert!(piped.status.success());
    assert!(redirected.status.success());
    assert_eq!(redirected.stdout, piped.stdout);
    assert_eq!(std::fs::read(path).unwrap(), piped.stderr);
    assert!(!piped.stderr.contains(&b'\r'));
    assert!(!piped.stderr.contains(&b'\x1b'));
}

#[test]
fn test_cli_verbose_progress() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    // Over 64 KB, so that the file is read in more than one block.
    let pgn: String = (1..=3000)
        .map(|n| format!("[Event \"Game {n}\"]\n\n1. e4 *\n\n"))
        .collect();
    assert!(pgn.len() > 64 * 1024);
    let (db_path, stderr) = import_pgn(temp.path(), &pgn);
    let progress = import_progress(&stderr);
    let percents: Vec<u64> = progress.iter().map(|&(percent, _)| percent).collect();
    assert_eq!(
        percents,
        (1..=10).map(|n| n * 10).collect::<Vec<_>>(),
        "{stderr}"
    );
    assert!(progress.is_sorted_by_key(|&(_, games)| games), "{stderr}");
    assert!(progress[0].1 < 3000, "{stderr}");
    assert_eq!(progress[9], (100, 3000), "{stderr}");
    assert!(!stderr.contains("Parsed"), "{stderr}");

    let output = cli()
        .arg(&db_path)
        .arg("--verbose")
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let tenths: String = (1..=10)
        .map(|n| format!("Processed {}% ({}/3000 games)\n", n * 10, n * 300))
        .collect();
    assert_eq!(stderr, format!("{tenths}Done. 3000 games exported.\n"));

    // Importing again appends, and --overwrite replaces.
    let pgn_path = temp.path().join("input.pgn");
    for (args, message, count) in [
        (&[][..], "Appending to existing database", 6000),
        (&["--overwrite"], "Overwriting existing database", 3000),
    ] {
        let output = cli()
            .arg("import")
            .arg(&pgn_path)
            .args(args)
            .arg("-o")
            .arg(&db_path)
            .arg("--verbose")
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(message), "{stderr}");
        let db = scidtopgn::Database::open(&db_path).expect("Failed to open database");
        assert_eq!(db.num_games(), count, "{args:?}");
    }
}

#[test]
fn test_cli_round_trip_keeps_games_without_moves() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let fen = "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/8/4K3 w - - 0 1\"]\n";
    let pgn = format!(
        "[Event \"A\"]\n[Result \"*\"]\n\n*\n\n\
         [Event \"B\"]\n[Result \"1-0\"]\n\n{{only a comment}} 1-0\n\n\
         [Event \"C\"]\n[Result \"1/2-1/2\"]\n{fen}\n1/2-1/2\n"
    );
    let (db_path, _) = import_pgn(temp.path(), &pgn);
    assert_eq!(imported_events(&db_path), ["A", "B", "C"]);

    let exported = cli().arg(&db_path).output().expect("Failed to run CLI");
    assert!(exported.status.success());
    let stdout = String::from_utf8_lossy(&exported.stdout);
    assert!(stdout.contains("[Result \"*\"]\n\n*\n"), "{stdout}");
    assert!(
        stdout.contains("[Result \"1-0\"]\n\n{only a comment}\n1-0\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("[Result \"1/2-1/2\"]\n{fen}\n1/2-1/2\n")),
        "{stdout}"
    );
}

/// Runs the CLI on `db` with `args`, without and then with the `export`
/// subcommand.
fn export_outputs(db: &Path, args: &[&str]) -> [std::process::Output; 2] {
    [&[][..], &["export"][..]].map(|subcommand| {
        cli()
            .args(subcommand)
            .arg(db)
            .args(args)
            .output()
            .expect("Failed to run CLI")
    })
}

#[test]
fn test_cli_count_includes_deleted_games() {
    for (deleted, exported) in [(&[][..], 5), (&[1, 3][..], 3), (&[0, 1, 2, 3, 4][..], 0)] {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let db = copy_with_deleted(temp.path(), "five", deleted);
        for output in export_outputs(&db, &["--count"]) {
            assert!(output.status.success(), "{deleted:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                "5 games\n",
                "{deleted:?}"
            );
        }
        let pgn = export_both_ways(&db);
        assert_eq!(pgn.matches("[Event \"").count(), exported, "{deleted:?}");
    }

    for args in [&["--help"][..], &["export", "--help"]] {
        let output = cli().args(args).output().expect("Failed to run CLI");
        assert!(output.status.success(), "{args:?}");
        let help = String::from_utf8_lossy(&output.stdout);
        assert!(
            help.contains(
                "This includes logically deleted games, so it can be more than the number exported"
            ),
            "{help}"
        );
    }
}

/// The PGN that export writes for the given games, counting from 0.
fn pgn_of(db: &Path, games: &[u32]) -> String {
    let mut db = scidtopgn::Database::open(db).expect("Failed to open database");
    games
        .iter()
        .map(|&n| format!("{}\n", db.get_game(n).unwrap().to_pgn()))
        .collect()
}

#[test]
fn test_cli_export_selected_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    // Game 3 is deleted.
    let db = copy_with_deleted(temp.path(), "five", &[2]);
    for (games, expected) in [
        ("2", &[1][..]),
        ("4,1-2,2", &[0, 1, 3]),
        ("2-4", &[1, 3]),
        ("3", &[]),
        ("5,1-5", &[0, 1, 3, 4]),
    ] {
        for output in export_outputs(&db, &["--games", games]) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{games}: {stderr}");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                pgn_of(&db, expected),
                "{games}"
            );
        }
    }
}

#[test]
fn test_cli_export_rejects_bad_game_selections() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let out = temp.path().join("out.pgn");
    let out = out.to_str().expect("temp path should be UTF-8");
    let five = Path::new("tests/data/five");
    for (games, message) in [
        ("0", "games are numbered from 1"),
        ("3-1", "the range 3-1 ends before it starts"),
        ("x", "\"x\" isn't a game number"),
        ("1,,2", "\"\" isn't a game number"),
        ("6", "--games: no game 6 in the database, which has 5 games"),
        (
            "2,4-9",
            "--games: no game 9 in the database, which has 5 games",
        ),
    ] {
        for output in export_outputs(five, &["--games", games, "-o", out]) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{games}");
            assert!(stderr.contains(message), "{games}: {stderr}");
            assert!(!Path::new(out).exists(), "{games}: no output file");
        }
    }

    for output in export_outputs(five, &["--games", "1", "--count"]) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("cannot be used with"), "{stderr}");
    }
}

#[test]
fn test_cli_verbose_progress_for_selected_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    // Game 3 is deleted, and still counts toward the progress.
    let db = copy_with_deleted(temp.path(), "five", &[2]);
    for output in export_outputs(&db, &["--games", "2-4", "--verbose"]) {
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!("{}Done. 2 games exported.\n", progress_of_3())
        );
    }

    let pgn: String = (1..=3)
        .map(|n| format!("[Event \"Game {n}\"]\n\n1. e4 *\n\n"))
        .collect();
    let (_, stderr) = import_pgn(temp.path(), &pgn);
    // The file is read at once, before the first game, and the last tenth
    // is reported once every game is read.
    let mut expected: Vec<_> = (1..=9).map(|n| (n * 10, 1)).collect();
    expected.push((100, 3));
    assert_eq!(import_progress(&stderr), expected, "{stderr}");
}

/// The progress lines `import --verbose` writes to `stderr` for a file: the
/// percentage of the file read and the games read.
fn import_progress(stderr: &str) -> Vec<(u64, u64)> {
    stderr
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("Processed ")?;
            let (percent, games) = rest.split_once("% (")?;
            let games = games.strip_suffix(" games)")?;
            Some((percent.parse().unwrap(), games.parse().unwrap()))
        })
        .collect()
}

/// The progress `--verbose` reports for 3 games: each tenth once, with
/// the game that reached it.
fn progress_of_3() -> String {
    (1..=10u32)
        .map(|tenth| {
            let done = (tenth * 3).div_ceil(10);
            format!("Processed {}% ({done}/3 games)\n", tenth * 10)
        })
        .collect()
}

/// Runs `info` on `db` and returns its output.
fn info(db: &Path) -> String {
    let output = cli()
        .arg("info")
        .arg(db)
        .output()
        .expect("Failed to run CLI");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    String::from_utf8(output.stdout).expect("Output should be UTF-8")
}

#[test]
fn test_cli_info() {
    let names = "Player names: 10\nEvent names: 3\nSite names: 3\nRound names: 5\n";
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[1, 3]);
    assert_eq!(
        info(&db),
        format!(
            "Total games: 5\nDeleted games: 2\nActive games: 3\n{names}\
             Years of active games: 2022-2022\n"
        )
    );

    set_deleted(&db, &[0, 1, 2, 3, 4]);
    assert_eq!(
        info(&db),
        format!(
            "Total games: 5\nDeleted games: 5\nActive games: 0\n{names}\
             Years of active games: unknown\n"
        )
    );
}

#[test]
fn test_cli_info_years() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = "[Event \"A\"]\n[Date \"2005.03.01\"]\n\n1. e4 *\n\n\
               [Event \"B\"]\n[Date \"2020.??.??\"]\n\n1. d4 *\n\n\
               [Event \"C\"]\n\n1. c4 *\n\n\
               [Event \"D\"]\n[Date \"1990.01.01\"]\n\n1. f4 *\n";
    let (db, _) = import_pgn(temp.path(), pgn);
    assert!(
        info(&db).ends_with("Active games: 4\nPlayer names: 1\nEvent names: 4\nSite names: 1\nRound names: 1\nYears of active games: 1990-2020\n"),
        "{}",
        info(&db)
    );

    // Deleted games don't count.
    set_deleted(&db, &[1]);
    assert!(info(&db).ends_with("Years of active games: 1990-2005\n"));

    let temp = TempDir::new().expect("Failed to create temp dir");
    let (db, _) = import_pgn(temp.path(), "[Event \"C\"]\n\n1. c4 *\n");
    assert!(info(&db).ends_with("Years of active games: unknown\n"));
}

#[test]
fn test_cli_info_reads_only_the_index_and_name_files() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let sg4 = db.with_extension("sg4");
    let expected = info(&db);

    // Read-only, so it can't be opened for writing as `Database::open` does.
    let mut permissions = std::fs::metadata(&sg4).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&sg4, permissions.clone()).unwrap();
    assert_eq!(info(&db), expected);
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    std::fs::set_permissions(&sg4, permissions).unwrap();

    // Damaged, so export fails.
    std::fs::write(&sg4, []).expect("Failed to truncate .sg4");
    let output = cli().arg(&db).output().expect("Failed to run CLI");
    assert!(!output.status.success(), "export should fail");
    assert_eq!(info(&db), expected);

    // Missing, so the database can't be opened.
    std::fs::remove_file(&sg4).expect("Failed to remove .sg4");
    let output = cli()
        .arg("info")
        .arg(&db)
        .output()
        .expect("Failed to run CLI");
    assert!(!output.status.success(), "info should fail");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(stderr.contains("SCID game file (.sg4)"), "{stderr}");
}

/// Runs `validate` on `db` with `args`, checks that it writes nothing to
/// stdout or to the database, and returns its exit status and stderr.
fn validate(db: &Path, args: &[&str]) -> (Option<i32>, String) {
    let before = database_bytes(db);
    let output = cli()
        .arg("validate")
        .arg(db)
        .args(args)
        .output()
        .expect("Failed to run CLI");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(database_bytes(db), before, "the database changed");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    (output.status.code(), stderr)
}

#[test]
fn test_cli_validate_undamaged_database() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[1, 3]);
    assert_eq!(
        validate(&db, &[]),
        (
            Some(0),
            "5 games checked, 0 damaged, 0 name problems\n".to_owned()
        )
    );

    let empty = temp.path().join("empty");
    scidtopgn::Database::create(&empty)
        .and_then(|db| db.close())
        .expect("Failed to create database");
    assert_eq!(
        validate(&empty, &[]),
        (
            Some(0),
            "0 games checked, 0 damaged, 0 name problems\n".to_owned()
        )
    );
}

/// The error `validate` reports for a game whose first move
/// [`corrupt_first_move`] replaced, given the changed byte's position.
fn illegal_first_move(byte: usize) -> String {
    let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    format!("Damaged game data at byte {byte}: invalid move byte 0xc2 (e2f3 is illegal) in {start}")
}

#[test]
fn test_cli_validate_reports_damaged_active_and_deleted_games() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let second = corrupt_first_move(&db, 1);
    let fourth = corrupt_first_move(&db, 3);
    // Game 3 is deleted but undamaged.
    set_deleted(&db, &[2, 3]);

    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        format!(
            "Warning: SCID game 2: {}\n\
             Warning: SCID game 4 (deleted): {}\n\
             5 games checked, 2 damaged, 0 name problems\n",
            illegal_first_move(second),
            illegal_first_move(fourth)
        )
    );
}

#[test]
fn test_cli_validate_reports_records_past_the_end_of_the_game_file() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let (offset, length) = record_location(&db, 4);
    std::fs::OpenOptions::new()
        .write(true)
        .open(db.with_extension("sg4"))
        .and_then(|sg4| sg4.set_len(u64::from(offset)))
        .expect("Failed to truncate .sg4");

    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        format!(
            "Warning: SCID game 5: Game data at byte {offset}, {length} bytes long, \
             is past the end of the game file\n\
             5 games checked, 1 damaged, 0 name problems\n"
        )
    );
}

#[test]
fn test_cli_validate_continues_past_a_record_past_the_end_of_the_game_file() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let fourth = corrupt_first_move(&db, 3);

    // Point game 2's entry at the end of the game file, leaving its length
    // and every other entry as they were.
    let end = std::fs::metadata(db.with_extension("sg4"))
        .expect("Failed to read .sg4")
        .len() as u32;
    let si4 = db.with_extension("si4");
    let mut index = std::fs::read(&si4).expect("Failed to read index");
    let pos = entry_pos(1) + ENTRY_OFFSET;
    index[pos..pos + 4].copy_from_slice(&end.to_be_bytes());
    std::fs::write(&si4, index).expect("Failed to write index");
    let (offset, length) = record_location(&db, 1);
    assert_eq!(offset, end);
    assert!(length > 0);

    // The games after game 2 are still read: game 4's damage is reported.
    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        format!(
            "Warning: SCID game 2: Game data at byte {end}, {length} bytes long, \
             is past the end of the game file\n\
             Warning: SCID game 4: {}\n\
             5 games checked, 2 damaged, 0 name problems\n",
            illegal_first_move(fourth)
        )
    );
}

#[test]
fn test_cli_validate_reads_a_read_only_database() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let second = corrupt_first_move(&db, 1);
    let _read_only = ReadOnlyFiles::new(&db);
    // The files can't be opened for writing, so validate passes only if it
    // opens them read-only.
    assert!(scidtopgn::Database::open(&db).is_err());

    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        format!(
            "Warning: SCID game 2: {}\n5 games checked, 1 damaged, 0 name problems\n",
            illegal_first_move(second)
        )
    );
}

#[test]
fn test_cli_validate_quiet_writes_only_the_log() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    corrupt_first_move(&db, 0);
    let (_, stderr) = validate(&db, &[]);

    let log = temp.path().join("run.log");
    let log_arg = log.to_str().expect("temp path should be UTF-8");
    assert_eq!(
        validate(&db, &["--quiet", "--log", log_arg]),
        (Some(1), String::new())
    );
    let messages = log_messages(&log);
    assert_eq!(messages, as_log_lines(&stderr));
    assert_eq!(messages.len(), 2, "{messages:?}");
}

#[test]
fn test_cli_validate_fails_with_2_when_it_cant_check() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let missing = temp.path().join("missing");
    for quiet in [&[][..], &["--quiet"]] {
        let output = cli()
            .arg("validate")
            .arg(&missing)
            .args(quiet)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{stderr}");
        assert!(output.stdout.is_empty());
        if quiet.is_empty() {
            assert!(
                stderr.starts_with("Error: Failed to open database '"),
                "{stderr}"
            );
        } else {
            assert!(stderr.is_empty(), "{stderr}");
        }
    }

    // The log can't be any of the database's files. `validate` checks that
    // each one is left unchanged.
    let db = copy_with_deleted(temp.path(), "five", &[]);
    for ext in ["si4", "sn4", "sg4"] {
        let file = db.with_extension(ext);
        let (status, stderr) = validate(&db, &["--log", file.to_str().unwrap()]);
        assert_eq!(status, Some(2), "{ext}: {stderr}");
        assert!(stderr.contains("is the same file as"), "{ext}: {stderr}");
        // No game was checked.
        assert!(!stderr.contains("games checked"), "{ext}: {stderr}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_cli_validate_fails_with_2_when_the_log_cant_be_written() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let clean = "5 games checked, 0 damaged, 0 name problems\n".to_owned();
    let second = corrupt_first_move(&db, 1);
    let damaged = format!(
        "Warning: SCID game 2: {}\n5 games checked, 1 damaged, 0 name problems\n",
        illegal_first_move(second)
    );
    let clean_dir = temp.path().join("clean");
    std::fs::create_dir(&clean_dir).expect("Failed to create dir");
    let undamaged = copy_with_deleted(&clean_dir, "five", &[]);

    for (db, report) in [(&undamaged, clean), (&db, damaged)] {
        for quiet in [false, true] {
            let mut args = vec!["--log", "/dev/full"];
            args.extend(quiet.then_some("--quiet"));
            let (status, stderr) = validate(db, &args);
            // Every game is checked, but the log is missing messages, so
            // the check didn't finish, whether or not games are damaged.
            assert_eq!(status, Some(2), "{args:?}: {stderr}");
            if quiet {
                assert_eq!(stderr, "", "{args:?}");
            } else {
                // The failure is reported once, at the first write.
                let (error, rest) = stderr.split_once('\n').expect("an error line");
                assert!(
                    error.starts_with("Error: Failed to write log '/dev/full': "),
                    "{stderr}"
                );
                assert_eq!(rest, report, "{args:?}");
            }
        }
    }
}

/// Makes the files of a database read-only, and restores their permissions
/// when dropped, even if the test fails, so its directory can be removed.
struct ReadOnlyFiles(Vec<(PathBuf, std::fs::Permissions)>);

impl ReadOnlyFiles {
    fn new(db: &Path) -> Self {
        Self::with_extensions(db, &["si4", "sn4", "sg4"])
    }

    fn with_extensions(db: &Path, extensions: &[&str]) -> Self {
        let mut files = Self(Vec::new());
        for ext in extensions {
            let path = db.with_extension(ext);
            let original = std::fs::metadata(&path)
                .expect("Failed to read permissions")
                .permissions();
            let mut read_only = original.clone();
            read_only.set_readonly(true);
            std::fs::set_permissions(&path, read_only).expect("Failed to make file read-only");
            files.0.push((path, original));
        }
        files
    }
}

impl Drop for ReadOnlyFiles {
    fn drop(&mut self) {
        for (path, original) in &self.0 {
            // A panic while unwinding would abort the test run.
            let _ = std::fs::set_permissions(path, original.clone());
        }
    }
}

#[test]
fn test_cli_import_names_a_database_it_cant_write() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let games = export_both_ways(&db);
    let before = database_bytes(&db);
    let _read_only = ReadOnlyFiles::with_extensions(&db, &["si4"]);

    let output = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db)
        .output()
        .expect("Failed to run CLI");
    assert!(!output.status.success(), "import should fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Failed to write database"), "{stderr}");
    assert!(stderr.contains("five.si4' is read-only"), "{stderr}");

    // The new game's record stays in the game file, unused.
    let after = database_bytes(&db);
    assert_eq!(after[..2], before[..2]);
    assert!(after[2].starts_with(&before[2]));
    assert_eq!(export_both_ways(&db), games);
}

#[test]
fn test_cli_exports_a_read_only_database() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let expected = export_both_ways(&db);
    let selected = pgn_of(&db, &[1, 2]);
    let before = database_bytes(&db);
    let _read_only = ReadOnlyFiles::new(&db);

    assert_eq!(export_both_ways(&db), expected);
    for output in export_outputs(&db, &["--count"]) {
        assert!(output.status.success(), "{output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "5 games\n");
    }
    for output in export_outputs(&db, &["--games", "2-3"]) {
        assert!(output.status.success(), "{output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), selected);
    }
    for (n, subcommand) in [&[][..], &["export"][..]].into_iter().enumerate() {
        let pgn = temp.path().join(format!("five{n}.pgn"));
        let output = cli()
            .args(subcommand)
            .arg(&db)
            .arg("-o")
            .arg(&pgn)
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            std::fs::read_to_string(&pgn).expect("Failed to read output"),
            expected
        );
    }

    // Import still opens the database for writing, so it fails.
    let output = cli()
        .args(["import", "tests/data/one.pgn", "-o"])
        .arg(&db)
        .output()
        .expect("Failed to run CLI");
    assert!(!output.status.success(), "import should fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("SCID game file (.sg4)"), "{stderr}");

    assert_eq!(database_bytes(&db), before);
}

#[test]
fn test_cli_quiet_import_writes_nothing_to_stderr() {
    let castled = "[Event \"Castled\"]\n[Result \"1-0\"]\n\n1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5\n4. Ke2 Ke7 5. Ke1 Ke8 6. O-O 1-0\n";
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, [castled, ILLEGAL_GAME, VALID_GAME].join("\n"))
        .expect("Failed to write PGN");

    for (flag, warns) in [("--on-error=skip", true), ("--quiet", false)] {
        let db = temp.path().join(flag.trim_start_matches('-'));
        let output = cli()
            .arg("import")
            .arg(&pgn)
            .arg("-o")
            .arg(&db)
            .arg(flag)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{flag}: {stderr}");
        assert_eq!(
            stderr.contains(
                "Warning: PGN game 1, line 5: \"O-O\" castles without the castling right"
            ),
            warns,
            "{flag}: {stderr}"
        );
        assert_eq!(
            stderr.contains("Warning: skipping PGN game 2"),
            warns,
            "{flag}: {stderr}"
        );
        if !warns {
            assert!(stderr.is_empty(), "{flag}: {stderr}");
        }
        assert_eq!(imported_events(&db), ["Castled", "Valid"], "{flag}");
    }
}

#[test]
fn test_cli_quiet_hides_errors() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let missing = temp.path().join("missing");
    let missing = missing.to_str().expect("temp path should be UTF-8");
    let db = temp.path().join("db");
    let db = db.to_str().expect("temp path should be UTF-8");
    for args in [
        &[missing, "--quiet"][..],
        &["export", missing, "-q"],
        &["info", missing, "--quiet"],
        &["import", missing, "-o", db, "--quiet"],
    ] {
        let output = cli().args(args).output().expect("Failed to run CLI");
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(output.stderr.is_empty(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }

    // A command's results are still written.
    let five = Path::new("tests/data/five");
    for output in export_outputs(five, &["--quiet"]) {
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.matches("[Event \"").count(), 5);
    }
    for output in export_outputs(five, &["--count", "--quiet"]) {
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "5 games\n");
    }
    let output = cli()
        .args(["info", "tests/data/five", "--quiet"])
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("Total games: 5\n"));

    // --quiet and --verbose can't be combined without --log.
    for args in [
        &["tests/data/five", "-q", "-v"][..],
        &["export", "tests/data/five", "--quiet", "--verbose"],
        &["import", "tests/data/five.pgn", "-o", db, "-q", "-v"],
    ] {
        let output = cli().args(args).output().expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        assert!(stderr.contains("--log <PATH>"), "{args:?}: {stderr}");
    }
    assert!(!Path::new(db).with_extension("si4").exists());
}

#[test]
fn test_cli_rejects_options_before_a_subcommand() {
    // Run in the temp dir with relative paths, so the suggested command
    // needs no quoting on any platform.
    let temp = TempDir::new().expect("Failed to create temp dir");
    copy_with_deleted(temp.path(), "five", &[]);
    for (args, fixed) in [
        (
            &["--games", "6", "export", "five", "-o", "out.pgn"][..],
            "scidtopgn export five -o out.pgn --games 6",
        ),
        (
            &["--games", "1", "export", "five", "-o", "out.pgn"],
            "scidtopgn export five -o out.pgn --games 1",
        ),
        (
            &["--quiet", "export", "missing"],
            "scidtopgn export missing --quiet",
        ),
    ] {
        let output = cli()
            .current_dir(temp.path())
            .args(args)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains(fixed), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(
            !temp.path().join("out.pgn").exists(),
            "{args:?}: nothing is exported"
        );
    }
}

/// The lines of the log at `path`, after the line that starts the run.
fn log_messages(path: &Path) -> Vec<String> {
    let log = std::fs::read_to_string(path).expect("Failed to read log");
    let mut lines = log.lines();
    let start = lines.next().unwrap_or_default();
    assert!(
        start.starts_with(&format!(
            "info: Running scidtopgn {}: ",
            env!("CARGO_PKG_VERSION")
        )),
        "{log}"
    );
    lines.map(str::to_owned).collect()
}

/// The log lines for messages written to stderr as `stderr`.
fn as_log_lines(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .map(|line| match line.strip_prefix("Warning: ") {
            Some(warning) => format!("warning: {warning}"),
            None => format!("info: {line}"),
        })
        .collect()
}

#[test]
fn test_cli_quiet_import_writes_warnings_to_the_log() {
    let castled = "[Event \"Castled\"]\n[Result \"1-0\"]\n\n1. e4 e5 2. Nf3 Nf6 3. Bc4 Bc5\n4. Ke2 Ke7 5. Ke1 Ke8 6. O-O 1-0\n";
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, [castled, ILLEGAL_GAME, VALID_GAME].join("\n"))
        .expect("Failed to write PGN");

    for verbose in [&[][..], &["--verbose"]] {
        // Import into a new database named the same each time, so that the
        // messages are the same.
        let import = |args: &[&str]| {
            let dir = TempDir::new().expect("Failed to create temp dir");
            let output = cli()
                .current_dir(dir.path())
                .arg("import")
                .arg(&pgn)
                .args(["-o", "db"])
                .args(verbose)
                .args(args)
                .output()
                .expect("Failed to run CLI");
            (output, imported_events(&dir.path().join("db")))
        };
        let (shown, _) = import(&[]);
        assert!(shown.status.success());
        let stderr = String::from_utf8_lossy(&shown.stderr);

        let log = temp.path().join(format!("import{}.log", verbose.len()));
        let (quiet, events) = import(&["--quiet", "--log", log.to_str().unwrap()]);
        assert!(quiet.status.success(), "{verbose:?}");
        assert!(quiet.stdout.is_empty(), "{verbose:?}");
        assert!(quiet.stderr.is_empty(), "{verbose:?}");

        // The log has the messages stderr would have, at the same verbosity.
        let messages = log_messages(&log);
        assert_eq!(messages, as_log_lines(&stderr), "{verbose:?}");
        assert!(
            messages.contains(
                &"warning: PGN game 1, line 5: \"O-O\" castles without the castling right"
                    .to_owned()
            ),
            "{messages:?}"
        );
        assert!(
            messages
                .iter()
                .any(|line| line.starts_with("warning: skipping PGN game 2")),
            "{messages:?}"
        );
        assert_eq!(
            messages
                .iter()
                .any(|line| line.starts_with("info: Processed ")),
            !verbose.is_empty(),
            "{messages:?}"
        );
        assert_eq!(events, ["Castled", "Valid"]);
    }
}

#[test]
fn test_cli_logs_errors() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let missing = temp.path().join("missing");
    let existing = temp.path().join("out.pgn");
    std::fs::write(&existing, "keep").expect("Failed to write file");
    let log = temp.path().join("run.log");
    let log_arg = log.to_str().unwrap();

    for (db, args, error) in [
        (&missing, &[][..], "error: Failed to open database '"),
        (
            &PathBuf::from("tests/data/five"),
            &["-o", existing.to_str().unwrap()],
            "error: Output file '",
        ),
    ] {
        for (without, with) in export_outputs(db, args)
            .into_iter()
            .zip(export_outputs(db, &[args, &["--log", log_arg]].concat()))
        {
            assert_eq!(with.status.code(), Some(1));
            assert_eq!(with.status.code(), without.status.code());
            assert_eq!(with.stderr, without.stderr);
        }
        let messages = log_messages(&log);
        std::fs::remove_file(&log).expect("Failed to remove log");
        // The runs without and with the subcommand each log the error, and
        // the second starts with its own first line.
        assert_eq!(messages.len(), 3, "{messages:?}");
        assert!(messages[0].starts_with(error), "{messages:?}");
        assert!(
            messages[1].starts_with("info: Running scidtopgn"),
            "{messages:?}"
        );
        assert_eq!(messages[0], messages[2]);
    }
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "keep");

    let output = cli()
        .arg("info")
        .arg(&missing)
        .args(["--quiet", "--log", log_arg])
        .output()
        .expect("Failed to run CLI");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    let messages = log_messages(&log);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(
        messages[0].starts_with("error: Failed to open database '")
            && messages[0].contains("(os error 2)"),
        "{messages:?}"
    );
}

#[test]
fn test_cli_appends_to_the_log() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let log = temp.path().join("run.log");
    std::fs::write(&log, "earlier\n").expect("Failed to write log");
    for _ in 0..2 {
        let output = cli()
            .args(["tests/data/five", "--count", "--log"])
            .arg(&log)
            .output()
            .expect("Failed to run CLI");
        assert!(output.status.success());
        // Results aren't logged.
        assert_eq!(String::from_utf8_lossy(&output.stdout), "5 games\n");
    }
    let log = std::fs::read_to_string(&log).expect("Failed to read log");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 3, "{log}");
    assert_eq!(lines[0], "earlier");
    assert!(lines[1].starts_with("info: Running scidtopgn"), "{log}");
    assert!(lines[1].contains(" --count --log "), "{log}");
    assert_eq!(lines[1], lines[2]);
}

#[test]
fn test_cli_fails_before_touching_files_when_the_log_cant_be_opened() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let log = temp.path().join("missing").join("run.log");
    let out = temp.path().join("out.pgn");
    let db = temp.path().join("db");

    let export = cli()
        .args(["tests/data/five", "-o"])
        .arg(&out)
        .arg("--log")
        .arg(&log)
        .output()
        .expect("Failed to run CLI");
    let import = cli()
        .args(["import", "tests/data/five.pgn", "-o"])
        .arg(&db)
        .arg("--log")
        .arg(&log)
        .output()
        .expect("Failed to run CLI");
    for output in [export, import] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(
            stderr.starts_with("Error: Failed to open log '"),
            "{stderr}"
        );
    }
    assert!(!out.exists());
    assert!(!db.with_extension("si4").exists());
    assert!(!log.exists());

    let output = cli()
        .args(["tests/data/five", "--quiet", "--log"])
        .arg(&log)
        .output()
        .expect("Failed to run CLI");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    assert!(output.stdout.is_empty());
}

#[test]
fn test_cli_rejects_a_log_that_is_a_file_of_the_command() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, VALID_GAME).expect("Failed to write PGN");
    let before = database_bytes(&db);

    let dir = temp.path().to_str().unwrap();
    for args in [
        // A new output file, named differently.
        &["five", "-o", "out.pgn", "--log", "./out.pgn"][..],
        &["export", "five", "-o", "out.pgn", "--log", "out.pgn"],
        &["five", "--count", "--log", "five.sg4"],
        &["info", "five", "--log", "./five.sn4"],
        &["import", "input.pgn", "-o", "five", "--log", "input.pgn"],
        &["import", "input.pgn", "-o", "five", "--log", "five.si4"],
        &["import", "input.pgn", "-o", "new", "--log", "new.sg4"],
        &["merge", "five", "-o", "new", "--log", "./five.si4"],
        &["merge", "five", "-o", "new", "--log", "new.sn4"],
        // Import and merge remove the output's tree cache.
        &["import", "input.pgn", "-o", "new", "--log", "new.stc"],
        &["merge", "five", "-o", "new", "--log", "new.stc"],
    ] {
        let output = cli()
            .current_dir(dir)
            .args(args)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {stderr}");
        assert!(stderr.contains("is the same file as"), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
    assert!(!temp.path().join("out.pgn").exists());
    assert!(!temp.path().join("new.sg4").exists());
    assert!(!temp.path().join("new.si4").exists());
    assert!(!temp.path().join("new.stc").exists());
    assert_eq!(database_bytes(&db), before);
    assert_eq!(std::fs::read_to_string(&pgn).unwrap(), VALID_GAME);
}

#[cfg(target_os = "linux")]
#[test]
fn test_cli_fails_when_the_log_cant_be_written() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let out = temp.path().join("out.pgn");
    for (quiet, stderr_lines) in [(false, 1), (true, 0)] {
        let _ = std::fs::remove_file(&out);
        let output = cli()
            .args(["tests/data/five", "--verbose", "--log", "/dev/full", "-o"])
            .arg(&out)
            .args(quiet.then_some("--quiet"))
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        // The export finishes, but fails for the log.
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert_eq!(
            stderr
                .matches("Error: Failed to write log '/dev/full'")
                .count(),
            stderr_lines,
            "{stderr}"
        );
        if !quiet {
            assert!(stderr.contains("Done. 5 games exported."), "{stderr}");
        }
        let pgn = std::fs::read_to_string(&out).expect("Failed to read output");
        assert_eq!(pgn.matches("[Event \"").count(), 5);
    }
}

/// Runs the CLI in `dir` with `args`, and checks that it refuses the log as
/// a file of the command, silently with `-q`.
fn assert_log_refused(dir: &Path, args: &[&str]) {
    let output = cli()
        .current_dir(dir)
        .args(args)
        .output()
        .expect("Failed to run CLI");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{args:?}: {stderr}");
    if args.contains(&"-q") {
        assert!(stderr.is_empty(), "{args:?}: {stderr}");
    } else {
        assert!(stderr.contains("is the same file as"), "{args:?}: {stderr}");
        assert!(
            !stderr.contains("couldn't be removed"),
            "{args:?}: {stderr}"
        );
    }
    assert!(output.stdout.is_empty(), "{args:?}");
}

#[test]
fn test_cli_rejects_a_log_hard_linked_to_a_file_of_the_command() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[]);
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, VALID_GAME).expect("Failed to write PGN");
    let out = temp.path().join("out.pgn");
    std::fs::write(&out, "keep").expect("Failed to write file");
    let before = database_bytes(&db);

    for (target, args) in [
        ("five.sn4", &["info", "five"][..]),
        ("five.sg4", &["five", "--count"]),
        (
            "out.pgn",
            &["export", "five", "-o", "out.pgn", "--overwrite"],
        ),
        ("input.pgn", &["import", "input.pgn", "-o", "new"]),
        ("five.si4", &["import", "input.pgn", "-o", "five"]),
    ] {
        let log = temp.path().join("run.log");
        std::fs::hard_link(temp.path().join(target), &log).expect("Failed to link");
        assert_log_refused(temp.path(), &[args, &["--log", "run.log"]].concat());
        std::fs::remove_file(&log).expect("Failed to remove link");
    }
    assert_eq!(database_bytes(&db), before);
    assert_eq!(std::fs::read_to_string(&pgn).unwrap(), VALID_GAME);
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    assert!(!temp.path().join("new.si4").exists());
}

#[cfg(unix)]
#[test]
fn test_cli_rejects_a_log_that_links_to_a_file_not_yet_written() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, [ILLEGAL_GAME, VALID_GAME].join("\n")).expect("Failed to write PGN");
    copy_with_deleted(temp.path(), "five", &[]);
    let log = temp.path().join("run.log");

    for (target, args) in [
        ("db.sg4", &["import", "input.pgn", "-o", "db", "-q"][..]),
        ("db.si4", &["import", "input.pgn", "-o", "db"]),
        (
            "out.pgn",
            &["export", "five", "-o", "out.pgn", "--overwrite"],
        ),
    ] {
        std::os::unix::fs::symlink(target, &log).expect("Failed to link");
        assert_log_refused(temp.path(), &[args, &["--log", "run.log"]].concat());
        assert_eq!(std::fs::read_link(&log).unwrap(), Path::new(target));
        assert!(!temp.path().join(target).exists(), "{target}");
        std::fs::remove_file(&log).expect("Failed to remove link");
    }
    for ext in ["si4", "sn4", "sg4"] {
        assert!(!temp.path().join("db").with_extension(ext).exists());
    }
}

#[cfg(unix)]
#[test]
fn test_cli_keeps_command_file_links_when_refusing_a_log() {
    use std::os::unix::fs::symlink;

    let temp = TempDir::new().expect("Failed to create temp dir");
    copy_with_deleted(temp.path(), "five", &[]);
    let dir = temp.path();
    std::fs::write(dir.join("valid.pgn"), VALID_GAME).expect("Failed to write PGN");

    for (links, args, created) in [
        // A command file links to the log, which doesn't exist yet.
        (
            &[("out.pgn", "run.log")][..],
            &["export", "five", "-o", "out.pgn", "--log", "run.log"][..],
            "run.log",
        ),
        (
            &[("input.pgn", "run.log")],
            &["import", "input.pgn", "-o", "db", "--log", "run.log"],
            "run.log",
        ),
        (
            &[("db.sg4", "run.log")],
            &["import", "valid.pgn", "-o", "db", "--log", "run.log"],
            "run.log",
        ),
        // Both link to a file that doesn't exist yet.
        (
            &[("out.pgn", "target"), ("run.log", "target")],
            &[
                "export",
                "five",
                "-o",
                "out.pgn",
                "--overwrite",
                "--log",
                "run.log",
            ],
            "target",
        ),
    ] {
        for (link, target) in links {
            symlink(target, dir.join(link)).expect("Failed to link");
        }
        assert_log_refused(dir, args);
        for (link, target) in links {
            assert_eq!(
                std::fs::read_link(dir.join(link)).ok().as_deref(),
                Some(Path::new(target)),
                "{args:?}: {link}"
            );
        }
        assert!(!dir.join(created).exists(), "{args:?}: {created}");
        for (link, _) in links {
            std::fs::remove_file(dir.join(link)).expect("Failed to remove link");
        }
    }
    assert!(!dir.join("db.si4").exists());
}

#[test]
fn test_cli_rejects_a_new_log_named_like_a_command_file_in_another_case() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    // Only a file system that ignores case makes the two names one file.
    std::fs::write(temp.path().join("probe"), "").expect("Failed to write file");
    if !temp.path().join("PROBE").exists() {
        return;
    }
    let pgn = temp.path().join("input.pgn");
    std::fs::write(&pgn, VALID_GAME).expect("Failed to write PGN");
    copy_with_deleted(temp.path(), "five", &[]);

    for (args, created) in [
        (
            &["import", "input.pgn", "-o", "db", "--log", "DB.SG4"][..],
            "db.sg4",
        ),
        (
            &[
                "export",
                "five",
                "-o",
                "out.pgn",
                "--overwrite",
                "--log",
                "OUT.PGN",
            ],
            "out.pgn",
        ),
    ] {
        assert_log_refused(temp.path(), args);
        assert!(!temp.path().join(created).exists(), "{args:?}");
    }
    assert!(!temp.path().join("db.si4").exists());
}

/// Runs `merge` with `args`, and returns its exit status and stderr. It
/// never writes to stdout.
fn merge(args: &[&std::ffi::OsStr]) -> (Option<i32>, String) {
    let output = cli()
        .arg("merge")
        .args(args)
        .output()
        .expect("Failed to run CLI");
    assert!(output.stdout.is_empty(), "{output:?}");
    (
        output.status.code(),
        String::from_utf8(output.stderr).expect("stderr should be UTF-8"),
    )
}

/// Copies the fixture `name` into `dir`.
fn copy_fixture(dir: &Path, name: &str) -> PathBuf {
    copy_with_deleted(dir, name, &[])
}

#[test]
fn test_cli_merge_copies_every_game_in_order() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let one = copy_fixture(temp.path(), "one");
    // `one` is given twice, and its games are copied twice.
    let sources = [
        copy_with_deleted(temp.path(), "five", &[1, 3]),
        one.clone(),
        copy_fixture(temp.path(), "annotated"),
        copy_fixture(temp.path(), "latin1"),
        one,
    ];
    let before: Vec<_> = sources.iter().map(|db| database_bytes(db)).collect();
    let expected: String = sources.iter().map(|db| export_both_ways(db)).collect();
    // The files can't be opened for writing, so merge passes only if it
    // opens them read-only. Each database is made read-only once, so that
    // dropping the guards makes every file writable again.
    let _read_only: Vec<_> = sources[..4]
        .iter()
        .map(|db| ReadOnlyFiles::new(db))
        .collect();

    let merged = temp.path().join("merged");
    let mut args: Vec<&std::ffi::OsStr> = sources.iter().map(|db| db.as_os_str()).collect();
    args.extend(["-o".as_ref(), merged.as_os_str()]);
    let (status, stderr) = merge(&args);
    assert_eq!(status, Some(0), "{stderr}");
    let latin1 = "Warning: read player name \"Müller, Hans\" that isn't UTF-8 as Windows-1252\n";
    assert!(stderr.starts_with(latin1), "{stderr}");
    assert!(
        stderr.ends_with(&format!(
            "Done. 11 games merged from 5 databases into {}.\n",
            merged.display()
        )),
        "{stderr}"
    );

    assert_eq!(export_both_ways(&merged), expected);
    let db = scidtopgn::Database::open(&merged).expect("Failed to open database");
    let deleted: Vec<u32> = (0..db.num_games())
        .filter(|&n| db.get_entry(n).unwrap().get_delete_flag())
        .collect();
    assert_eq!(deleted, [1, 3]);
    // The names are stored as UTF-8, so exporting doesn't warn.
    assert!(db.converted_names().is_empty());
    for (db, before) in sources.iter().zip(&before) {
        assert_eq!(&database_bytes(db), before);
    }
    assert_eq!(
        file_names(temp.path())
            .iter()
            .filter(|name| name.starts_with("merged"))
            .count(),
        3
    );
}

#[test]
fn test_cli_merge_replaces_an_existing_database_only_with_overwrite() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let five = copy_fixture(temp.path(), "five");
    let target = temp.path().join("target");
    let args = [five.as_os_str(), "-o".as_ref(), target.as_os_str()];

    // Any of the database's files makes it exist.
    for ext in ["si4", "sn4", "sg4"] {
        let file = target.with_extension(ext);
        std::fs::write(&file, "keep").expect("Failed to write file");
        let (status, stderr) = merge(&args);
        assert_eq!(status, Some(1), "{ext}: {stderr}");
        assert!(
            stderr.contains("exists. Use --overwrite to replace."),
            "{stderr}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");
        std::fs::remove_file(&file).unwrap();
    }

    let (status, stderr) = merge(&args);
    assert_eq!(status, Some(0), "{stderr}");
    let before = database_bytes(&target);
    let (status, stderr) = merge(&args);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(database_bytes(&target), before);

    // SCID's tree cache of the old database is removed.
    let stc = target.with_extension("stc");
    std::fs::write(&stc, "stale").expect("Failed to write tree cache");
    let one = get_workspace_root().join("tests/data/one");
    let (status, stderr) = merge(&[
        one.as_os_str(),
        "-o".as_ref(),
        target.as_os_str(),
        "--overwrite".as_ref(),
        "--quiet".as_ref(),
    ]);
    assert_eq!((status, stderr.as_str()), (Some(0), ""));
    assert!(!stc.exists());
    assert_eq!(export_both_ways(&target), export_both_ways(&one));
    assert_eq!(
        file_names(temp.path()),
        [
            "five.sg4",
            "five.si4",
            "five.sn4",
            "target.sg4",
            "target.si4",
            "target.sn4"
        ]
    );
}

/// Imports the five games of `tests/data/five.pgn` into a new database at
/// `db`.
fn import_five(db: &Path) {
    let output = cli()
        .args(["import", "tests/data/five.pgn", "-o"])
        .arg(db)
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success(), "{output:?}");
}

/// Replaces the database at `db` with the one game of `tests/data/one`, by
/// running `command`, `import` or `merge`, with `--overwrite`.
fn overwrite(command: &str, db: &Path) {
    let source = if command == "import" {
        "tests/data/one.pgn"
    } else {
        "tests/data/one"
    };
    let output = cli()
        .args([command, source, "-o"])
        .arg(db)
        .arg("--overwrite")
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success(), "{command}: {output:?}");
    assert_eq!(count(db), "1 games\n", "{command}");
}

fn count(db: &Path) -> String {
    let output = cli()
        .arg(db)
        .arg("--count")
        .output()
        .expect("Failed to run CLI");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("Output should be UTF-8")
}

#[cfg(unix)]
#[test]
fn test_cli_overwrite_keeps_the_files_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let temp = TempDir::new().expect("Failed to create temp dir");
    let modes = [("si4", 0o600), ("sn4", 0o640), ("sg4", 0o604)];
    for command in ["import", "merge"] {
        let db = temp.path().join(command);
        import_five(&db);
        for (ext, mode) in modes {
            let permissions = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(db.with_extension(ext), permissions)
                .expect("Failed to set permissions");
        }

        overwrite(command, &db);
        for (ext, mode) in modes {
            let permissions = std::fs::metadata(db.with_extension(ext))
                .expect("Failed to read permissions")
                .permissions();
            assert_eq!(permissions.mode() & 0o777, mode, "{command} {ext}");
        }
    }
}

#[test]
fn test_cli_overwrite_replaces_read_only_files_with_read_only_ones() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    for command in ["import", "merge"] {
        let dir = temp.path().join(command);
        std::fs::create_dir(&dir).expect("Failed to create directory");
        let db = dir.join("db");
        import_five(&db);
        let _read_only = ReadOnlyFiles::new(&db);

        overwrite(command, &db);
        for ext in ["si4", "sn4", "sg4"] {
            let permissions = std::fs::metadata(db.with_extension(ext))
                .expect("Failed to read permissions")
                .permissions();
            assert!(permissions.readonly(), "{command} {ext}");
        }
        // The old files are removed with the staging directory.
        assert_eq!(
            file_names(&dir),
            ["db.sg4", "db.si4", "db.sn4"],
            "{command}"
        );
    }
}

#[test]
fn test_cli_merge_refuses_a_target_that_is_a_source() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let five = copy_fixture(temp.path(), "five");
    copy_fixture(temp.path(), "one");
    let before = database_bytes(&five);
    let mut targets = vec!["five", "./five", "tmp/../five"];
    #[cfg(unix)]
    {
        for ext in ["si4", "sn4", "sg4"] {
            std::os::unix::fs::symlink(
                five.with_extension(ext),
                temp.path().join("link").with_extension(ext),
            )
            .expect("Failed to make symlink");
        }
        targets.push("link");
    }
    std::fs::create_dir(temp.path().join("tmp")).unwrap();
    let names = file_names(temp.path());

    for target in targets {
        let output = cli()
            .current_dir(temp.path())
            .args(["merge", "one", "five", "-o", target, "--overwrite"])
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{target}: {stderr}");
        assert!(
            stderr.contains(&format!(
                "The output database '{target}' is also a source, 'five'"
            )),
            "{stderr}"
        );
        assert_eq!(database_bytes(&five), before);
        assert_eq!(file_names(temp.path()), names);
    }
}

#[test]
fn test_cli_merge_failures_leave_no_database_behind() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let five = copy_fixture(temp.path(), "five");
    let damaged = copy_fixture(temp.path(), "one");
    let si4 = damaged.with_extension("si4");
    // Give game 1 a round ID that the name file has no name for.
    let mut index = std::fs::read(&si4).expect("Failed to read index");
    index[entry_pos(0) + ENTRY_ROUND_HIGH] &= 0xFC;
    let pos = entry_pos(0) + ENTRY_ROUND_LOW;
    index[pos..pos + 2].copy_from_slice(&999u16.to_be_bytes());
    std::fs::write(&si4, index).expect("Failed to write index");
    let missing = temp.path().join("missing");
    let existing = temp.path().join("existing");
    std::fs::copy(five.with_extension("si4"), existing.with_extension("si4")).unwrap();
    let names = file_names(temp.path());

    for (source, cause) in [
        (&missing, "Failed to open database"),
        (&damaged, "Failed to copy SCID game 1 of"),
    ] {
        for (target, overwrite) in [
            (temp.path().join("new"), None),
            (existing.clone(), Some("--overwrite")),
        ] {
            let mut args = vec![
                five.as_os_str(),
                source.as_os_str(),
                "-o".as_ref(),
                target.as_os_str(),
            ];
            args.extend(overwrite.map(std::ffi::OsStr::new));
            let (status, stderr) = merge(&args);
            assert_eq!(status, Some(1), "{stderr}");
            assert!(stderr.contains(cause), "{stderr}");
            assert_eq!(file_names(temp.path()), names, "{stderr}");
        }
    }
    let (_, stderr) = merge(&[
        damaged.as_os_str(),
        "-o".as_ref(),
        temp.path().join("new").as_os_str(),
    ]);
    assert!(stderr.contains("No round name has ID 999"), "{stderr}");
    assert_eq!(
        std::fs::read(existing.with_extension("si4")).unwrap(),
        std::fs::read(five.with_extension("si4")).unwrap()
    );
}

#[test]
fn test_cli_overwrite_refuses_to_replace_a_directory() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let target = temp.path().join("target");
    for (ext, command) in [
        ("si4", "merge"),
        ("sg4", "import"),
        ("stc", "merge"),
        ("stc", "import"),
    ] {
        let dir = target.with_extension(ext);
        std::fs::create_dir(&dir).expect("Failed to create directory");
        std::fs::write(dir.join("keep.txt"), "keep").expect("Failed to write file");

        let mut cmd = cli();
        match command {
            "merge" => cmd.args(["merge", "tests/data/one"]),
            _ => cmd.args(["import", "tests/data/one.pgn"]),
        };
        let output = cmd
            .args(["--overwrite", "-o"])
            .arg(&target)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{ext} {command}: {stderr}");
        assert!(stderr.contains("is a directory"), "{stderr}");
        assert_eq!(
            std::fs::read_to_string(dir.join("keep.txt")).unwrap(),
            "keep",
            "{ext} {command}"
        );
        assert_eq!(file_names(temp.path()), [format!("target.{ext}")]);
        std::fs::remove_dir_all(&dir).expect("Failed to remove directory");
    }
}

#[test]
fn test_cli_merge_gives_the_output_a_default_header() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let source = copy_fixture(temp.path(), "one");
    let si4 = source.with_extension("si4");
    let mut index = std::fs::read(&si4).unwrap();
    index[HEADER_BASE_TYPE..HEADER_BASE_TYPE + 4].copy_from_slice(&7u32.to_be_bytes());
    index[HEADER_AUTO_LOAD..HEADER_AUTO_LOAD + 3].copy_from_slice(&[0, 0, 1]);
    let description = b"source description";
    index[HEADER_DESCRIPTION..HEADER_DESCRIPTION + description.len()].copy_from_slice(description);
    index[HEADER_CUSTOM_FLAGS] = b'X';
    std::fs::write(&si4, index).unwrap();
    let target = temp.path().join("target");
    let (status, stderr) = merge(&[source.as_os_str(), "-o".as_ref(), target.as_os_str()]);
    assert_eq!(status, Some(0), "{stderr}");

    // The header from the base type on matches a new database's, apart
    // from the game count.
    let empty = temp.path().join("empty");
    scidtopgn::Database::create(&empty)
        .unwrap()
        .close()
        .unwrap();
    let header = |db: &Path| {
        let mut bytes = std::fs::read(db.with_extension("si4")).unwrap();
        bytes.truncate(INDEX_HEADER_SIZE);
        bytes.drain(HEADER_BASE_TYPE + 4..HEADER_AUTO_LOAD);
        bytes
    };
    assert_eq!(header(&target), header(&empty));
}

#[test]
fn test_cli_merge_copies_from_empty_sources() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let empty = temp.path().join("empty");
    scidtopgn::Database::create(&empty)
        .unwrap()
        .close()
        .unwrap();
    let target = temp.path().join("target");
    let (status, stderr) = merge(&[empty.as_os_str(), "-o".as_ref(), target.as_os_str()]);
    assert_eq!(status, Some(0), "{stderr}");
    let db = scidtopgn::Database::open_read_only(&target).unwrap();
    assert_eq!(db.num_games(), 0);
    for kind in [
        scidtopgn::NameType::Player,
        scidtopgn::NameType::Event,
        scidtopgn::NameType::Site,
        scidtopgn::NameType::Round,
    ] {
        assert_eq!(db.name_count(kind), 0);
    }
    drop(db);
    let one = get_workspace_root().join("tests/data/one");
    let (status, stderr) = merge(&[
        empty.as_os_str(),
        one.as_os_str(),
        empty.as_os_str(),
        "-o".as_ref(),
        target.as_os_str(),
        "--overwrite".as_ref(),
    ]);
    assert_eq!(status, Some(0), "{stderr}");
    assert_eq!(export_both_ways(&target), export_both_ways(&one));
}

#[test]
fn test_cli_merge_keeps_the_tree_cache_if_the_output_cant_be_replaced() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let target = copy_fixture(temp.path(), "five");
    let cache = target.with_extension("stc");
    std::fs::write(&cache, b"original cache").unwrap();
    // A directory at the index makes replacing the output fail, after every
    // game is copied.
    let blocked = target.with_extension("si4");
    std::fs::remove_file(&blocked).unwrap();
    std::fs::create_dir(&blocked).unwrap();
    std::fs::write(blocked.join("keep.txt"), b"keep").unwrap();
    let before: Vec<_> = ["sg4", "sn4", "stc"]
        .map(|ext| std::fs::read(target.with_extension(ext)).unwrap())
        .into();
    let names = file_names(temp.path());
    let (status, stderr) = merge(&[
        "tests/data/one".as_ref(),
        "-o".as_ref(),
        target.as_os_str(),
        "--overwrite".as_ref(),
    ]);
    assert_eq!(status, Some(1), "{stderr}");
    for (ext, bytes) in ["sg4", "sn4", "stc"].iter().zip(before) {
        assert_eq!(std::fs::read(target.with_extension(ext)).unwrap(), bytes);
    }
    assert_eq!(std::fs::read(blocked.join("keep.txt")).unwrap(), b"keep");
    assert_eq!(file_names(temp.path()), names);
}

#[test]
fn test_cli_merge_keeps_every_file_of_the_output_after_an_error() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let target = copy_fixture(temp.path(), "five");
    let before = database_bytes(&target);
    let missing = temp.path().join("missing");
    let names = file_names(temp.path());
    let (status, stderr) = merge(&[
        "tests/data/one".as_ref(),
        missing.as_os_str(),
        "-o".as_ref(),
        target.as_os_str(),
        "--overwrite".as_ref(),
    ]);
    assert_eq!(status, Some(1), "{stderr}");
    assert!(stderr.contains("Failed to open database"), "{stderr}");
    assert_eq!(database_bytes(&target), before);
    assert_eq!(file_names(temp.path()), names);
}

#[test]
fn test_cli_merge_refuses_a_target_hard_linked_to_a_source() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let source = copy_fixture(temp.path(), "one");
    let target = temp.path().join("target");
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::hard_link(source.with_extension(ext), target.with_extension(ext)).unwrap();
    }
    let before = database_bytes(&source);
    let names = file_names(temp.path());
    let (status, stderr) = merge(&[
        source.as_os_str(),
        "-o".as_ref(),
        target.as_os_str(),
        "--overwrite".as_ref(),
    ]);
    assert_eq!(status, Some(1), "{stderr}");
    assert!(stderr.contains("is also a source"), "{stderr}");
    assert_eq!(database_bytes(&source), before);
    assert_eq!(database_bytes(&target), before);
    assert_eq!(file_names(temp.path()), names);
}

/// Runs the default invocation and `export` on `db` with `args`, asserting
/// both succeed with identical stdout, and returns that output.
fn export_both_ways_with(db: &str, args: &[&str]) -> String {
    let default = cli()
        .arg(db)
        .args(args)
        .output()
        .expect("Failed to run CLI");
    let explicit = cli()
        .args(["export", db])
        .args(args)
        .output()
        .expect("Failed to run CLI");
    for output in [&default, &explicit] {
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert_eq!(default.stdout, explicit.stdout, "{args:?}");
    String::from_utf8(default.stdout).expect("Output should be UTF-8")
}

/// The PGN of games `games` of `tests/data/search`, counting from 1, that
/// aren't logically deleted: 6 and 12 are.
fn search_games_pgn(games: &[u32]) -> String {
    let mut db =
        scidtopgn::Database::open_read_only(get_workspace_root().join("tests/data/search"))
            .expect("Failed to open database");
    games
        .iter()
        .filter(|&&game| game != 6 && game != 12)
        .map(|&game| format!("{}\n", db.get_game(game - 1).unwrap().to_pgn()))
        .collect()
}

#[test]
fn test_cli_exports_the_games_a_search_matches() {
    // The games are those SCID selects in `tests/data/search.tcl`.
    for (args, games) in [
        (&["--white", "carlsen"][..], &[1, 3, 19][..]),
        (&["--black", "\"M?ller, Hans\""], &[9]),
        (&["--event", "championship"], &[4, 11, 12, 21]),
        (&["--site", "wijk aan zee"], &[5, 6, 19]),
        (&["--round", "\"1\""], &[1, 11]),
        (&["--date", "2023.01.01..2023.12.31"], &[1, 2, 21]),
        (&["--date", "2023"], &[1, 2, 3, 21]),
        (
            &["--result", "1/2-1/2,*"],
            &[3, 6, 9, 12, 13, 14, 18, 19, 24],
        ),
        (&["--white-elo", "2840.."], &[1, 3]),
        (&["--black-elo", "2800..2900"], &[1, 2, 4, 18, 20]),
        (
            &["--elo-diff", "-20..20"],
            &[11, 12, 13, 14, 15, 16, 20, 21, 22, 23, 24],
        ),
        (&["--eco", "B20..B99"], &[1, 2, 3, 13, 14, 15, 16, 19]),
        (&["--eco", "B07", "--eco-missing", "exclude"], &[5, 6]),
        (&["--length", "1000..1023"], &[17]),
        (&["--to-move", "black"], &[2, 4, 12, 15, 16, 21, 22, 23, 24]),
        (
            &["--white", "carlsen", "--result", "1-0", "--ignore-colors"],
            &[1, 2, 4],
        ),
        (&["--flag", "custom6=yes"], &[20]),
        (&["--flag", "comments=yes", "--flag", "promotions=no"], &[9]),
        (&["--games", "2-19", "--white", "carlsen"], &[3, 19]),
        (&["--white", "carlsen", "--games", "4-18"], &[]),
    ] {
        assert_eq!(
            export_both_ways_with("tests/data/search", args),
            search_games_pgn(games),
            "{args:?}"
        );
    }
}

#[test]
fn test_cli_counts_the_games_a_search_matches() {
    for (args, count) in [
        (&["--white", "carlsen"][..], 3),
        // Deleted games are counted, as SCID counts them.
        (&["--white", "doe"], 1),
        (&["--flag", "deleted=yes"], 2),
        (&["--white", "doe", "--flag", "deleted=no"], 0),
        // Without a search, every stored game, even one too long to match.
        (&[], 24),
    ] {
        let stdout = export_both_ways_with("tests/data/search", &[args, &["--count"]].concat());
        assert_eq!(stdout, format!("{count} games\n"), "{args:?}");
    }
    // The deleted game isn't exported.
    assert_eq!(
        export_both_ways_with("tests/data/search", &["--white", "doe"]),
        ""
    );
}

#[test]
fn test_cli_rejects_bad_search_options() {
    for (args, message) in [
        (&["--white-elo", "high"][..], "\"high\" isn't a number"),
        (&["--eco", "B2..B99"], "isn't an ECO code"),
        (&["--date", "2023.13"], "isn't a date"),
        (
            &["--result", "1-0,draw"],
            "\"draw\" isn't 1-0, 1/2-1/2, 0-1, or *",
        ),
        (&["--flag", "comment=yes"], "\"comment\" isn't a flag"),
        (
            &["--flag", "comments=yes", "--flag", "comments=no"],
            "--flag comments is given more than once",
        ),
        (
            &["--count", "--games", "1", "--white", "x"],
            "cannot be used with",
        ),
    ] {
        let output = cli()
            .arg("tests/data/search")
            .args(args)
            .output()
            .expect("Failed to run CLI");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

#[test]
fn test_cli_append_recounts_a_stale_frequency_at_the_limit() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("db");
    let clean = temp.path().join("clean");
    let pgn = temp.path().join("one.pgn");
    let game =
        "[Event \"E\"]\n[Site \"S\"]\n[White \"A\"]\n[Black \"B\"]\n[Round \"1\"]\n\n1. e4 *\n";
    std::fs::write(&pgn, game).unwrap();
    let import = |input: &Path, output: &Path| {
        let result = cli()
            .arg("import")
            .arg(input)
            .arg("-o")
            .arg(output)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    import(&pgn, &path);
    // #156's one-game reproduction: every field fits individually, but
    // adding one to the event's stored count used to corrupt the file.
    let mut names = b"Scid.sn\0".to_vec();
    names.extend([0; 4]);
    for n in [2u32, 1, 1, 1, 1, 0xFF_FFFF, 1, 1] {
        names.extend_from_slice(&n.to_be_bytes()[1..]);
    }
    names.extend_from_slice(b"\0\0\x01\x01A\0\x01\x01\x01\0B");
    names.extend_from_slice(b"\0\0\xff\xff\xff\x01E");
    names.extend_from_slice(b"\0\0\x01\x01S\0\0\x01\x011");
    std::fs::write(path.with_extension("sn4"), &names).unwrap();
    let before = database_bytes(&path);
    assert!(cli().arg("info").arg(&path).status().unwrap().success());
    assert_eq!(
        database_bytes(&path),
        before,
        "reading must not repair counts"
    );
    import(&pgn, &path);
    std::fs::write(&pgn, game.repeat(2)).unwrap();
    import(&pgn, &clean);
    assert_eq!(database_bytes(&path), database_bytes(&clean));
    let mut db = scidtopgn::Database::open(&path).unwrap();
    assert_eq!(db.num_games(), 2);
    assert_eq!(
        db.get_game(0).unwrap().to_pgn(),
        db.get_game(1).unwrap().to_pgn()
    );
}

#[test]
fn test_cli_frequency_overflow_discards_the_batch_after_records_reach_disk() {
    use std::hash::{DefaultHasher, Hasher};
    use std::io::{Read, Write};

    let temp = TempDir::new().unwrap();
    let path = temp.path().join("db");
    let input = temp.path().join("input.pgn");
    let game = "[White \"A\"]\n[Black \"A\"]\n\n1. e4 *\n\n";
    let mut db = scidtopgn::Database::create(&path).unwrap();
    db.add_game(&scidtopgn::parse_single_game(game).unwrap())
        .unwrap();
    db.close().unwrap();

    // Repeat one valid index entry, sharing its game record. The real recount
    // sees 16,777,214 uses of A without a huge PGN or game file.
    let count = 8_388_607u32;
    let mut index = std::fs::read(path.with_extension("si4")).unwrap();
    index[14..17].copy_from_slice(&count.to_be_bytes()[1..]);
    let entry = &index[INDEX_HEADER_SIZE..];
    let chunk = entry.repeat(4096);
    let mut file = std::fs::File::create(path.with_extension("si4")).unwrap();
    file.write_all(&index[..INDEX_HEADER_SIZE]).unwrap();
    for _ in 0..count / 4096 {
        file.write_all(&chunk).unwrap();
    }
    file.write_all(&chunk[..count as usize % 4096 * INDEX_ENTRY_SIZE])
        .unwrap();
    drop(file);
    std::fs::write(path.with_extension("stc"), "cache").unwrap();

    // Stream checksums so the test doesn't also hold the large index in memory.
    let fingerprints = || {
        ["si4", "sn4", "sg4", "stc"].map(|ext| {
            let mut file = std::fs::File::open(path.with_extension(ext)).unwrap();
            let size = file.metadata().unwrap().len();
            let mut hash = DefaultHasher::new();
            let mut buffer = [0; 65536];
            loop {
                let read = file.read(&mut buffer).unwrap();
                if read == 0 {
                    break;
                }
                hash.write(&buffer[..read]);
            }
            (size, hash.finish())
        })
    };
    let before = fingerprints();
    let accepted = format!(
        "[White \"B\"]\n[Black \"C\"]\n\n1. d4 {{{}}} *\n\n",
        "x".repeat(10_000)
    )
    .repeat(20);
    std::fs::write(&input, format!("{accepted}{game}")).unwrap();
    for policy in ["skip", "abort"] {
        let result = cli()
            .arg("import")
            .arg(&input)
            .arg("-o")
            .arg(&path)
            .args(["--on-error", policy])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success(), "{policy}: {stderr}");
        assert!(stderr.contains("PGN game 21"), "{policy}: {stderr}");
        assert!(
            stderr.contains("frequency exceeds 16,777,215"),
            "{policy}: {stderr}"
        );
        assert_eq!(
            fingerprints(),
            before,
            "{policy}: the whole batch is discarded"
        );
    }
    // The accepted prefix really produces more than one 128 KiB game-file
    // block, so the failing imports must roll back records already on disk.
    let control = temp.path().join("control");
    std::fs::write(&input, accepted).unwrap();
    let result = cli()
        .arg("import")
        .arg(&input)
        .arg("-o")
        .arg(&control)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        std::fs::metadata(control.with_extension("sg4"))
            .unwrap()
            .len()
            > 131_072
    );
}

/// Copies `one` into `dir` as `name`, with the players `players`, given IDs
/// in that order, as `scid-cpp/tools/format_probe_damage.py` writes its
/// name cases. `one`'s game has players 0 and 1.
fn one_with_players(dir: &Path, name: &str, players: &[&[u8]]) -> PathBuf {
    let db = copy_with_deleted(dir, "one", &[]);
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
    std::fs::write(db.with_extension("sn4"), sn4).expect("Failed to write .sn4");
    let named = dir.join(name);
    for ext in ["si4", "sn4", "sg4"] {
        std::fs::rename(db.with_extension(ext), named.with_extension(ext))
            .expect("Failed to rename database");
    }
    named
}

#[test]
fn test_cli_validate_reports_names_scid_refuses() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let refuses = "so SCID can't open the database";
    // Checks that `validate` gives `warning`, if any, for `one` with
    // `players`, and exits with 1 if SCID refuses them.
    let check = |name: &str, players: &[&[u8]], warning: Option<String>, refused: bool| {
        let db = one_with_players(temp.path(), name, players);
        let (status, problems) = if refused {
            (1, "1 name problem")
        } else {
            (0, "0 name problems")
        };
        let warning = warning.map_or(String::new(), |w| format!("Warning: {w}\n"));
        assert_eq!(
            validate(&db, &[]),
            (
                Some(status),
                format!("{warning}1 games checked, 0 damaged, {problems}\n")
            ),
            "{name}"
        );
    };
    check(
        "order",
        &[b"Ab", b"Aa"],
        Some(format!(
            r#"player names "Ab" and "Aa" are out of order, {refuses}"#
        )),
        true,
    );
    check(
        "duplicate",
        &[b"Aa", b"Aa"],
        Some(format!(r#"player name "Aa" is stored twice, {refuses}"#)),
        true,
    );
    // Bytes are compared as signed, so é comes before b after the first
    // byte.
    check("signed", &[b"A\xc3\xa9", b"Ab"], None, false);
    check(
        "unsigned",
        &[b"Ab", b"A\xc3\xa9"],
        Some(format!(
            r#"player names "Ab" and "Aé" are out of order, {refuses}"#
        )),
        true,
    );
    // SCID reads a name up to its first NUL byte, and an empty name's
    // first byte is 0.
    check(
        "nul",
        &[b"A\0a", b"A\0b"],
        Some(format!(
            "player names \"A\0a\" and \"A\0b\" are the same before a NUL byte, {refuses}"
        )),
        true,
    );
    check(
        "empty",
        &[b"", b"\0"],
        Some(format!(
            "player names \"\" and \"\0\" are the same before a NUL byte, {refuses}"
        )),
        true,
    );
    // SCID opens it, so this is a warning only.
    check(
        "firstbyte",
        &[b"B", b"A"],
        Some(
            r#"player name "A" comes after "B", which starts with a higher byte, so SCID can fail to find names in the database"#
                .to_owned(),
        ),
        false,
    );

    // Names stored the same, but not as UTF-8, are the same name. The same
    // name stored once as UTF-8 and once as Latin-1 isn't, as in `mixed`.
    let db = one_with_players(temp.path(), "latin1", &[b"M\xfcller", b"M\xfcller"]);
    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert!(
        stderr.contains(&format!(
            "Warning: player name \"Müller\" is stored twice, {refuses}\n"
        )),
        "{stderr}"
    );
    let db = one_with_players(temp.path(), "mixed", &["Müller".as_bytes(), b"M\xfcller"]);
    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(0), "{stderr}");
    assert!(
        stderr.ends_with("1 games checked, 0 damaged, 0 name problems\n"),
        "{stderr}"
    );
}

#[test]
fn test_cli_validate_reports_name_ids_without_names() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "five", &[3]);
    // Game 2's White and game 4's round have IDs no name has.
    let si4 = db.with_extension("si4");
    let mut index = std::fs::read(&si4).expect("Failed to read index");
    let white = entry_pos(1) + ENTRY_WHITE_LOW;
    index[white..white + 2].copy_from_slice(&900u16.to_be_bytes());
    let round = entry_pos(3) + ENTRY_ROUND_LOW;
    index[round..round + 2].copy_from_slice(&700u16.to_be_bytes());
    std::fs::write(&si4, index).expect("Failed to write index");

    let (status, stderr) = validate(&db, &[]);
    assert_eq!(status, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        "Warning: SCID game 2: White player ID 900 has no name, \
         so SCID can't open the database\n\
         Warning: SCID game 4 (deleted): round ID 700 has no name, \
         so SCID can't open the database\n\
         5 games checked, 2 damaged, 0 name problems\n"
    );

    // Export still reads the games, with the names as `?`.
    let output = cli().arg(&db).output().expect("Failed to run CLI");
    assert!(output.status.success(), "{output:?}");
    let pgn = String::from_utf8(output.stdout).expect("PGN should be UTF-8");
    assert!(pgn.contains("[White \"?\"]"), "{pgn}");
}

/// Moves game 0's record of `db`, which has one game, so that it starts 10
/// bytes before the end of the first block, and returns its offset and
/// length.
fn cross_block(db: &Path) -> (u32, u32) {
    let sg4 = db.with_extension("sg4");
    let record = std::fs::read(&sg4).expect("Failed to read .sg4");
    let offset = 131_072 - 10;
    let mut moved = vec![0; offset];
    moved.extend(&record);
    std::fs::write(&sg4, moved).expect("Failed to write .sg4");
    let si4 = db.with_extension("si4");
    let mut index = std::fs::read(&si4).expect("Failed to read index");
    let pos = entry_pos(0) + ENTRY_OFFSET;
    index[pos..pos + 4].copy_from_slice(&(offset as u32).to_be_bytes());
    std::fs::write(&si4, index).expect("Failed to write index");
    record_location(db, 0)
}

#[test]
fn test_cli_validate_reports_records_that_cross_a_block() {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let db = copy_with_deleted(temp.path(), "one", &[]);
    let (offset, length) = cross_block(&db);
    let crosses = format!(
        "Game data at byte {offset}, {length} bytes long, crosses a block of 131072 bytes, \
         so SCID can't read the game"
    );
    assert_eq!(
        validate(&db, &[]),
        (
            Some(1),
            format!(
                "Warning: SCID game 1: {crosses}\n1 games checked, 1 damaged, 0 name problems\n"
            )
        )
    );
    // Export still reads it.
    let output = cli().arg(&db).output().expect("Failed to run CLI");
    assert!(output.status.success(), "{output:?}");

    // A game that also can't be read gets both reports, and is counted
    // once.
    let byte = corrupt_first_move(&db, 0);
    assert_eq!(
        validate(&db, &[]),
        (
            Some(1),
            format!(
                "Warning: SCID game 1: {}\nWarning: SCID game 1: {crosses}\n\
                 1 games checked, 1 damaged, 0 name problems\n",
                illegal_first_move(byte)
            )
        )
    );
}

#[test]
fn test_cli_validate_finds_nothing_scid_refuses_in_the_fixtures() {
    let data = get_workspace_root().join("tests/data");
    let mut checked = 0;
    for entry in std::fs::read_dir(&data).expect("Failed to read tests/data") {
        let path = entry.expect("Failed to read tests/data").path();
        if path.extension().is_none_or(|ext| ext != "si4") {
            continue;
        }
        let db = path.with_extension("");
        let (status, stderr) = validate(&db, &[]);
        assert_eq!(status, Some(0), "{}: {stderr}", db.display());
        // The only warnings are of names that aren't UTF-8.
        let mut lines: Vec<_> = stderr.lines().collect();
        let summary = lines.pop().unwrap_or_default();
        assert!(
            lines
                .iter()
                .all(|line| line.ends_with("that isn't UTF-8 as Windows-1252")),
            "{}: {stderr}",
            db.display()
        );
        assert!(
            summary.ends_with(" 0 damaged, 0 name problems"),
            "{}: {stderr}",
            db.display()
        );
        checked += 1;
    }
    assert_eq!(checked, 13);
}
