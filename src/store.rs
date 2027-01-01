// =============================================================================
// EH3D-SUITE-LAUNCHER - src/store.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The part of the window about the published versions and the installed programs, with no screen: the switch of the network (off unless `launcher.cfg` or the person turns
//! it on), the check, the question before an installation, the installation and starting an installed program. The work that takes time is handed out as a job that the screen
//! runs on a thread of its own.

use std::path::{Path, PathBuf};

use crate::cli_text::Say;
use crate::history::{self, Action};
use crate::install::{self, Installed};
use crate::registry::{is_newer, KNOWN_PROGRAMS};
use crate::releases::{self, App, Channel, Published, Row, State};
use crate::updater::{self, Report};
use crate::window::{LaunchJob, Status, Window, OWN_NAME};

/// An installation that waits for the person to confirm it.
#[derive(Debug, Clone)]
pub struct Plan {
    pub app: &'static App,
    pub release: Published,
    /// The folder the version would be installed in.
    pub dir: PathBuf,
}

/// What the window knows about the releases.
#[derive(Debug, Clone)]
pub struct Store {
    /// The switch of the network. It starts as `check_updates` of `launcher.cfg` says (off without it) and is not written back.
    pub online: bool,
    pub channel: Channel,
    /// The system whose packages are taken; `None` when none is made for this one.
    pub label: Option<&'static str>,
    /// The answer of the latest check.
    pub rows: Vec<Row>,
    pub installed: Vec<Installed>,
    pub checking: bool,
    pub confirm: Option<Plan>,
    pub installing: Option<String>,
    /// A version that waits for the person to confirm that it is retired.
    pub retiring: Option<Installed>,
    /// A program (repository) that waits for the person to confirm its update.
    pub update_confirm: Option<&'static str>,
    /// The program EH3D-UPDATER is working on.
    pub updating: Option<String>,
    /// What the updater said the last time.
    pub report: Vec<String>,
}

impl Store {
    pub fn new(online: bool) -> Store {
        Store {
            online,
            channel: Channel::default(),
            label: releases::platform_label(),
            rows: Vec::new(),
            installed: Vec::new(),
            checking: false,
            confirm: None,
            installing: None,
            retiring: None,
            update_confirm: None,
            updating: None,
            report: Vec::new(),
        }
    }

    /// Whether a check, an installation or an update is under way.
    pub fn busy(&self) -> bool {
        self.checking || self.installing.is_some() || self.updating.is_some()
    }
}

/// The work of a check.
#[derive(Debug, Clone)]
pub struct CheckJob {
    pub channel: Channel,
    /// The version of each program that is on this computer.
    pub here: Vec<(String, String)>,
}

pub fn run_check(job: &CheckJob) -> Vec<Row> {
    releases::check(&job.channel, KNOWN_PROGRAMS, |repo| {
        job.here
            .iter()
            .find(|(r, _)| r == repo)
            .map(|(_, v)| v.clone())
    })
}

/// The work of an installation that was confirmed.
#[derive(Debug, Clone)]
pub struct InstallJob {
    pub channel: Channel,
    pub plan: Plan,
    pub label: &'static str,
    pub root: PathBuf,
}

pub fn run_install(job: &InstallJob) -> Result<Installed, String> {
    install::install(
        &job.channel,
        job.plan.app,
        &job.plan.release,
        job.label,
        &job.root,
    )
    .map_err(|e| e.to_string())
}

/// The work of an update that was confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateJob {
    /// The program of EH3D-UPDATER, from `launcher.cfg`.
    pub program: PathBuf,
    pub repo: &'static str,
    /// The longest it is waited for.
    pub limit: std::time::Duration,
}

pub fn run_update(job: &UpdateJob) -> Result<Report, String> {
    updater::run_within(&job.program, job.repo, job.limit)
}

impl Window {
    /// The folder of the installed programs.
    pub fn install_root(&self) -> PathBuf {
        self.settings.install_root(&self.data_dir)
    }

    /// The file a person writes `check_updates = on` in.
    pub fn config_file(&self) -> String {
        self.data_dir
            .join(crate::launch::CONFIG_FILE)
            .display()
            .to_string()
    }

