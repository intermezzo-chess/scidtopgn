#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::fs::File;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use indicatif::{InMemoryTerm, TermLike};
use rustix::event::{poll, PollFd, PollFlags, Timespec};
use rustix::fs::{fcntl_setfl, open, Mode, OFlags};
use rustix::io::{fcntl_setfd, Errno, FdFlags};
use rustix::pty::{grantpt, openpt, ptsname, unlockpt, OpenptFlags};
use rustix::termios::{tcsetwinsize, Winsize};

const ROWS: u16 = 200;
const COLS: u16 = 160;

fn cli() -> Command {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crate should be two levels below the workspace root");
    let mut command = Command::new(env!("CARGO_BIN_EXE_scidtopgn"));
    command.current_dir(root);
    command
}

fn terminal_output(mut command: Command) -> String {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    fcntl_setfd(&master, FdFlags::CLOEXEC).unwrap();
    fcntl_setfl(&master, OFlags::NONBLOCK).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap();
    let slave = File::from(
        open(
            name.as_c_str(),
            OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .unwrap(),
    );
    tcsetwinsize(
        &slave,
        Winsize {
            ws_row: ROWS,
            ws_col: COLS,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .unwrap();
    let mut child = command
        .env("TERM", "xterm-256color")
        .stdin(Stdio::null())
        .stdout(slave.try_clone().unwrap())
        .stderr(slave)
        .spawn()
        .unwrap();
    drop(command);

    let deadline = Instant::now() + Duration::from_secs(10);
    let captured = (|| -> io::Result<Vec<u8>> {
        let mut output = Vec::new();
        let mut buffer = [0; 8192];
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or(io::ErrorKind::TimedOut)?;
            let timeout = Timespec::try_from(remaining).unwrap();
            let mut fds = [PollFd::new(&master, PollFlags::IN)];
            match poll(&mut fds, Some(&timeout)) {
                Err(Errno::INTR) => continue,
                result => {
                    result?;
                }
            }
            match rustix::io::read(&master, &mut buffer) {
                // Linux reports EIO when the last slave handle closes.
                Ok(0) | Err(Errno::IO) => break,
                Ok(len) => output.extend_from_slice(&buffer[..len]),
                Err(Errno::AGAIN | Errno::INTR) => continue,
                Err(err) => return Err(err.into()),
            }
        }
        Ok(output)
    })();
    if captured.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().unwrap();
    let output =
        String::from_utf8(captured.expect("terminal output should finish within 10s")).unwrap();
    assert!(status.success(), "{status}: {output}");
    output
}

#[test]
fn export_progress_keeps_terminal_pgn_intact() {
    let plain = cli().arg("tests/data/five").output().unwrap();
    assert!(plain.status.success());
    // Keep the PGN below BufWriter's capacity to expose a delayed terminal flush.
    assert!(plain.stdout.len() < 8192);
    let expected = format!(
        "{}\n\nDone. 5 games exported.",
        String::from_utf8(plain.stdout).unwrap().trim_end()
    );
    for output_args in [&[][..], &["-o", "/dev/stdout", "--overwrite"][..]] {
        let mut command = cli();
        command
            .args(["export", "tests/data/five", "--verbose"])
            .args(output_args);
        let output = terminal_output(command);
        assert!(output.contains("Processed"), "{output_args:?}: {output}");
        assert!(output.contains("\x1b["), "{output_args:?}: {output}");
        let screen = InMemoryTerm::new(ROWS, COLS);
        screen.write_str(&output).unwrap();
        assert_eq!(screen.contents(), expected, "{output_args:?}");
    }
}
