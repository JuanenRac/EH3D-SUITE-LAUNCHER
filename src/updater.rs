// =============================================================================
// EH3D-SUITE-LAUNCHER - src/updater.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The call to EH3D-UPDATER: `<program> --cli update <repository>`, and what it told. The program is the one of the line `updater = FULL_PATH` of `launcher.cfg` and nothing
//! else; without that line nothing is offered. The updater keeps its own settings (where updates come from, the signatures it asks for): the launcher passes it only the name
//! of the project. The caller asks the person first.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::registry::KNOWN_PROGRAMS;
use crate::releases::find_app;

/// The most lines of the answer that are kept: the last ones say how it ended.
pub const MAX_LINES: usize = 20;
const MAX_LINE_CHARS: usize = 300;
/// How long the updater is waited for unless `updater_timeout_s` says otherwise: it may download and build.
pub const DEFAULT_TIMEOUT_S: u64 = 3600;
/// The most bytes of the end of each output that are kept.
const KEPT_BYTES: usize = 64 * 1024;

/// What the updater told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Whether it ended with 0.
    pub ok: bool,
    pub lines: Vec<String>,
}

/// The repository that `name` (a repository or a program name) stands for, when it is one of the suite.
pub fn repository(name: &str) -> Option<&'static str> {
    find_app(name).map(|a| a.repo).or_else(|| {
        KNOWN_PROGRAMS
            .iter()
            .find(|k| {
                k.eq_ignore_ascii_case(name)
                    || crate::registry::program_name(k).eq_ignore_ascii_case(name)
            })
            .copied()
    })
}

/// The last lines of the output, without control characters.
fn last_lines(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.chars()
                .filter(|c| !c.is_control())
                .take(MAX_LINE_CHARS)
                .collect()
        })
        .collect();
    let skip = lines.len().saturating_sub(MAX_LINES);
    lines.into_iter().skip(skip).collect()
}

/// Reads an output as it comes, keeping only its end, and hands it over when it closes.
fn drain(from: Option<impl Read + Send + 'static>) -> mpsc::Receiver<Vec<u8>> {
    let (done, kept) = mpsc::channel();
    std::thread::spawn(move || {
        let mut end = Vec::new();
        if let Some(mut from) = from {
            let mut block = [0u8; 4096];
            while let Ok(n @ 1..) = from.read(&mut block) {
                end.extend_from_slice(&block[..n]);
                if end.len() > 2 * KEPT_BYTES {
                    end.drain(..end.len() - KEPT_BYTES);
                }
            }
        }
        let _ = done.send(end);
    });
    kept
}

/// Runs the updater for `repo` and waits for it, at most `DEFAULT_TIMEOUT_S`.
pub fn run(program: &Path, repo: &str) -> Result<Report, String> {
    run_within(program, repo, Duration::from_secs(DEFAULT_TIMEOUT_S))
}

/// Runs the updater for `repo` and waits for it; one that has not ended after `limit` is stopped. It has no input, so a question of its build can not hang on the launcher.
pub fn run_within(program: &Path, repo: &str, limit: Duration) -> Result<Report, String> {
    if !program.is_absolute() || !program.is_file() {
        return Err(format!("{}: there is no such program", program.display()));
    }
    let failed = |e: std::io::Error| format!("{}: {e}", program.display());
    let mut child = Command::new(program)
        .args(["--cli", "update", repo])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(failed)? {
            break status;
        }
        if started.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "{}: did not end in {} s and was stopped",
                program.display(),
                limit.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    // something it started may still hold an output open: it is not waited for for ever
    let wait = Duration::from_secs(2);
    let mut all = out.recv_timeout(wait).unwrap_or_default();
    all.push(b'\n');
    all.extend(err.recv_timeout(wait).unwrap_or_default());
    Ok(Report {
        ok: status.success(),
        lines: last_lines(&all),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_a_program_or_of_a_repository_gives_the_repository_and_others_nothing() {
        assert_eq!(repository("drillpro"), Some("EH3D-DRILLPRO"));
        assert_eq!(repository("eh3d-drillpro"), Some("EH3D-DRILLPRO"));
        assert_eq!(repository("--cli"), None);
        assert_eq!(repository("nothing"), None);
    }

    #[test]
    fn only_the_last_lines_of_the_answer_are_kept_without_control_characters() {
        let text: String = (0..30).map(|i| format!("line \u{1b}{i}\n\n")).collect();
        let lines = last_lines(text.as_bytes());
        assert_eq!(lines.len(), MAX_LINES);
        assert_eq!(lines.first().unwrap(), "line 10");
        assert_eq!(lines.last().unwrap(), "line 29");
    }

    #[test]
    fn a_program_that_is_not_there_is_told() {
        let why = run(Path::new("eh3d-updater"), "EH3D-DRILLPRO").unwrap_err();
        assert!(why.contains("no such program"), "{why}");
    }
}