    /// The version of each program that is here: the latest of the installed and of the built one.
    fn versions_here(&self) -> Vec<(String, String)> {
        let mut here: Vec<(String, String)> = Vec::new();
        let installed = self
            .store
            .installed
            .iter()
            .map(|i| (i.repo.as_str(), i.version.as_str()));
        let built = self
            .programs
            .iter()
            .filter(|p| p.built)
            .map(|p| (p.module.name.as_str(), p.module.version.as_str()));
        for (repo, version) in installed.chain(built) {
            match here.iter_mut().find(|(r, _)| r == repo) {
                Some(found) => {
                    if is_newer(version, &found.1) {
                        found.1 = version.to_string();
                    }
                }
                None => here.push((repo.to_string(), version.to_string())),
            }
        }
        here
    }

    /// The button Check now. Nothing is asked of the network unless the switch is on.
    pub fn begin_check(&mut self) -> Option<CheckJob> {
        if self.store.busy() {
            return None;
        }
        self.details.clear();
        if !self.store.online {
            self.status = Status::UpdatesOff(self.config_file());
            return None;
        }
        self.store.checking = true;
        self.store.confirm = None;
        self.status = Status::Checking;
        Some(CheckJob {
            channel: self.store.channel.clone(),
            here: self.versions_here(),
        })
    }

    /// The answer of a check: the new versions are counted and the failures are listed.
    pub fn finish_check(&mut self, rows: Vec<Row>) {
        self.store.checking = false;
        self.details = rows
            .iter()
            .filter_map(|r| {
                let why = r.published.as_ref().err()?;
                Some(format!("{}: {why}", r.repo))
            })
            .collect();
        let newer = rows.iter().filter(|r| r.state == State::Newer).count();
        let failed = rows.iter().filter(|r| r.published.is_err()).count();
        self.status = Status::Checked { newer, failed };
        self.store.rows = rows;
    }

    /// The button Install of a row: nothing is downloaded or written yet, the question is asked.
    pub fn ask_install(&mut self, index: usize) -> bool {
        if self.store.busy() || !self.store.online {
            return false;
        }
        let Some(row) = self.store.rows.get(index).filter(|r| r.installable) else {
            return false;
        };
        let (Some(app), Ok(release)) = (releases::find_app(&row.repo), &row.published) else {
            return false;
        };
        let dir = install::version_dir(&self.install_root(), app, &release.version);
        self.store.confirm = Some(Plan {
            app,
            release: release.clone(),
            dir,
        });
        true
    }

    /// The answer No.
    pub fn cancel_install(&mut self) {
        self.store.confirm = None;
    }

    /// The answer Yes: the only way an installation starts.
    pub fn confirm_install(&mut self) -> Option<InstallJob> {
        if self.store.busy() || !self.store.online {
            return None;
        }
        let plan = self.store.confirm.take()?;
        let label = self.store.label?;
        self.store.installing = Some(plan.app.repo.to_string());
        self.details.clear();
        self.status = Status::Installing {
            name: plan.app.repo.to_string(),
        };
        Some(InstallJob {
            channel: self.store.channel.clone(),
            root: self.install_root(),
            plan,
            label,
        })
    }

    pub fn finish_install(&mut self, result: Result<Installed, String>) {
        self.store.installing = None;
        self.details.clear();
        match result {
            Err(e) => self.status = Status::Failed(e),
            Ok(done) => {
                self.note_install(Action::Installed, &done.repo, &done.version, &done.dir);
                // what a person put beside the previous version stays there: say it
                let previous = self
                    .store
                    .installed
                    .iter()
                    .find(|i| i.repo == done.repo && i.version != done.version);
                if let Some(old) = previous {
                    let left = install::left_behind(&old.dir, &done.dir);
                    if !left.is_empty() {
                        let folder = old.dir.display().to_string();
                        let note = Say::LeftBehind.say(self.lang, &[&left.join(", "), &folder]);
                        self.details.push(note);
                    }
                }
                self.read_installed();
                for row in &mut self.store.rows {
                    if row.repo == done.repo {
                        row.installed = Some(done.version.clone());
                        row.state = State::Current;
                        row.installable = false;
                    }
                }
                self.status = Status::Installed {
                    name: done.repo,
                    version: done.version,
                    dir: done.dir.display().to_string(),
                };
            }
        }
    }

    fn note_install(&mut self, action: Action, repo: &str, version: &str, dir: &Path) {
        if self.ephemeral {
            return;
        }
        let written = history::add_install(
            &self.data_dir,
            action,
            repo,
            version,
            dir,
            self.settings.max_file_bytes(),
        );
        // a record that cannot be written does not undo what was done, and the person is told
        if let Err(e) = written {
            self.details.push(Say::Note.say(self.lang, &[&e]));
        }
    }

