mod args;
mod report;
mod search;
mod selection;

use std::fs::File;
use std::io::{BufWriter, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use anyhow::{Context, Result};

use args::{Cli, Command, ExportArgs, ImportArgs, InfoArgs, MergeArgs, ValidateArgs};
use report::{CountingReader, Log, Progress, ReadProgress, Reporter};
use scidtopgn::{Database, Error, GameProblem, NameType, PgnParser};

fn main() -> ExitCode {
    let cli = Cli::parse_args();
    let quiet = cli.quiet;
    let Some(command) = cli.into_command() else {
        if !quiet {
            eprintln!(
                "Error: Specify a database or use a subcommand (export/import/info/validate/merge)"
            );
        }
        return ExitCode::FAILURE;
    };

    // Open the log before any other file, so that a log that can't be
    // opened leaves them untouched.
    let log = match command.log() {
        Some(path) => match Log::open(path, &command_files(&command)) {
            Ok(log) => Some(log),
            Err(err) => {
                if !command.quiet() {
                    eprintln!("Error: {err:?}");
                }
                return command.failure();
            }
        },
        None => None,
    };
    let reporter = Reporter::new(command.verbosity(), command.quiet(), log);
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    reporter.start(&args::describe_words(&args));

    let result = match &command {
        Command::Export(args) => export_command(args, &reporter).map(|()| ExitCode::SUCCESS),
        Command::Import(args) => import_command(args, &reporter).map(|()| ExitCode::SUCCESS),
        Command::Info(args) => info_command(args, &reporter).map(|()| ExitCode::SUCCESS),
        Command::Validate(args) => validate_command(args, &reporter),
        Command::Merge(args) => merge_command(args, &reporter).map(|()| ExitCode::SUCCESS),
    };
    match result {
        // A log missing messages fails the run, so it doesn't pass unnoticed.
        Ok(_) if reporter.log_failed() => command.failure(),
        Ok(status) => status,
        Err(err) => {
            reporter.error(&err);
            command.failure()
        }
    }
}

/// The files `command` reads or writes, which can't also be its log.
fn command_files(command: &Command) -> Vec<PathBuf> {
    let database = |path: &str| DATABASE_EXTENSIONS.map(|ext| Path::new(path).with_extension(ext));
    let mut files = Vec::new();
    match command {
        Command::Export(args) => {
            files.extend(database(&args.database));
            files.extend(args.output.as_ref().map(PathBuf::from));
        }
        Command::Import(args) => {
            if args.pgn_file != "-" {
                files.push(PathBuf::from(&args.pgn_file));
            }
            files.extend(database(&args.output));
            files.push(Path::new(&args.output).with_extension("stc"));
        }
        Command::Info(args) => files.extend(database(&args.database)),
        Command::Validate(args) => files.extend(database(&args.database)),
        Command::Merge(args) => {
            for source in &args.databases {
                files.extend(database(source));
            }
            files.extend(database(&args.output));
            files.push(Path::new(&args.output).with_extension("stc"));
        }
    }
    files
}

fn export_command(args: &ExportArgs, reporter: &Reporter) -> Result<()> {
    if let Some(ref output) = args.output {
        let path = std::path::Path::new(output);
        if path.exists() && !args.overwrite {
            anyhow::bail!(
                "Output file '{}' exists. Use --overwrite to replace.",
                output
            );
        }
    }

    let search = args.search.to_search()?;

    let mut db = Database::open_read_only(&args.database)
        .with_context(|| format!("Failed to open database '{}'", args.database))?;
    warn_converted_names(reporter, db.converted_names());

    let matches = match &search {
        Some(search) => {
            let matches = db
                .search_header(search)
                .with_context(|| format!("Failed to search database '{}'", args.database))?;
            reporter.info(format_args!("{} games match the search.", matches.len()));
            Some(matches)
        }
        None => None,
    };

    if args.count {
        let count = matches.map_or(db.num_games(), |matches| matches.len() as u32);
        writeln!(std::io::stdout(), "{count} games")?;
        return Ok(());
    }

    let total = db.num_games();
    // Check the selection before creating the output file.
    if let Some(games) = &args.games {
        if games.last() > total {
            anyhow::bail!(
                "--games: no game {} in the database, which has {} games",
                games.last(),
                total
            );
        }
    }
    let (selected, indexes): (u32, Box<dyn Iterator<Item = u32>>) = match (matches, &args.games) {
        (Some(matches), games) => {
            let matches: Vec<u32> = matches
                .into_iter()
                .filter(|&i| games.as_ref().is_none_or(|games| games.contains(i)))
                .collect();
            (matches.len() as u32, Box::new(matches.into_iter()))
        }
        (None, Some(games)) => (games.count(), Box::new(games.indexes())),
        (None, None) => (total, Box::new(0..total)),
    };

    let (mut writer, terminal_output): (Box<dyn Write>, bool) = match &args.output {
        Some(path) => {
            let file = File::create(path)?;
            if file.is_terminal() {
                (Box::new(file), true)
            } else {
                (Box::new(BufWriter::new(file)), false)
            }
        }
        None => {
            let stdout = std::io::stdout();
            let terminal = stdout.is_terminal();
            (Box::new(stdout), terminal)
        }
    };

    let mut progress = Progress::new(reporter, selected.into());
    let mut exported = 0u32;
    for i in indexes {
        // Skip logically deleted games, matching the reference converter.
        if db.get_entry(i).is_some_and(|e| !e.get_delete_flag()) {
            let game = db.get_game(i)?;
            let pgn = game.to_pgn();
            if terminal_output {
                reporter.suspend(|| writeln!(writer, "{}", pgn))?;
            } else {
                writeln!(writer, "{}", pgn)?;
            }
            exported += 1;
        }
        progress.advance();
    }
    writer.flush()?;
    drop(progress);

    reporter.info(format_args!("Done. {} games exported.", exported));

    Ok(())
}

fn import_command(args: &ImportArgs, reporter: &Reporter) -> Result<()> {
    // The size of a file gives the progress. Read as bytes: the parser reads
    // text that isn't UTF-8 as Windows-1252.
    let (input, size): (Box<dyn Read + Send>, Option<u64>) = if args.pgn_file == "-" {
        (Box::new(std::io::stdin()), None)
    } else {
        let file = File::open(&args.pgn_file)?;
        let metadata = file.metadata()?;
        (Box::new(file), metadata.is_file().then_some(metadata.len()))
    };
    let read = Arc::new(AtomicU64::new(0));
    let mut parser = PgnParser::from_reader(CountingReader::new(input, Arc::clone(&read)));

    let abort_on_error = args.on_error == "abort";

    let db_path = Path::new(&args.output);
    let si4_exists = db_path.with_extension("si4").exists();

    // A new database is built beside its path and moved into place once
    // every game is added, so a failed import leaves no database, or the
    // one it would have replaced.
    let (mut db, staging) = if si4_exists && !args.overwrite {
        reporter.info(format_args!(
            "Appending to existing database: {}",
            args.output
        ));
        let db = Database::open(&args.output)
            .with_context(|| format!("Failed to open database '{}'", args.output))?;
        warn_converted_names(reporter, db.converted_names());
        (db, None)
    } else {
        if si4_exists {
            reporter.info(format_args!(
                "Overwriting existing database: {}",
                args.output
            ));
        }
        let create = || -> Result<_> {
            let staging = Staging::new(db_path)?;
            let db = Database::create(staging.database())?;
            Ok((db, Some(staging)))
        };
        create().with_context(|| format!("Failed to create database '{}'", args.output))?
    };

    let initial_count = db.num_games();
    let mut added = 0u32;
    let mut skipped = 0u32;

    // Each game is stored as it is read. Aborting discards the games added,
    // which leaves an existing database as it was. A new one is removed with
    // `staging`.
    let mut progress = ReadProgress::new(reporter, size, read);
    while let Some(result) = parser.next() {
        let err = match result {
            Ok(game) => {
                // Warnings don't stop the game from being imported.
                for warning in &game.warnings {
                    reporter.warn(format_args!("{warning}"));
                }
                match db.add_game(&game) {
                    Ok(_) => None,
                    Err(e) => Some(anyhow::Error::new(e).context(format!(
                        "PGN game {}, starting at line {}",
                        parser.game_number(),
                        parser.game_line()
                    ))),
                }
            }
            // The rest of the input can't be read.
            Err(e @ Error::Io(_)) => {
                let err =
                    anyhow::Error::new(e).context(format!("Failed to read '{}'", args.pgn_file));
                return Err(discard(reporter, db, &args.output, err));
            }
            Err(e) => Some(anyhow::Error::new(e)),
        };
        match err {
            None => added += 1,
            Some(err)
                if abort_on_error
                    || matches!(
                        err.downcast_ref::<Error>(),
                        Some(Error::NameFrequencyOverflow { .. })
                    ) =>
            {
                return Err(discard(reporter, db, &args.output, err))
            }
            Some(err) => {
                reporter.warn(format_args!("skipping {err:#}"));
                skipped += 1;
            }
        }
        progress.advance();
    }
    progress.finish();

    let total = db.num_games();
    db.close()
        .with_context(|| format!("Failed to write database '{}'", args.output))?;
    if let Some(staging) = staging {
        // Remove SCID's tree cache, which would be out of date, as `pgnscid`
        // does.
        staging.finish(db_path, &["stc"])?;
    }

    reporter.info(format_args!(
        "Done. {} games imported, {} skipped. Database now has {} games (was {}).",
        added, skipped, total, initial_count
    ));

    Ok(())
}

/// Discards the changes to `db`, the database at `path`, because of `err`,
/// and returns `err`. An error discarding them is reported.
fn discard(reporter: &Reporter, db: Database, path: &str, err: anyhow::Error) -> anyhow::Error {
    if let Err(discard_err) = db.discard() {
        reporter.error(
            &anyhow::Error::new(discard_err)
                .context(format!("Failed to restore database '{path}'")),
        );
    }
    err
}

/// The extensions of a database's index, name, and game files.
const DATABASE_EXTENSIONS: [&str; 3] = ["si4", "sn4", "sg4"];

/// Copies every game of the source databases, in order, to a new database,
/// which replaces the output database only once it is complete.
fn merge_command(args: &MergeArgs, reporter: &Reporter) -> Result<()> {
    let target = Path::new(&args.output);
    let target_files = DATABASE_EXTENSIONS.map(|ext| target.with_extension(ext));
    for source in &args.databases {
        let is_source = DATABASE_EXTENSIONS
            .iter()
            .zip(&target_files)
            .any(|(ext, file)| same_file(file, &Path::new(source).with_extension(ext)));
        if is_source {
            anyhow::bail!(
                "The output database '{}' is also a source, '{}'",
                args.output,
                source
            );
        }
    }
    if target_files
        .iter()
        .any(|file| file.symlink_metadata().is_ok())
    {
        if !args.overwrite {
            anyhow::bail!(
                "Output database '{}' exists. Use --overwrite to replace.",
                args.output
            );
        }
        reporter.info(format_args!(
            "Overwriting existing database: {}",
            args.output
        ));
    }

    // Declared after `staging`, so that the database is closed before its
    // directory is removed.
    let staging = Staging::new(target)?;
    let mut db = Database::create(staging.database())
        .with_context(|| format!("Failed to create database '{}'", args.output))?;
    for source_path in &args.databases {
        let mut source = Database::open_read_only(source_path)
            .with_context(|| format!("Failed to open database '{source_path}'"))?;
        warn_converted_names(reporter, source.converted_names());

        let count = source.num_games();
        reporter.info(format_args!("Copying {count} games from {source_path}"));
        let mut progress = Progress::new(reporter, count.into());
        for i in 0..count {
            db.copy_game(&mut source, i)
                .map_err(|err| match err {
                    // Name the game below, with its database.
                    Error::Game { source, .. } => anyhow::Error::new(*source),
                    other => anyhow::Error::new(other),
                })
                .with_context(|| {
                    format!("Failed to copy SCID game {} of '{source_path}'", i + 1)
                })?;
            progress.advance();
        }
    }

    let total = db.num_games();
    db.close()
        .with_context(|| format!("Failed to write database '{}'", args.output))?;
    // Remove SCID's tree cache, which would be out of date, as `scmerge`
    // does.
    staging.finish(target, &["stc"])?;

    reporter.notice(format_args!(
        "Done. {} games merged from {} databases into {}.",
        total,
        args.databases.len(),
        args.output
    ));
    Ok(())
}

/// Whether `a` and `b` name the same file. A file that can't be read is the
/// same as none.
#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (a.metadata(), b.metadata()) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// Whether `a` and `b` name the same file. A file that can't be read is the
/// same as none.
#[cfg(not(unix))]
fn same_file(a: &Path, b: &Path) -> bool {
    same_file::is_same_file(a, b).unwrap_or(false)
}

/// A directory beside a database being created, which holds its files until
/// [`finish`](Self::finish) moves them into place. Dropping it removes it
/// and anything still in it.
struct Staging {
    dir: tempfile::TempDir,
}

impl Staging {
    /// Creates the directory beside `database`, a path without an extension,
    /// so that its files can be renamed onto that path.
    fn new(database: &Path) -> Result<Self> {
        let parent = match database.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        let dir = tempfile::Builder::new()
            .prefix(".scidtopgn-new-")
            .tempdir_in(parent)
            .with_context(|| {
                format!(
                    "Failed to create a temporary directory in '{}'",
                    parent.display()
                )
            })?;
        Ok(Self { dir })
    }

    /// The path, without an extension, to create the database at.
    fn database(&self) -> PathBuf {
        self.dir.path().join("database")
    }

    /// Moves the database's files onto `database`, replacing any there, and
    /// removes the files at `database` with the extensions in `stale`. The
    /// index goes last, as `Database::flush` writes it last.
    ///
    /// Each new file gets the permissions of the file it replaces, or of the
    /// file that one links to, so a private or read-only database stays so.
    /// A file that replaces none keeps its default permissions.
    ///
    /// The files already at `database` are moved into the directory first,
    /// and removed with it. If a file can't be moved or its permissions set,
    /// the new files placed so far are moved back into the directory and the
    /// old ones put back, so that `database` is as it was. If that fails too, the directory is
    /// kept, so that no file of the old database is lost. A directory at one
    /// of the paths is an error, and nothing is moved, because removing it
    /// would remove what it holds. So is a file whose permissions can't be
    /// read.
    fn finish(self, database: &Path, stale: &[&'static str]) -> Result<()> {
        let replaced: Vec<&str> = ["sg4", "sn4", "si4"].iter().chain(stale).copied().collect();
        for ext in &replaced {
            let path = database.with_extension(ext);
            if path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                anyhow::bail!(
                    "Failed to write database '{}': '{}' is a directory",
                    database.display(),
                    path.display()
                );
            }
        }
        let mut permissions = Vec::new();
        for ext in ["sg4", "sn4", "si4"] {
            let path = database.with_extension(ext);
            // A broken link replaces no file.
            let old_permissions = match path.metadata() {
                Ok(metadata) => Some(metadata.permissions()),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
                Err(err) => {
                    return Err(anyhow::Error::new(err).context(format!(
                        "Failed to write database '{}': can't read the permissions of '{}'",
                        database.display(),
                        path.display()
                    )))
                }
            };
            permissions.push((ext, old_permissions));
        }

        let old = |ext: &str| self.dir.path().join("old").with_extension(ext);
        let mut moved_aside = Vec::new();
        let mut placed = Vec::new();
        let mut result = Ok(());
        for ext in replaced {
            let to = database.with_extension(ext);
            if to.symlink_metadata().is_ok() {
                result = std::fs::rename(&to, old(ext));
                if result.is_err() {
                    break;
                }
                moved_aside.push(ext);
            }
        }
        if result.is_ok() {
            for (ext, old_permissions) in permissions {
                let new = self.database().with_extension(ext);
                if let Some(old_permissions) = old_permissions {
                    result = std::fs::set_permissions(&new, old_permissions);
                    if result.is_err() {
                        break;
                    }
                }
                result = std::fs::rename(new, database.with_extension(ext));
                if result.is_err() {
                    break;
                }
                placed.push(ext);
            }
        }
        let Err(err) = result else {
            return Ok(());
        };

        // The new files go back into the directory, to be removed with it,
        // rather than being renamed over: Windows doesn't rename a file over
        // one that is read-only, as a new file is if it replaced one.
        let mut restored = true;
        for ext in placed {
            restored &= std::fs::rename(
                database.with_extension(ext),
                self.database().with_extension(ext),
            )
            .is_ok();
        }
        for ext in moved_aside {
            restored &= std::fs::rename(old(ext), database.with_extension(ext)).is_ok();
        }
        let mut err = anyhow::Error::new(err)
            .context(format!("Failed to write database '{}'", database.display()));
        if !restored {
            let kept = self.dir.keep();
            err = err.context(format!(
                "The database couldn't be put back; its files are in '{}'",
                kept.display()
            ));
        }
        Err(err)
    }
}

/// Warns about each name that was read from bytes that weren't UTF-8.
fn warn_converted_names(reporter: &Reporter, names: &[(NameType, String)]) {
    for (name_type, name) in names {
        reporter.warn(format_args!(
            "read {name_type} name \"{name}\" that isn't UTF-8 as Windows-1252"
        ));
    }
}

fn info_command(args: &InfoArgs, reporter: &Reporter) -> Result<()> {
    // Read only the index and name files, so the game file can be damaged
    // or read-only.
    let db = Database::open_read_only(&args.database)
        .with_context(|| format!("Failed to open database '{}'", args.database))?;
    warn_converted_names(reporter, db.converted_names());

    let mut deleted = 0u32;
    let mut years: Option<(u16, u16)> = None;
    for entry in (0..db.num_games()).filter_map(|n| db.get_entry(n)) {
        if entry.get_delete_flag() {
            deleted += 1;
            continue;
        }
        // A year of 0 is unknown.
        let year = entry.get_year();
        if year != 0 {
            years = Some(years.map_or((year, year), |(first, last)| {
                (first.min(year), last.max(year))
            }));
        }
    }

    let total = db.num_games();
    let mut out = std::io::stdout().lock();
    writeln!(out, "Total games: {total}")?;
    writeln!(out, "Deleted games: {deleted}")?;
    writeln!(out, "Active games: {}", total - deleted)?;
    writeln!(out, "Player names: {}", db.name_count(NameType::Player))?;
    writeln!(out, "Event names: {}", db.name_count(NameType::Event))?;
    writeln!(out, "Site names: {}", db.name_count(NameType::Site))?;
    writeln!(out, "Round names: {}", db.name_count(NameType::Round))?;
    match years {
        Some((first, last)) => writeln!(out, "Years of active games: {first}-{last}")?,
        None => writeln!(out, "Years of active games: unknown")?,
    }
    out.flush()?;
    Ok(())
}

/// Reads every game, including logically deleted games, and warns about
/// each one that can't be read, and about what makes SCID vs. PC refuse
/// the database or a game. Exits with 1 if any game is damaged, or SCID
/// refuses the names.
fn validate_command(args: &ValidateArgs, reporter: &Reporter) -> Result<ExitCode> {
    let mut db = Database::open_read_only(&args.database)
        .with_context(|| format!("Failed to open database '{}'", args.database))?;
    warn_converted_names(reporter, db.converted_names());

    let mut name_problems = 0u32;
    for problem in db.name_order_problems() {
        let effect = if problem.kind.scid_refuses() {
            name_problems += 1;
            "SCID can't open the database"
        } else {
            "SCID can fail to find names in the database"
        };
        reporter.warn(format_args!("{problem}, so {effect}"));
    }

    let total = db.num_games();
    let mut damaged = 0u32;
    for i in 0..total {
        let read = db.get_game(i).err();
        let problems = db.game_problems(i)?;
        if read.is_none() && problems.is_empty() {
            continue;
        }
        damaged += 1;
        // Name the game here, so the line can say whether it is deleted.
        let deleted = if db.get_entry(i).is_some_and(|e| e.get_delete_flag()) {
            " (deleted)"
        } else {
            ""
        };
        if let Some(err) = read {
            let cause = match err {
                Error::Game { source, .. } => anyhow::Error::new(*source),
                other => anyhow::Error::new(other),
            };
            reporter.warn(format_args!("SCID game {}{deleted}: {cause:#}", i + 1));
        }
        for problem in problems {
            let effect = match problem {
                GameProblem::MissingName { .. } => "SCID can't open the database",
                // A record that crosses a block, and any other problem of
                // the game alone.
                _ => "SCID can't read the game",
            };
            reporter.warn(format_args!(
                "SCID game {}{deleted}: {problem}, so {effect}",
                i + 1
            ));
        }
    }

    let s = if name_problems == 1 { "" } else { "s" };
    reporter.notice(format_args!(
        "{total} games checked, {damaged} damaged, {name_problems} name problem{s}"
    ));
    Ok(if damaged == 0 && name_problems == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes files at `path` that name `contents` and their extension.
    fn write_database(path: &Path, contents: &str) {
        for ext in DATABASE_EXTENSIONS {
            std::fs::write(path.with_extension(ext), format!("{contents} {ext}")).unwrap();
        }
    }

    fn read_database(path: &Path) -> Vec<Option<String>> {
        DATABASE_EXTENSIONS
            .iter()
            .map(|ext| std::fs::read_to_string(path.with_extension(ext)).ok())
            .collect()
    }

    /// A staged database whose index is missing, so that setting its
    /// permissions, if it replaces an index, or else moving it into place
    /// fails after the other files are moved.
    fn incomplete_staging(target: &Path) -> Staging {
        let staging = Staging::new(target).unwrap();
        write_database(&staging.database(), "new");
        std::fs::remove_file(staging.database().with_extension("si4")).unwrap();
        staging
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn staging_leaves_the_target_as_it_was_if_a_file_cant_be_moved() {
        let temp = tempfile::tempdir().unwrap();
        let existing = temp.path().join("db");
        write_database(&existing, "old");
        std::fs::write(existing.with_extension("stc"), "old stc").unwrap();
        let missing = temp.path().join("missing");

        assert!(incomplete_staging(&existing)
            .finish(&existing, &["stc"])
            .is_err());
        assert!(incomplete_staging(&missing)
            .finish(&missing, &["stc"])
            .is_err());

        let old = ["old si4", "old sn4", "old sg4"].map(|s| Some(s.to_owned()));
        assert_eq!(read_database(&existing), old);
        let stc = std::fs::read_to_string(existing.with_extension("stc")).unwrap();
        assert_eq!(stc, "old stc");
        assert_eq!(read_database(&missing), [None, None, None]);
        assert_eq!(
            file_names(temp.path()),
            ["db.sg4", "db.si4", "db.sn4", "db.stc"]
        );

        let staging = Staging::new(&existing).unwrap();
        write_database(&staging.database(), "new");
        staging.finish(&existing, &["stc"]).unwrap();
        let new = ["new si4", "new sn4", "new sg4"].map(|s| Some(s.to_owned()));
        assert_eq!(read_database(&existing), new);
        assert_eq!(file_names(temp.path()), ["db.sg4", "db.si4", "db.sn4"]);
    }

    /// The new files placed before the failure are read-only too, and
    /// Windows doesn't rename a file over a read-only one.
    #[test]
    fn staging_puts_back_a_read_only_database_if_a_file_cant_be_moved() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("db");
        write_database(&target, "old");
        std::fs::write(target.with_extension("stc"), "old stc").unwrap();
        for ext in DATABASE_EXTENSIONS {
            let path = target.with_extension(ext);
            let mut permissions = std::fs::metadata(&path).unwrap().permissions();
            permissions.set_readonly(true);
            std::fs::set_permissions(&path, permissions).unwrap();
        }

        assert!(incomplete_staging(&target)
            .finish(&target, &["stc"])
            .is_err());

        let old = ["old si4", "old sn4", "old sg4"].map(|s| Some(s.to_owned()));
        assert_eq!(read_database(&target), old);
        for ext in DATABASE_EXTENSIONS {
            let permissions = std::fs::metadata(target.with_extension(ext))
                .unwrap()
                .permissions();
            assert!(permissions.readonly(), "{ext}");
        }
        let stc = std::fs::read_to_string(target.with_extension("stc")).unwrap();
        assert_eq!(stc, "old stc");
        assert_eq!(
            file_names(temp.path()),
            ["db.sg4", "db.si4", "db.sn4", "db.stc"]
        );
    }

    #[test]
    fn staging_refuses_to_replace_a_directory() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("db");
        for ext in ["si4", "sg4", "stc"] {
            write_database(&target, "old");
            let dir = target.with_extension(ext);
            std::fs::remove_file(&dir).ok();
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("keep.txt"), "keep").unwrap();

            let staging = Staging::new(&target).unwrap();
            write_database(&staging.database(), "new");
            let err = staging.finish(&target, &["stc"]).unwrap_err();
            assert!(err.to_string().contains("is a directory"), "{ext}: {err}");

            let kept = std::fs::read_to_string(dir.join("keep.txt")).unwrap();
            assert_eq!(kept, "keep", "{ext}");
            // Nothing was moved.
            for other in DATABASE_EXTENSIONS.iter().filter(|&&other| other != ext) {
                let contents = std::fs::read_to_string(target.with_extension(other)).unwrap();
                assert_eq!(contents, format!("old {other}"), "{ext}");
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }
        // No staging directory is left.
        assert_eq!(file_names(temp.path()), ["db.sg4", "db.si4", "db.sn4"]);
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[cfg(unix)]
    #[test]
    fn staging_gives_each_new_file_the_permissions_of_the_one_it_replaces() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("db");
        // A file, a link to a file, and a broken link, which replaces none.
        let si4 = target.with_extension("si4");
        std::fs::write(&si4, "old si4").unwrap();
        std::fs::set_permissions(&si4, std::fs::Permissions::from_mode(0o600)).unwrap();
        let linked = temp.path().join("linked.sn4");
        std::fs::write(&linked, "linked sn4").unwrap();
        std::fs::set_permissions(&linked, std::fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(&linked, target.with_extension("sn4")).unwrap();
        std::os::unix::fs::symlink("missing.sg4", target.with_extension("sg4")).unwrap();

        let staging = Staging::new(&target).unwrap();
        write_database(&staging.database(), "new");
        for ext in DATABASE_EXTENSIONS {
            let permissions = std::fs::Permissions::from_mode(0o666);
            std::fs::set_permissions(staging.database().with_extension(ext), permissions).unwrap();
        }
        staging.finish(&target, &[]).unwrap();

        let new = ["new si4", "new sn4", "new sg4"].map(|s| Some(s.to_owned()));
        assert_eq!(read_database(&target), new);
        assert_eq!(mode(&si4), 0o600);
        assert_eq!(mode(&target.with_extension("sn4")), 0o640);
        assert_eq!(mode(&target.with_extension("sg4")), 0o666);
        // Links are replaced, not followed.
        assert_eq!(std::fs::read_to_string(&linked).unwrap(), "linked sn4");
        assert_eq!(
            file_names(temp.path()),
            ["db.sg4", "db.si4", "db.sn4", "linked.sn4"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn staging_refuses_a_file_whose_permissions_cant_be_read() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("db");
        write_database(&target, "old");
        let si4 = target.with_extension("si4");
        std::fs::remove_file(&si4).unwrap();
        // A link to itself can't be followed.
        std::os::unix::fs::symlink("db.si4", &si4).unwrap();

        let staging = Staging::new(&target).unwrap();
        write_database(&staging.database(), "new");
        let err = staging.finish(&target, &[]).unwrap_err();
        assert!(
            err.to_string().contains("can't read the permissions"),
            "{err}"
        );

        assert!(si4.symlink_metadata().unwrap().is_symlink());
        let old = [None, Some("old sn4"), Some("old sg4")].map(|s| s.map(str::to_owned));
        assert_eq!(read_database(&target), old);
        assert_eq!(file_names(temp.path()), ["db.sg4", "db.si4", "db.sn4"]);
    }
}
