// =============================================================================
// EH3D-SUITE-LAUNCHER - src/install.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The programs installed from the releases. Each version has a folder of its own, `<install folder>/<repository>/<version>`, so installing never writes over a file and
//! never replaces anything. Installing only unpacks a package that agrees with the signed record of its release (`releases`): nothing of it is run, there is no installer.
//! The caller asks the person first.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::releases::{
    self, find_app, is_version, package_stem, App, Channel, Failure, Published, APPS,
};

/// The most files and the most bytes a package may unpack to.
pub const MAX_ENTRIES: usize = 2_000;
pub const MAX_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;

/// One installed version of a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub repo: String,
    pub version: String,
    pub dir: PathBuf,
    /// The program a person starts.
    pub exe: PathBuf,
}

fn exe_name(app: &App) -> String {
    format!("{}{}", app.program, std::env::consts::EXE_SUFFIX)
}

/// Where a version of a program is installed.
pub fn version_dir(root: &Path, app: &App, version: &str) -> PathBuf {
    root.join(app.repo).join(version)
}

/// The installed versions, by repository and with the newest version first. A folder with no program in it is not an installed version.
pub fn installed(root: &Path) -> Vec<Installed> {
    let mut out = Vec::new();
    // a relative folder would let the current directory choose what is started
    if !root.is_absolute() {
        return out;
    }
    for app in APPS {
        let Ok(entries) = fs::read_dir(root.join(app.repo)) else {
            continue;
        };
        let mut versions: Vec<Installed> = entries
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let version = e.file_name().into_string().ok()?;
                let dir = e.path();
                let exe = dir.join(exe_name(app));
                (is_version(&version) && exe.is_file()).then(|| Installed {
                    repo: app.repo.to_string(),
                    version,
                    dir,
                    exe,
                })
            })
            .collect();
        versions.sort_by_key(|i| {
            let mut n = crate::registry::version_numbers(&i.version).unwrap_or_default();
            n.resize(4, 0);
            std::cmp::Reverse(n)
        });
        out.append(&mut versions);
    }
    out
}

/// Whether that version is there with its program (a folder alone is not an installed version).
pub fn is_installed(root: &Path, app: &App, version: &str) -> bool {
    installed(root)
        .iter()
        .any(|i| i.repo == app.repo && i.version == version)
}

/// Moves the folder of a version that has no program in it to the trash folder, as `retire` does, so that it can be installed again.
pub fn set_aside(root: &Path, app: &App, version: &str) -> Result<PathBuf, Failure> {
    let dir = version_dir(root, app, version);
    retire(
        root,
        &Installed {
            repo: app.repo.to_string(),
            version: version.to_string(),
            exe: dir.join(exe_name(app)),
            dir,
        },
    )
}

/// The files of the folder of the previous version that the new one does not have, and the settings files (`.cfg`, `.ini`, `.conf`) that it has with other contents: what
/// a person put or changed beside the program (the settings of a machine, for one) and that the new version will not read.
pub fn left_behind(previous: &Path, new: &Path) -> Vec<String> {
    let mut left: Vec<String> = fs::read_dir(previous)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let old = e.path();
            let there = new.join(e.file_name());
            let settings = old.extension().is_some_and(|x| {
                ["cfg", "ini", "conf"]
                    .iter()
                    .any(|s| x.eq_ignore_ascii_case(s))
            });
            old.is_file()
                && (!there.exists() || (settings && fs::read(&old).ok() != fs::read(&there).ok()))
        })
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    left
}

/// The folder of the install folder that retired versions are moved to. `installed` never looks in it.
pub const TRASH_FOLDER: &str = ".trash";

/// Retires an installed version: its folder is moved, whole, to `<install folder>/.trash/<repository>/<version>` (with `-2`, `-3`... when one is there already). Nothing is
/// deleted. Only the folder of a version of a program that is inside the install folder is moved, never a link and never the version that is running this program.
/// The caller asks the person first.
pub fn retire(root: &Path, found: &Installed) -> Result<PathBuf, Failure> {
    let app = find_app(&found.repo).ok_or_else(|| refused("this is not a program of the suite"))?;
    if !root.is_absolute() || !is_version(&found.version) {
        return Err(refused("this is not an installed version"));
    }
    let dir = version_dir(root, app, &found.version);
    let real = fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir());
    if !real || !crate::launch::is_inside(&dir, root) {
        return Err(refused(format!(
            "{} is not a folder inside the install folder",
            dir.display()
        )));
    }
    if std::env::current_exe().is_ok_and(|exe| crate::launch::is_inside(&exe, &dir)) {
        return Err(refused("this version is the one that is running"));
    }
    let disk = |p: &Path, e: std::io::Error| Failure::Disk(format!("{}: {e}", p.display()));
    let trash = root.join(TRASH_FOLDER).join(app.repo);
    fs::create_dir_all(&trash).map_err(|e| disk(&trash, e))?;
    let mut target = trash.join(&found.version);
    let mut n = 1;
    while fs::symlink_metadata(&target).is_ok() {
        n += 1;
        target = trash.join(format!("{}-{n}", found.version));
    }
    fs::rename(&dir, &target).map_err(|e| disk(&dir, e))?;
    Ok(target)
}

