// =============================================================================
// EH3D-SUITE-LAUNCHER - src/fab_window.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The section "Local manufacture" of the window, without any screen: what the person has typed, what was shown before anything is written and the steps (the ones of
//! `fabrication`, the same the command line makes). It works on the `.eh3d` archive that is open. Nothing is written without the list having been shown first.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eh3d_project::{Password, Signer};

use crate::fab_text::Fab;
use crate::fabrication::{self, BranchLine, Refusal, Request, PROFILES};
use crate::window::{Status, Window};

/// The fields that are filled by choosing a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickField {
    Key,
    Results,
    PublicKey,
}

/// What would leave, as it was shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub request: Request,
    /// The names of the files that leave.
    pub files: Vec<String>,
    pub stay: Vec<String>,
    pub warnings: Vec<String>,
}

/// The results of a factory, as they were shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    results: PathBuf,
    pubkey: String,
    lots: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    /// Each line with whether it is a warning.
    pub lines: Vec<(String, bool)>,
    pub nothing_new: bool,
    /// The lots that the project holds with other content.
    pub conflicts: bool,
    /// Whether a given public key stands behind the results.
    pub verified: bool,
}

/// What the section holds.
#[derive(Debug, Clone, Default)]
pub struct FabPanel {
    /// The archive the rest belongs to.
    file: Option<PathBuf>,
    pub branches: Vec<BranchLine>,
    /// The place of the profile in `PROFILES`.
    pub profile: usize,
    /// `code`, `cad` and `origin` marked for this export.
    pub marked: [bool; 3],
    pub revision: String,
    /// The package to write; empty takes `default_package`.
    pub package: String,
    pub key: String,
    pub password: String,
    pub sign_branches: bool,
    pub preview: Option<Preview>,
    pub results: String,
    pub pubkey: String,
    pub replace_lots: bool,
    /// Import results that no given key stands behind (off until the person ticks it).
    pub accept_unsigned: bool,
    pub shown: Option<Shown>,
    pub replace_signature: bool,
}

impl FabPanel {
    /// The request of what is chosen now.
    pub fn request(&self) -> Request {
        let name = PROFILES.get(self.profile).copied().unwrap_or(PROFILES[0]);
        let mut request = Request::of(name);
        for (word, marked) in eh3d_project::export::SOURCES.iter().zip(self.marked) {
            if marked {
                request.marked.insert((*word).to_owned());
            }
        }
        let revision = self.revision.trim();
        if !revision.is_empty() {
            request.revision = Some(revision.to_owned());
        }
        request
    }

    /// Whether what is shown is what is chosen now, so that it may be written.
    pub fn may_export(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|p| p.request == self.request())
    }

    /// Whether the results that are shown are the ones typed now and there is something to import.
    pub fn may_import(&self) -> bool {
        self.shown.as_ref().is_some_and(|s| {
            s.results == Path::new(self.results.trim())
                && s.pubkey == self.pubkey.trim()
                && !s.nothing_new
                && (!s.conflicts || self.replace_lots)
                && (s.verified || self.accept_unsigned)
        })
    }

    /// The archive the section works on.
    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// The package written when no name is given: beside the project, with the name of the profile.
    pub fn default_package(&self) -> String {
        let Some(file) = &self.file else {
            return String::new();
        };
        let stem = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("project");
        let profile = PROFILES.get(self.profile).copied().unwrap_or(PROFILES[0]);
        file.with_file_name(format!("{stem}-{profile}.eh3d"))
            .display()
            .to_string()
    }
}

impl Window {
    /// Follows the open project: another archive (or none) empties what was typed and shown, and its branches are read.
    pub fn fab_follow(&mut self) {
        let archive = self.project.as_ref().and_then(|p| p.archive.clone());
        if archive == self.fab.file {
            return;
        }
        self.fab = FabPanel {
            file: archive,
            ..FabPanel::default()
        };
        self.fab_reload();
    }

    /// Reads the branches of manufacture again.
    pub fn fab_reload(&mut self) {
        let Some(file) = self.fab.file.clone() else {
            return;
        };
        match fabrication::list(&file) {
            Ok(branches) => self.fab.branches = branches,
            Err(e) => {
                self.fab.branches.clear();
                self.fab_refused(e);
            }
        }
    }

    fn fab_refused(&mut self, why: Refusal) -> bool {
        self.details.clear();
        self.status = Status::Failed(why.text(self.lang));
        false
    }

    fn fab_said(&mut self, word: Fab, values: &[&str]) -> bool {
        self.details.clear();
        self.status = Status::Said(word.say(self.lang, values));
        true
    }

    fn fab_archive(&mut self) -> Option<PathBuf> {
        self.fab_follow();
        let file = self.fab.file.clone();
        if file.is_none() {
            self.details.clear();
            self.status = Status::NoProjectOpen;
        }
        file
    }

