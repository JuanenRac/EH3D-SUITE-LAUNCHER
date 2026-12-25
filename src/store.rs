// =============================================================================
// EH3D-SUITE-LAUNCHER - src/store.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The part of the window about the published versions and the installed programs, with no screen: the switch of the network (off unless `launcher.cfg` or the person turns
//! it on), the check, the question before an installation, the installation and starting an installed program. The work that takes time is handed out as a job that the screen
//! runs on a thread of its own.

use std::path::{Path, PathBuf};

use crate::install::{self, Installed};
use crate::registry::{is_newer, KNOWN_PROGRAMS};
use crate::releases::{self, App, Channel, Published, Row, State};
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
        }
    }

    /// Whether a check or an installation is under way.
    pub fn busy(&self) -> bool {
        self.checking || self.installing.is_some()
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
        self.status = Status::Checked { newer };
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
