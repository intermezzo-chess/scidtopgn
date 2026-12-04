//! Runs the command-line examples of the documentation site.
//!
//! Each `console` code block in a page under `site/` is a session: lines
//! starting with `$ ` are commands, and the lines after each command, up to
//! the next one, are what it writes to stdout and stderr together. The
//! commands of a page's blocks run in order, with `sh`, in a temporary
//! directory of the page's own that holds copies of the fixtures in
//! `tests/data`, so a block can use the files an earlier block made. This
//! build's `scidtopgn` is first on the `PATH`. Each must exit with status 0 and write
//! exactly the lines shown; an example of a failure shows its status with
//! `echo`. The examples use Unix tools, so this runs only on Unix.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crate should be two levels below the workspace root")
        .to_path_buf()
}

/// The Markdown pages under `dir`, skipping Node's packages and the built
/// site.
fn pages(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("site directory should be readable") {
        let path = entry.expect("site entry should be readable").path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if path.is_dir() {
            if !["node_modules", "_site"].contains(&name) {
                pages(&path, found);
            }
        } else if name.ends_with(".md") {
            found.push(path);
        }
    }
}

/// A command and the output it shows, with the line it starts on.
struct Step {
    line: usize,
    command: String,
    output: String,
}

/// The `console` blocks of `text`, each a list of steps.
fn sessions(text: &str) -> Vec<Vec<Step>> {
    let mut sessions = Vec::new();
    let mut current: Option<Vec<Step>> = None;
    for (i, line) in text.lines().enumerate() {
        match &mut current {
            None if line.trim_end() == "```console" => current = Some(Vec::new()),
            None => {}
            Some(_) if line.trim_end() == "```" => sessions.extend(current.take()),
            Some(steps) => {
                if let Some(command) = line.strip_prefix("$ ") {
                    steps.push(Step {
                        line: i + 1,
                        command: command.to_owned(),
                        output: String::new(),
                    });
                } else {
                    let step = steps
                        .last_mut()
                        .unwrap_or_else(|| panic!("line {}: output before a command", i + 1));
                    step.output.push_str(line);
                    step.output.push('\n');
                }
            }
        }
    }
    assert!(current.is_none(), "a console block isn't closed");
    sessions
}

#[test]
fn site_console_examples_run_as_shown() {
    let root = workspace_root();
    let mut files = Vec::new();
    pages(&root.join("site"), &mut files);
    files.sort();

    let binary = Path::new(env!("CARGO_BIN_EXE_scidtopgn"));
    let path = std::env::join_paths(
        std::iter::once(binary.parent().unwrap().to_path_buf()).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )),
    )
    .unwrap();

    let mut failures = Vec::new();
    let mut count = 0;
    for file in &files {
        let name = file.strip_prefix(&root).unwrap().display().to_string();
        let text = fs::read_to_string(file).unwrap();
        let sessions = sessions(&text);
        if sessions.is_empty() {
            continue;
        }
        let dir = tempfile::tempdir().unwrap();
        for fixture in fs::read_dir(root.join("tests/data")).unwrap() {
            let fixture = fixture.unwrap().path();
            if !fixture.is_file() {
                continue;
            }
            fs::copy(&fixture, dir.path().join(fixture.file_name().unwrap())).unwrap();
        }
        for steps in sessions {
            for step in steps {
                count += 1;
                let output = Command::new("sh")
                    .arg("-c")
                    .arg(format!("exec 2>&1\n{}", step.command))
                    .current_dir(dir.path())
                    .env("PATH", &path)
                    .env("LC_ALL", "C")
                    .output()
                    .unwrap();
                let shown = String::from_utf8_lossy(&output.stdout);
                if !output.status.success() || shown != step.output {
                    failures.push(format!(
                        "{name}:{}: $ {}\nexit: {}\nexpected:\n{}got:\n{}",
                        step.line, step.command, output.status, step.output, shown
                    ));
                }
            }
        }
    }
    assert!(count > 0, "no console examples found under site/");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