    /// Shows what would leave with what is chosen. Nothing is written.
    pub fn fab_preview(&mut self) -> bool {
        let Some(file) = self.fab_archive() else {
            return false;
        };
        self.fab.preview = None;
        let request = self.fab.request();
        match fabrication::plan(&file, &request) {
            Ok(planned) => {
                let report = planned.report();
                self.fab.preview = Some(Preview {
                    request,
                    files: planned.files(),
                    stay: report.left_out.clone(),
                    warnings: report.warnings.clone(),
                });
                let count = report.files.len().to_string();
                self.fab_said(Fab::FilesLeave, &[&count])
            }
            Err(e) => self.fab_refused(e),
        }
    }

    /// Writes the package that was shown, signed with the key.
    pub fn fab_export(&mut self) -> bool {
        let Some(file) = self.fab_archive() else {
            return false;
        };
        let typed = std::mem::take(&mut self.fab.password);
        let Some(preview) = self.fab.preview.clone().filter(|_| self.fab.may_export()) else {
            return self.fab_refused(Refusal::Said(Fab::ChangedSincePreview, Vec::new()));
        };
        let key = self.fab.key.trim().to_owned();
        if key.is_empty() {
            return self.fab_refused(Refusal::Said(Fab::NeedKey, Vec::new()));
        }
        let out = match self.fab.package.trim() {
            "" => PathBuf::from(self.fab.default_package()),
            typed => PathBuf::from(typed),
        };
        let done = fabrication::signer(Path::new(&key), || Ok(Password::new(typed))).and_then(
            |(signer, _)| {
                let planned = fabrication::plan(&file, &preview.request)?;
                if planned.files() != preview.files {
                    return Err(Refusal::Said(Fab::ChangedSincePreview, Vec::new()));
                }
                planned.write(&out, &signer, self.fab.sign_branches)?;
                Ok(signer.key_id().to_string())
            },
        );
        match done {
            Ok(id) => self.fab_said(Fab::Written, &[&out.display().to_string(), &id]),
            Err(e) => self.fab_refused(e),
        }
    }

    /// Signs the whole project.
    pub fn fab_sign(&mut self) -> bool {
        let Some(file) = self.fab_archive() else {
            return false;
        };
        let typed = std::mem::take(&mut self.fab.password);
        let key = self.fab.key.trim().to_owned();
        if key.is_empty() {
            return self.fab_refused(Refusal::Said(Fab::NeedKey, Vec::new()));
        }
        match fabrication::sign(&file, self.fab.replace_signature, Path::new(&key), || {
            Ok(Password::new(typed))
        }) {
            Ok((id, _)) => {
                self.fab_reload();
                self.fab_said(Fab::Signed, &[&id])
            }
            Err(e) => self.fab_refused(e),
        }
    }

    fn fab_pubkeys(&self) -> Vec<PathBuf> {
        match self.fab.pubkey.trim() {
            "" => Vec::new(),
            key => vec![PathBuf::from(key)],
        }
    }

    /// Shows the results of a factory. Nothing is written.
    pub fn fab_look(&mut self) -> bool {
        let Some(file) = self.fab_archive() else {
            return false;
        };
        self.fab.shown = None;
        let results = PathBuf::from(self.fab.results.trim());
        match fabrication::look(&file, &results, &self.fab_pubkeys()) {
            Ok(looked) => {
                let nothing_new = looked.nothing_new();
                self.fab.shown = Some(Shown {
                    results,
                    pubkey: self.fab.pubkey.trim().to_owned(),
                    lots: looked.lots().clone(),
                    lines: looked.lines(self.lang),
                    nothing_new,
                    conflicts: !looked.incoming.conflicts.is_empty(),
                    verified: looked.verified,
                });
                if nothing_new {
                    self.fab_said(Fab::NothingNew, &[])
                } else {
                    self.fab_said(Fab::Results, &[])
                }
            }
            Err(e) => self.fab_refused(e),
        }
    }

    /// Imports the results that were shown.
    pub fn fab_import(&mut self) -> bool {
        let Some(file) = self.fab_archive() else {
            return false;
        };
        let Some(shown) = self.fab.shown.clone().filter(|_| self.fab.may_import()) else {
            return self.fab_refused(Refusal::Said(Fab::ChangedSincePreview, Vec::new()));
        };
        let done = fabrication::look(&file, &shown.results, &self.fab_pubkeys()).and_then(|l| {
            if *l.lots() != shown.lots {
                return Err(Refusal::Said(Fab::ChangedSincePreview, Vec::new()));
            }
            l.apply(self.fab.replace_lots, self.fab.accept_unsigned)
        });
        match done {
            Ok((count, was_signed)) => {
                self.fab.shown = None;
                self.fab_reload();
                self.fab_said(Fab::Imported, &[&count.to_string()]);
                if was_signed {
                    self.details = vec![Fab::SignAgain.say(self.lang, &[])];
                }
                true
            }
            Err(e) => self.fab_refused(e),
        }
    }
}