/// The newest installed version of the program that `name` stands for (repository or program name).
pub fn newest(root: &Path, name: &str) -> Option<Installed> {
    let app = find_app(name)?;
    installed(root).into_iter().find(|i| i.repo == app.repo)
}

/// The installed version that is later than `version`, when there is one: installing `version` would go back.
pub fn later_installed(root: &Path, app: &App, version: &str) -> Option<String> {
    newest(root, app.repo)
        .map(|i| i.version)
        .filter(|here| crate::registry::is_newer(here, version))
}

/// The program of an installed version, once it is seen to be inside the install folder.
pub fn resolve(root: &Path, found: &Installed) -> Result<PathBuf, String> {
    if crate::launch::is_inside(&found.exe, root) {
        Ok(found.exe.clone())
    } else {
        Err(format!(
            "{}: the program is not inside {}",
            found.repo,
            root.display()
        ))
    }
}

fn refused(why: impl Into<String>) -> Failure {
    Failure::Refused(why.into())
}

/// The path of an entry of a package below the folder `stem`, or a refusal: it may not be absolute, climb with `..`, name a drive or a stream, or sit outside `stem`.
fn inside_stem(name: &str, stem: &str) -> Result<PathBuf, Failure> {
    let bad = || {
        refused(format!(
            "the package has a path that is not allowed: {name}"
        ))
    };
    if name.contains(['\\', ':']) || name.chars().any(char::is_control) {
        return Err(bad());
    }
    let mut parts = Path::new(name).components();
    if parts.next() != Some(Component::Normal(stem.as_ref())) {
        return Err(bad());
    }
    let mut out = PathBuf::new();
    for part in parts {
        match part {
            Component::Normal(p) => out.push(p),
            _ => return Err(bad()),
        }
    }
    Ok(out)
}

struct Writer<'a> {
    out: &'a Path,
    entries: usize,
    bytes: u64,
}

impl Writer<'_> {
    fn count(&mut self) -> Result<(), Failure> {
        self.entries += 1;
        if self.entries > MAX_ENTRIES {
            return Err(refused("the package has too many files"));
        }
        Ok(())
    }

    fn file(&mut self, relative: &Path, from: impl Read, program: bool) -> Result<(), Failure> {
        let to = self.out.join(relative);
        let disk = |e: std::io::Error| Failure::Disk(format!("{}: {e}", to.display()));
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(disk)?;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&to)
            .map_err(disk)?;
        let left = MAX_UNPACKED_BYTES - self.bytes;
        let n = std::io::copy(&mut from.take(left + 1), &mut file).map_err(disk)?;
        if n > left {
            return Err(refused("the package unpacks to too much"));
        }
        self.bytes += n;
        // on disk before the folder is given its name: a cut of the power leaves no empty program
        file.sync_all().map_err(disk)?;
        #[cfg(unix)]
        if program {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&to, fs::Permissions::from_mode(0o755)).map_err(disk)?;
        }
        #[cfg(not(unix))]
        let _ = program;
        Ok(())
    }
}

