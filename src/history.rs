// =============================================================================
// EH3D-SUITE-LAUNCHER - src/history.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the launcher did with the projects: one line for each action (when, what, which project and a detail), kept in `history.txt` in the folder of the launcher, at most
//! `MAX_ENTRIES` lines. It is a convenience for the person: a line that cannot be understood is left out and nothing depends on it.

use crate::lang::{Lang, Msg};
use crate::limit;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// The file of the history, in the folder of the launcher.
pub const HISTORY_FILE: &str = "history.txt";
/// The record of what was installed and retired, in the folder of the launcher: the same lines, with the repository where a project has its path.
pub const INSTALLS_FILE: &str = "installs.txt";
/// The most lines that are kept; the oldest go.
pub const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Created,
    Opened,
    Added,
    Removed,
    Saved,
    Packed,
    Unpacked,
    Installed,
    Retired,
}

impl Action {
    pub const ALL: [Action; 9] = [
        Action::Created,
        Action::Opened,
        Action::Added,
        Action::Removed,
        Action::Saved,
        Action::Packed,
        Action::Unpacked,
        Action::Installed,
        Action::Retired,
    ];

    /// The word the file holds.
    pub fn key(self) -> &'static str {
        match self {
            Action::Created => "created",
            Action::Opened => "opened",
            Action::Added => "added",
            Action::Removed => "removed",
            Action::Saved => "saved",
            Action::Packed => "packed",
            Action::Unpacked => "unpacked",
            Action::Installed => "installed",
            Action::Retired => "retired",
        }
    }

    /// The word a person reads.
    pub fn msg(self) -> Msg {
        match self {
            Action::Created => Msg::ActCreated,
            Action::Opened => Msg::ActOpened,
            Action::Added => Msg::ActAdded,
            Action::Removed => Msg::ActRemoved,
            Action::Saved => Msg::ActSaved,
            Action::Packed => Msg::ActPacked,
            Action::Unpacked => Msg::ActUnpacked,
            Action::Installed => Msg::ActInstalled,
            Action::Retired => Msg::ActRetired,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Seconds since 1970 (UTC).
    pub time: u64,
    pub action: Action,
    /// The full path of the project (the archive or the project list).
    pub project: String,
    /// The file that was added or removed, or empty.
    pub detail: String,
}

impl Entry {
    fn line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}",
            self.time,
            self.action.key(),
            clean(&self.project),
            clean(&self.detail)
        )
    }

    fn parse(line: &str) -> Option<Entry> {
        let mut parts = line.splitn(4, '\t');
        let time = parts.next()?.parse().ok()?;
        let key = parts.next()?;
        let action = Action::ALL.into_iter().find(|a| a.key() == key)?;
        let project = parts.next().filter(|p| !p.is_empty())?.to_string();
        let detail = parts.next().unwrap_or("").to_string();
        Some(Entry {
            time,
            action,
            project,
            detail,
        })
    }

    /// The line a person reads: the time, the action, the project and the detail.
    pub fn text(&self, lang: Lang) -> String {
        let mut out = format!(
            "{}  {}  {}",
            when(self.time),
            self.action.msg().tr(lang),
            self.project
        );
        if !self.detail.is_empty() {
            out.push_str("  ");
            out.push_str(&self.detail);
        }
        out
    }
}

/// A text without the characters that would break a line of the file.
fn clean(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// `YYYY-MM-DD HH:MM UTC` of a time in seconds since 1970 (the proleptic Gregorian calendar).
pub fn when(time: u64) -> String {
    let days = time / 86_400;
    let rest = time % 86_400;
    // the calendar by eras of 400 years that start on 1 March
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3600,
        (rest % 3600) / 60
    )
}

/// The entries of the file, the newest first. A file that is not there is an empty history; one that is larger than `max_bytes` or not text is the error with its code.
pub fn load(path: &Path, max_bytes: u64) -> Result<Vec<Entry>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = limit::read_text_limited(path, max_bytes)?;
    let mut entries: Vec<Entry> = text.lines().filter_map(Entry::parse).collect();
    entries.reverse();
    entries.truncate(MAX_ENTRIES);
    Ok(entries)
}

/// The entries of one project, the newest first.
pub fn of_project(entries: &[Entry], project: &str) -> Vec<Entry> {
    entries
        .iter()
        .filter(|e| e.project == clean(project))
        .cloned()
        .collect()
}

/// Writes one line at the end of the history, under the lock of the file; the oldest lines beyond `MAX_ENTRIES` go.
pub fn add(
    path: &Path,
    action: Action,
    project: &str,
    detail: &str,
    max_bytes: u64,
) -> Result<(), String> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    add_at(path, time, action, project, detail, max_bytes)
}

/// A line of the record of installations (`installs.txt` in `dir`): the repository, the version and the folder.
pub fn add_install(
    dir: &Path,
    action: Action,
    repo: &str,
    version: &str,
    folder: &Path,
    max_bytes: u64,
) -> Result<(), String> {
    add(
        &dir.join(INSTALLS_FILE),
        action,
        repo,
        &format!("{version}  {}", folder.display()),
        max_bytes,
    )
}

/// `add` with the time given.
pub fn add_at(
    path: &Path,
    time: u64,
    action: Action,
    project: &str,
    detail: &str,
    max_bytes: u64,
) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let entry = Entry {
        time,
        action,
        project: project.to_string(),
        detail: detail.to_string(),
    };
    crate::project::with_lock(path, || {
        // a history that cannot be read (too large or not text) starts again: nothing depends on it
        let mut entries = load(path, max_bytes).unwrap_or_default();
        entries.reverse();
        entries.push(entry);
        let skip = entries.len().saturating_sub(MAX_ENTRIES);
        let text: String = entries.iter().skip(skip).map(|e| e.line() + "\n").collect();
        crate::project::write_atomic(path, &text).map_err(|e| format!("{}: {e}", path.display()))
    })?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_written_as_a_date_and_an_hour() {
        assert_eq!(when(0), "1970-01-01 00:00 UTC");
        assert_eq!(when(86_399), "1970-01-01 23:59 UTC");
        assert_eq!(when(951_782_400), "2000-02-29 00:00 UTC");
        assert_eq!(when(4_102_444_800), "2100-01-01 00:00 UTC");
    }

    #[test]
    fn a_line_that_cannot_be_understood_is_left_out_and_the_rest_is_kept() {
        assert!(Entry::parse("").is_none());
        assert!(Entry::parse("x\topened\t/p\t").is_none());
        assert!(Entry::parse("1\tburned\t/p\t").is_none());
        assert!(Entry::parse("1\topened\t\t").is_none());
        let e = Entry::parse("5\tadded\t/p.eh3d\ta.gtl").unwrap();
        assert_eq!(
            (e.time, e.action, e.detail.as_str()),
            (5, Action::Added, "a.gtl")
        );
        assert_eq!(Entry::parse(&e.line()), Some(e));
    }
}