    /// The button Retire of an installed version: nothing is moved yet, the question is asked.
    pub fn ask_retire(&mut self, index: usize) -> bool {
        if self.store.busy() {
            return false;
        }
        let Some(found) = self.store.installed.get(index).cloned() else {
            return false;
        };
        if self.running.contains(&found.repo) {
            self.details.clear();
            self.status = Status::Busy { name: found.repo };
            return false;
        }
        self.store.retiring = Some(found);
        true
    }

    /// The answer No.
    pub fn cancel_retire(&mut self) {
        self.store.retiring = None;
    }

    /// The answer Yes: the only way a version is moved to the trash folder.
    pub fn confirm_retire(&mut self) -> bool {
        if self.store.busy() {
            return false;
        }
        let Some(found) = self.store.retiring.take() else {
            return false;
        };
        self.details.clear();
        if self.running.contains(&found.repo) {
            self.status = Status::Busy { name: found.repo };
            return false;
        }
        match install::retire(&self.install_root(), &found) {
            Err(e) => {
                self.status = Status::Failed(e.to_string());
                false
            }
            Ok(moved) => {
                self.note_install(Action::Retired, &found.repo, &found.version, &moved);
                self.read_installed();
                // what the last check said about installed versions is no longer true
                self.store.rows.clear();
                self.status = Status::Retired {
                    name: found.repo,
                    version: found.version,
                    dir: moved.display().to_string(),
                };
                true
            }
        }
    }

    /// The button Update of a program of the suite: offered only with `updater = FULL_PATH`; nothing is run yet, the question is asked.
    pub fn ask_update(&mut self, index: usize) -> bool {
        if self.store.busy() || self.settings.updater.is_none() {
            return false;
        }
        let Some(name) = self.programs.get(index).map(|p| p.module.name.clone()) else {
            return false;
        };
        let Some(repo) = updater::repository(&name) else {
            return false;
        };
        if self.running.contains(&name) {
            self.details.clear();
            self.status = Status::Busy { name };
            return false;
        }
        self.store.update_confirm = Some(repo);
        true
    }

    /// The answer No.
    pub fn cancel_update(&mut self) {
        self.store.update_confirm = None;
    }

    /// The answer Yes: the only way the updater is started.
    pub fn confirm_update(&mut self) -> Option<UpdateJob> {
        if self.store.busy() {
            return None;
        }
        let repo = self.store.update_confirm.take()?;
        let program = self.settings.updater.clone()?;
        self.details.clear();
        if self.running.iter().any(|n| n == repo) {
            self.status = Status::Busy {
                name: repo.to_string(),
            };
            return None;
        }
        self.store.report.clear();
        self.store.updating = Some(repo.to_string());
        self.status = Status::Updating {
            name: repo.to_string(),
        };
        let limit = std::time::Duration::from_secs(self.settings.updater_timeout_s);
        Some(UpdateJob {
            program,
            repo,
            limit,
        })
    }

    /// What the updater told: its lines are kept to be shown, and the programs are read again.
    pub fn finish_update(&mut self, result: Result<Report, String>) {
        let name = self.store.updating.take().unwrap_or_default();
        self.refresh();
        self.status = match result {
            Err(e) => Status::Failed(e),
            Ok(report) => {
                self.store.report = report.lines;
                if report.ok {
                    Status::Updated { name }
                } else {
                    Status::UpdateFailed { name }
                }
            }
        };
    }

    /// Reads the install folder again.
    pub(crate) fn read_installed(&mut self) {
        self.store.installed = install::installed(&self.install_root());
    }

    /// Whether the button Launch of an installed program is offered (this program does not start itself).
    pub fn installed_launchable(&self, found: &Installed) -> bool {
        found.repo != OWN_NAME && !self.running.contains(&found.repo)
    }

    /// The button Launch of an installed program.
    pub fn begin_launch_installed(&mut self, index: usize) -> Option<LaunchJob> {
        let found = self.store.installed.get(index)?.clone();
        if !self.installed_launchable(&found) {
            self.details.clear();
            self.status = Status::Busy { name: found.repo };
            return None;
        }
        let root: PathBuf = self.install_root();
        let bin = match install::resolve(Path::new(&root), &found) {
            Ok(bin) => bin,
            Err(e) => {
                self.details.clear();
                self.status = Status::Failed(e);
                return None;
            }
        };
        self.job(found.repo, bin)
    }
}