/// Unpacks the folder `stem` of a package (`.zip` or `.tar.gz`) into the new folder `out`. Only plain files and folders are accepted: a link or anything else refuses the
/// whole package, and so does a path that leaves `stem`.
pub fn unpack(archive: &Path, zip: bool, stem: &str, out: &Path) -> Result<(), Failure> {
    let disk = |e: std::io::Error| Failure::Disk(e.to_string());
    let bad = |e: &dyn std::fmt::Display| refused(format!("the package cannot be read: {e}"));
    fs::create_dir(out).map_err(disk)?;
    let mut writer = Writer {
        out,
        entries: 0,
        bytes: 0,
    };
    // a program has no extension in its name
    let program = |p: &Path| p.extension().is_none();
    if zip {
        let mut z =
            zip::ZipArchive::new(fs::File::open(archive).map_err(disk)?).map_err(|e| bad(&e))?;
        for i in 0..z.len() {
            let entry = z.by_index(i).map_err(|e| bad(&e))?;
            writer.count()?;
            let name = entry.name().map_err(|e| bad(&e))?.to_string();
            if entry
                .unix_mode()
                .is_some_and(|m| m & 0o170_000 == 0o120_000)
            {
                return Err(refused(format!("the package has a link: {name}")));
            }
            let relative = inside_stem(&name, stem)?;
            if entry.is_dir() {
                fs::create_dir_all(out.join(&relative)).map_err(disk)?;
            } else {
                let is_program = program(&relative);
                writer.file(&relative, entry, is_program)?;
            }
        }
    } else {
        let gz = flate2::read::GzDecoder::new(fs::File::open(archive).map_err(disk)?);
        let mut t = tar::Archive::new(gz);
        for entry in t.entries().map_err(|e| bad(&e))? {
            let entry = entry.map_err(|e| bad(&e))?;
            writer.count()?;
            let name = String::from_utf8(entry.path_bytes().into_owned()).map_err(|e| bad(&e))?;
            let kind = entry.header().entry_type();
            if !kind.is_file() && !kind.is_dir() {
                return Err(refused(format!(
                    "the package has something that is not a file: {name}"
                )));
            }
            let relative = inside_stem(&name, stem)?;
            if kind.is_dir() {
                fs::create_dir_all(out.join(&relative)).map_err(disk)?;
            } else {
                let is_program = program(&relative);
                writer.file(&relative, entry, is_program)?;
            }
        }
    }
    Ok(())
}

static STAGE: AtomicU64 = AtomicU64::new(0);

/// A staging folder that was not written to for this long belongs to a run that was cut.
const STAGING_ABANDONED: Duration = Duration::from_secs(24 * 60 * 60);

/// Removes the staging folders (`.staging-<process>-<number>`) under `root` that nothing was written to for `older_than`, and says how many. Only folders of this program's
/// own naming are touched, never a link.
pub fn clean_staging(root: &Path, older_than: Duration) -> usize {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let ours = |name: &str| {
        name.strip_prefix(".staging-")
            .and_then(|rest| rest.split_once('-'))
            .is_some_and(|(process, n)| number(process) && number(n))
    };
    fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(ours))
        .filter(|e| {
            fs::symlink_metadata(e.path()).is_ok_and(|m| {
                m.is_dir()
                    && m.modified()
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| age >= older_than)
            })
        })
        .filter(|e| fs::remove_dir_all(e.path()).is_ok())
        .count()
}

/// Installs the version of `release` of `app` for the system `label` under `root`. In this order: the signed record of the release, the package and its SHA-256, the
/// unpacking into a staging folder, and only then one rename to the folder of the version, which must not exist. Any refusal leaves `root` as it was.
pub fn install(
    channel: &Channel,
    app: &App,
    release: &Published,
    label: &str,
    root: &Path,
) -> Result<Installed, Failure> {
    if !root.is_absolute() {
        return Err(refused("the install folder needs a full path"));
    }
    if !is_version(&release.version) {
        return Err(refused("the version is not a version"));
    }
    let dir = version_dir(root, app, &release.version);
    if dir.exists() {
        return Err(refused(format!(
            "{} exists already and is not written over",
            dir.display()
        )));
    }
    let package = releases::signed_package(channel, app, release, label)?;
    let disk = |p: &Path, e: std::io::Error| Failure::Disk(format!("{}: {e}", p.display()));
    fs::create_dir_all(root).map_err(|e| disk(root, e))?;
    clean_staging(root, STAGING_ABANDONED);
    let stage = root.join(format!(
        ".staging-{}-{}",
        std::process::id(),
        STAGE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&stage).map_err(|e| disk(&stage, e))?;
    let done = (|| {
        let file = stage.join(&package.name);
        releases::download(channel, &package, &file)?;
        let out = stage.join("unpacked");
        let stem = package_stem(app, &release.version, label);
        unpack(&file, label.starts_with("windows"), &stem, &out)?;
        let program = if label.starts_with("windows") {
            format!("{}.exe", app.program)
        } else {
            app.program.to_string()
        };
        if !out.join(&program).is_file() {
            return Err(refused(format!("the package has no {program}")));
        }
        let parent = root.join(app.repo);
        fs::create_dir_all(&parent).map_err(|e| disk(&parent, e))?;
        fs::rename(&out, &dir).map_err(|e| disk(&dir, e))?;
        Ok(Installed {
            repo: app.repo.to_string(),
            version: release.version.clone(),
            exe: dir.join(program),
            dir: dir.clone(),
        })
    })();
    let _ = fs::remove_dir_all(&stage);
    done
}
