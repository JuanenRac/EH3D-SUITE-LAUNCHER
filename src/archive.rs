// =============================================================================
// EH3D-SUITE-LAUNCHER - src/archive.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A project as one archive that holds its files (`SLCH-026`): the project list (`.eh3dlist`) packed into a `.eh3d` project of the suite, with the files of the job in its branch
//! `manufacturing/` (`project.json` and the files under `layers/`, as the manufacturing programs read them), and unpacked again into a folder with a new project list. Only the branch
//! `manufacturing/` is written; nothing in a project is run. A list whose files are missing or have changed since they were added is not packed, and a file in an archive that would be
//! written outside the folder, or over a file that is there, stops the unpacking with nothing written.
//!
//! The archive is also a project of its own (`create`, `open`, `save`, `add_file`, `remove_file`): its files are worked on in the folder `NAME_files` beside it, which remembers from
//! which state of the branch `manufacturing/` it was written, and saving writes the folder back into that branch only. A job that another program changed since is not written over.

use crate::lang::{fill, Lang, Msg};
use crate::project::{self, Kind, Project};
use eh3d_project::appbranch::{self, Identity};
use eh3d_project::manufacturing::{self as suite, SOURCE_BRANCH};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

/// The branch of this program inside the project: the job, as the other programs read it.
const KIT: appbranch::BranchKit<'static> = suite::kit(
    SOURCE_BRANCH,
    "manufacturing.json",
    env!("CARGO_PKG_VERSION"),
);

/// The most files a project holds (what the programs that read the job accept).
pub const MAX_FILES: usize = suite::MAX_JOB_FILES;

/// What the job calls a file of this kind: `copper`, `solder_mask`, `silkscreen`, `paste`, `outline`, `drill` or `other`, from the extension (the list only knows `gerber`).
pub fn job_kind(path: &Path, kind: Kind) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match (kind, ext.as_str()) {
        (Kind::Drill, _) => "drill",
        (Kind::Gerber, "gtl" | "gbl") => "copper",
        (Kind::Gerber, "gts" | "gbs") => "solder_mask",
        (Kind::Gerber, "gto" | "gbo") => "silkscreen",
        (Kind::Gerber, "gtp" | "gbp") => "paste",
        (Kind::Gerber, "gko" | "gm1" | "gml") => "outline",
        _ => "other",
    }
}

/// The name of a layer inside the job: under `layers/`, with `/` for a separator. The folder of an archive already holds its files under `layers/`, so such a path is kept as it is.
fn inside(rel: &str) -> String {
    if rel.starts_with("layers/") {
        rel.to_string()
    } else {
        format!("layers/{rel}")
    }
}

fn failed(e: impl ToString) -> String {
    e.to_string()
}

/// Packs the project list `list` into the new project `out` (a file that ends in `.eh3d` and is not there yet). The files are read from the folder of the list and checked against their
/// SHA-256 first. Returns the number of files packed and what a person should be told.
pub fn pack(list: &Path, out: &Path) -> Result<(usize, Vec<String>), String> {
    let project = Project::load(list)?;
    let root = list
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if project.layers.len() > MAX_FILES {
        return Err(format!(
            "{}: {} files, more than the {MAX_FILES} a project holds",
            list.display(),
            project.layers.len()
        ));
    }
    let unchecked = project.unchecked();
    if !unchecked.is_empty() {
        return Err(format!(
            "{}: {} file(s) have no checksum, so what is packed cannot be vouched for ({}): add them again",
            list.display(),
            unchecked.len(),
            unchecked.join(", ")
        ));
    }
    let problems = project.verify(root);
    if !problems.is_empty() {
        return Err(format!(
            "{}: nothing was packed: {}",
            list.display(),
            problems.join("; ")
        ));
    }
    if out.exists() {
        return Err(format!(
            "{}: already exists; nothing was overwritten",
            out.display()
        ));
    }
    let (records, files) = collect(&project, root, &Map::new())?;
    let record = serde_json::to_vec_pretty(&json!({
        "name": project.name,
        "layers": records,
        "zero": {"x": project.zero.0, "y": project.zero.1},
    }))
    .map_err(failed)?;
    let identity = Identity {
        name: Some(project.name.clone()),
        id: None,
    };
    let (_, notices) = KIT
        .update(out, &identity, |_, copy| {
            copy.put("project.json", record)?;
            for (rel, bytes) in files {
                copy.put(&rel, bytes)?;
            }
            Ok(())
        })
        .map_err(failed)?;
    Ok((
        project.layers.len(),
        notices.iter().map(ToString::to_string).collect(),
    ))
}

/// The records of the job for the files of `project` (read from `root`) and their bytes. `old` holds what the archive already says of a file (by its name in the job), which is kept.
type Collected = (Vec<Value>, Vec<(String, Vec<u8>)>);

fn collect(project: &Project, root: &Path, old: &Map<String, Value>) -> Result<Collected, String> {
    let mut records = Vec::new();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut total = 0usize;
    for l in &project.layers {
        let bytes = fs::read(root.join(&l.path)).map_err(|e| format!("{}: {e}", l.path))?;
        total = total.saturating_add(bytes.len());
        if total > suite::MAX_JOB_BYTES {
            return Err(format!(
                "the files are above {} bytes, the most a project holds",
                suite::MAX_JOB_BYTES
            ));
        }
        let rel = inside(&l.path);
        if files.iter().any(|(r, _)| r.eq_ignore_ascii_case(&rel)) {
            return Err(format!(
                "{rel}: two files of the list have this name in the job"
            ));
        }
        KIT.check_name(&rel).map_err(failed)?;
        let mut record = old
            .get(&rel)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        record.insert("path".into(), Value::from(rel.clone()));
        record
            .entry("kind")
            .or_insert_with(|| Value::from(job_kind(Path::new(&l.path), l.kind)));
        record
            .entry("name")
            .or_insert_with(|| Value::from(l.path.rsplit('/').next().unwrap_or(&l.path)));
        record.insert("sha256".into(), Value::from(l.sha256.clone()));
        records.push(Value::Object(record));
        files.push((rel, bytes));
    }
    Ok((records, files))
}

/// Whether the name of a file of an archive stays inside the folder it is unpacked to: relative, with plain names only.
fn stays_inside(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.contains('\\')
        && !rel.contains(':')
        && Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// Whether `path` is a link (a symbolic link, or a junction on Windows), looked at without following it. A link that points nowhere is a link too.
fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// The first part of the way to `rel` under `dir` (the folder itself, then each folder, then the file) that is a link, when there is one: the files of an archive are never written
/// through a link, so a link put in the working folder cannot send them to another folder of the person.
fn first_link(dir: &Path, rel: &str) -> Option<PathBuf> {
    if is_link(dir) {
        return Some(dir.to_path_buf());
    }
    let mut walk = dir.to_path_buf();
    for part in Path::new(rel).components() {
        walk.push(part);
        if is_link(&walk) {
            return Some(walk);
        }
    }
    None
}

/// Unpacks the job of the project `archive` into the folder `dir` (made when it is not there): its files under `layers/` and a project list `project.eh3dlist` that names them, with
/// the checksums of what was written and the work zero. Nothing is written when a file would leave the folder or would take the place of one that is there. Returns the project list and
/// the number of files.
pub fn unpack(archive: &Path, dir: &Path) -> Result<(PathBuf, usize), String> {
    let (job, record) = read_archive(archive)?;
    let name = record
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("project")
        .to_string();
    let zero = zero_of(&record);
    // the name is checked before the first file is written
    let mut project = Project::new(&name)?;
    project.zero = zero;
    let list = dir.join(format!("project.{}", crate::project::EXTENSION));
    if list.exists() {
        return Err(format!(
            "{}: already exists; nothing was overwritten",
            list.display()
        ));
    }
    // everything is checked before the first file is written
    for f in &job {
        if !stays_inside(&f.rel) {
            return Err(format!(
                "{}: the file {} would be written outside the folder",
                archive.display(),
                f.rel
            ));
        }
        if let Some(link) = first_link(dir, &f.rel) {
            return Err(format!(
                "{}: is a link; nothing was written through it",
                link.display()
            ));
        }
        let target = dir.join(&f.rel);
        if fs::symlink_metadata(&target).is_ok() {
            return Err(format!(
                "{}: already exists; nothing was overwritten",
                target.display()
            ));
        }
    }
    // an archive with no file yet writes only the list, which must not go through a link either
    if is_link(dir) {
        return Err(format!(
            "{}: is a link; nothing was written through it",
            dir.display()
        ));
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let root = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    for f in &job {
        let target = root.join(&f.rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|e| format!("{}: {e}", target.display()))?;
        out.write_all(&f.bytes)
            .map_err(|e| format!("{}: {e}", target.display()))?;
        project.add_layer(&root, &target)?;
    }
    project.save(&list)?;
    Ok((list, job.len()))
}

/// The extension of the project archive of the suite.
pub const ARCHIVE_EXTENSION: &str = "eh3d";

/// Whether `file` names a project archive (`.eh3d`, any case).
pub fn is_archive(file: &Path) -> bool {
    file.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ARCHIVE_EXTENSION))
}

/// The folder where the files of the archive `archive` are worked on: beside it, with the name of the archive and `_files` (`board.eh3d` -> `board_files`).
pub fn working_folder(archive: &Path) -> PathBuf {
    let stem = archive
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("project");
    archive.with_file_name(format!("{stem}_files"))
}

/// Opens a project archive as the project to work on (`SLCH-026`): the first time its files are unpacked into `working_folder` and the project list there is returned; later the list
/// that is already there is returned as it is, so what was changed in the folder is never written over. Returns the project list, the number of files it holds and whether the
/// archive was unpacked now.
pub fn open(archive: &Path) -> Result<(PathBuf, usize, bool), String> {
    if !is_archive(archive) {
        return Err(format!(
            "{}: a project archive ends in .{ARCHIVE_EXTENSION}",
            archive.display()
        ));
    }
    if !archive.is_file() {
        return Err(format!("{}: not a file", archive.display()));
    }
    let dir = working_folder(archive);
    let list = dir.join(format!("project.{}", crate::project::EXTENSION));
    if list.is_file() {
        let project = Project::load(&list)?;
        return Ok((list, project.layers.len(), false));
    }
    // the state is read before the files, so that a change in between is seen as one
    let state = branch_hash(archive)?;
    let (list, count) = unpack(archive, &dir)?;
    write_mark(&dir, archive, &state)?;
    Ok((list, count, true))
}

/// The file in the working folder that says which archive it belongs to and from which state of its job it was written.
pub const MARK_FILE: &str = ".eh3d-archive.json";

/// The project list of the working folder of `archive`.
pub fn working_list(archive: &Path) -> PathBuf {
    working_folder(archive).join(format!("project.{}", project::EXTENSION))
}

/// The mark of the job of an archive: the content hash of its branch `manufacturing/`, or nothing when it has none yet.
fn branch_hash(archive: &Path) -> Result<String, String> {
    let listing = appbranch::list(archive).map_err(failed)?;
    Ok(listing
        .rows
        .into_iter()
        .find(|r| r.id == SOURCE_BRANCH)
        .map(|r| r.hash)
        .unwrap_or_default())
}

/// The files of the job of `archive` and its record. An archive without the branch `manufacturing/` (a project that another program made) has no file and the name of the project.
fn read_archive(archive: &Path) -> Result<(Vec<suite::JobFile>, Value), String> {
    let listing = appbranch::list(archive).map_err(failed)?;
    if !listing.rows.iter().any(|r| r.id == SOURCE_BRANCH) {
        return Ok((Vec::new(), json!({ "name": listing.name })));
    }
    let job = suite::read_job(archive, &[])?;
    let mut open = appbranch::open_project(archive).map_err(failed)?;
    let record: Value = serde_json::from_slice(
        &open
            .read_entry(SOURCE_BRANCH, "project.json")
            .map_err(failed)?,
    )
    .map_err(|e| format!("{}: project.json is not a record: {e}", archive.display()))?;
    Ok((job, record))
}

fn zero_of(record: &Value) -> (f64, f64) {
    let coordinate = |key: &str| {
        record
            .pointer(&format!("/zero/{key}"))
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    };
    (coordinate("x"), coordinate("y"))
}

fn write_mark(dir: &Path, archive: &Path, state: &str) -> Result<(), String> {
    let name = archive
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file = dir.join(MARK_FILE);
    if is_link(&file) {
        return Err(format!(
            "{}: is a link; nothing was written through it",
            file.display()
        ));
    }
    let text = json!({"archive": name, "job": state}).to_string() + "\n";
    project::write_atomic(&file, &text).map_err(|e| format!("{}: {e}", file.display()))
}

/// The mark of a working folder: the name of its archive and the state of the job it was written from. `None` when there is no mark or it cannot be understood.
fn read_mark(dir: &Path) -> Option<(String, String)> {
    let text = crate::limit::read_text_limited(&dir.join(MARK_FILE), 4096).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    Some((
        v.get("archive")?.as_str()?.to_string(),
        v.get("job")?.as_str()?.to_string(),
    ))
}

/// The archive whose working folder holds the project list `list`, when it is one: the mark of the folder names it and it is there beside the folder.
pub fn archive_of(list: &Path) -> Option<PathBuf> {
    let dir = list.parent()?;
    let (name, _) = read_mark(dir)?;
    // the mark names a file beside the folder, never a path
    if !stays_inside(&name) || name.contains('/') {
        return None;
    }
    let archive = dir.parent()?.join(name);
    (archive.is_file()
        && is_archive(&archive)
        && working_folder(&archive).file_name() == dir.file_name())
    .then_some(archive)
}

/// Writes a new archive with an empty job, called `name`, with its working folder. Nothing is overwritten: the archive and the project list of the folder must not be there. Returns the
/// project list of the folder.
pub fn create(archive: &Path, name: &str) -> Result<PathBuf, String> {
    if !is_archive(archive) {
        return Err(format!(
            "{}: a project archive ends in .{ARCHIVE_EXTENSION}",
            archive.display()
        ));
    }
    let project = Project::new(name)?;
    let list = working_list(archive);
    for there in [archive, list.as_path()] {
        if fs::symlink_metadata(there).is_ok() {
            return Err(format!(
                "{}: already exists; nothing was overwritten",
                there.display()
            ));
        }
    }
    let record = serde_json::to_vec_pretty(
        &json!({"name": project.name, "layers": [], "zero": {"x": 0.0, "y": 0.0}}),
    )
    .map_err(failed)?;
    let identity = Identity {
        name: Some(project.name.clone()),
        id: None,
    };
    KIT.update(archive, &identity, |_, copy| {
        copy.put("project.json", record)
    })
    .map_err(failed)?;
    let (list, _, _) = open(archive)?;
    Ok(list)
}

/// What an archive holds, as a person is told it.
#[derive(Debug, Clone, PartialEq)]
pub struct Contents {
    pub name: String,
    /// Each file of the job: its name in the job and its kind.
    pub files: Vec<(String, String)>,
    pub zero: (f64, f64),
}

/// Reads an archive without writing anything: every file of its job is read, so a damaged one is told.
pub fn check(archive: &Path) -> Result<Contents, String> {
    if !is_archive(archive) {
        return Err(format!(
            "{}: a project archive ends in .{ARCHIVE_EXTENSION}",
            archive.display()
        ));
    }
    if !archive.is_file() {
        return Err(format!("{}: not a file", archive.display()));
    }
    let (job, record) = read_archive(archive)?;
    Ok(Contents {
        name: record
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("project")
            .to_string(),
        files: job.into_iter().map(|f| (f.rel, f.kind)).collect(),
        zero: zero_of(&record),
    })
}

/// How the working folder of an archive stands against the archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sync {
    /// The job in the archive is not the one the folder was written from: another program saved it, or the folder says nothing of where it comes from.
    pub archive_changed: bool,
    /// The folder holds something else than the job of the archive (files, name or work zero).
    pub unsaved: bool,
}

/// Compares the working folder of `archive` with the archive. The archive must have been opened (its folder holds a project list).
pub fn status(archive: &Path) -> Result<Sync, String> {
    let list = working_list(archive);
    let dir = working_folder(archive);
    let project = Project::load(&list)?;
    let archive_changed = read_mark(&dir).map(|m| m.1) != Some(branch_hash(archive)?);
    let (job, record) = read_archive(archive)?;
    let hex = |bytes: &[u8]| -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let there: BTreeMap<String, String> =
        job.iter().map(|f| (f.rel.clone(), hex(&f.bytes))).collect();
    let here: BTreeMap<String, String> = project
        .layers
        .iter()
        .map(|l| {
            (
                inside(&l.path),
                project::sha256_hex(&dir.join(&l.path)).unwrap_or_default(),
            )
        })
        .collect();
    let name_differs = record
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|n| n.trim() != project.name);
    Ok(Sync {
        archive_changed,
        unsaved: there != here || name_differs || zero_of(&record) != project.zero,
    })
}

/// Why something with an archive project was not done. Nothing was written in the archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The job in the archive is not the one the folder comes from.
    ArchiveChanged(PathBuf),
    /// Files of the folder are changed, missing or without a checksum.
    Files(Vec<String>),
    /// Anything else, in the words of the library.
    Other(String),
}

impl Problem {
    /// The sentence, in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Problem::ArchiveChanged(archive) => fill(
                Msg::ArchiveChanged.tr(lang),
                &[&archive.display().to_string()],
            ),
            Problem::Files(files) => fill(Msg::FilesChanged.tr(lang), &[&files.join("; ")]),
            Problem::Other(why) => why.clone(),
        }
    }
}

impl From<String> for Problem {
    fn from(why: String) -> Problem {
        Problem::Other(why)
    }
}

/// What a person allows a save to do besides writing what has not changed by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Allow {
    /// Files of the folder that changed since they were added are recorded again, with their new checksums.
    pub changed_files: bool,
    /// The job of the archive is replaced also when another program changed it since the folder was written.
    pub replace_job: bool,
}

/// What a save wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub files: usize,
    /// What a person should be told (a signature that no longer holds, for example).
    pub notes: Vec<String>,
}

/// Writes the files of the working folder of `archive` into the branch `manufacturing/` of the archive. Every other branch stays as it is, and what the archive says of a file (its kind,
/// its name) is kept. Refused, with nothing written, when another program changed the job since, or when a file is missing or changed and `allow` does not say otherwise.
pub fn save(archive: &Path, allow: Allow) -> Result<Saved, Problem> {
    let list = working_list(archive);
    if !list.is_file() {
        return Err(Problem::Other(format!(
            "{}: the project has not been opened yet",
            archive.display()
        )));
    }
    project::with_lock(&list, || save_locked(archive, &list, allow))?
}

fn save_locked(archive: &Path, list: &Path, allow: Allow) -> Result<Saved, Problem> {
    let dir = working_folder(archive);
    let mut project = Project::load(list)?;
    let known = read_mark(&dir).map(|m| m.1);
    if !allow.replace_job && known != Some(branch_hash(archive)?) {
        return Err(Problem::ArchiveChanged(archive.to_path_buf()));
    }
    if project.layers.len() > MAX_FILES {
        return Err(Problem::Other(format!(
            "{}: {} files, more than the {MAX_FILES} a project holds",
            list.display(),
            project.layers.len()
        )));
    }
    let mut refused = Vec::new();
    for l in &mut project.layers {
        let file = dir.join(&l.path);
        if !file.is_file() {
            refused.push(format!("{}: the file is missing", l.path));
            continue;
        }
        let now = project::sha256_hex(&file)?;
        if now != l.sha256 {
            if allow.changed_files {
                l.sha256 = now;
            } else {
                refused.push(format!(
                    "{}: the file has changed since it was added",
                    l.path
                ));
            }
        }
    }
    if !refused.is_empty() {
        return Err(Problem::Files(refused));
    }
    let (_, record) = read_archive(archive)?;
    let old: Map<String, Value> = record
        .get("layers")
        .and_then(Value::as_array)
        .map(|layers| {
            layers
                .iter()
                .filter_map(|l| Some((l.get("path")?.as_str()?.to_string(), l.clone())))
                .collect()
        })
        .unwrap_or_default();
    let (records, files) = collect(&project, &dir, &old)?;
    let mut new = record.as_object().cloned().unwrap_or_default();
    new.insert("name".into(), Value::from(project.name.clone()));
    new.insert("layers".into(), Value::from(records));
    new.insert(
        "zero".into(),
        json!({"x": project.zero.0, "y": project.zero.1}),
    );
    let bytes = serde_json::to_vec_pretty(&new).map_err(failed)?;
    let count = project.layers.len();
    let (_, notices) = KIT
        .update(archive, &Identity::default(), |_, copy| {
            let gone: Vec<String> = copy
                .files()
                .keys()
                .filter(|n| n.starts_with("layers/") && !files.iter().any(|(r, _)| r == *n))
                .cloned()
                .collect();
            for name in &gone {
                copy.remove(name);
            }
            copy.put("project.json", bytes)?;
            for (rel, content) in files {
                copy.put(&rel, content)?;
            }
            Ok(())
        })
        .map_err(failed)?;
    project.save(list)?;
    write_mark(&dir, archive, &branch_hash(archive)?)?;
    Ok(Saved {
        files: count,
        notes: notices.iter().map(ToString::to_string).collect(),
    })
}

/// Opens the folder of `archive` for a change of its list: unpacked when needed, with the job it comes from unchanged and every file as it was added.
fn ready_to_change(archive: &Path) -> Result<(PathBuf, PathBuf), Problem> {
    let (list, _, _) = open(archive)?;
    let dir = working_folder(archive);
    if read_mark(&dir).map(|m| m.1) != Some(branch_hash(archive)?) {
        return Err(Problem::ArchiveChanged(archive.to_path_buf()));
    }
    let project = Project::load(&list)?;
    let mut problems = project.verify(&dir);
    problems.extend(
        project
            .unchecked()
            .into_iter()
            .map(|p| format!("{p}: no checksum")),
    );
    if problems.is_empty() {
        Ok((list, dir))
    } else {
        Err(Problem::Files(problems))
    }
}

/// Copies a file from outside the working folder into its `layers/` (never over another file). Returns where it is and whether it was made now.
fn bring_in(dir: &Path, file: &Path) -> Result<(PathBuf, bool), String> {
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{}: the file has no usable name", file.display()))?;
    let rel = inside(&name);
    if !stays_inside(&rel) {
        return Err(format!("{}: the file has no usable name", file.display()));
    }
    if let Some(link) = first_link(dir, &rel) {
        return Err(format!(
            "{}: is a link; nothing was written through it",
            link.display()
        ));
    }
    let bytes = appbranch::read_bounded(file, suite::MAX_JOB_BYTES as u64).map_err(failed)?;
    let target = dir.join(&rel);
    if target.exists() {
        return if fs::read(&target).is_ok_and(|there| there == bytes) {
            Ok((target, false))
        } else {
            Err(format!(
                "{}: already exists; nothing was overwritten",
                target.display()
            ))
        };
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .and_then(|mut out| out.write_all(&bytes))
        .map_err(|e| format!("{}: {e}", target.display()))?;
    Ok((target, true))
}

/// Adds `file` to the archive project and saves it. A file that is not under the working folder is copied into its `layers/` first. When the archive cannot be written, the list is
/// left as it was. Returns the number of files of the project.
pub fn add_file(archive: &Path, file: &Path) -> Result<Saved, Problem> {
    let (list, dir) = ready_to_change(archive)?;
    let file = file
        .canonicalize()
        .map_err(|e| format!("{}: {e}", file.display()))?;
    let root = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let (target, made) = if file.starts_with(&root) {
        (file, false)
    } else {
        bring_in(&root, &file)?
    };
    let rel = target
        .strip_prefix(&root)
        .map(|r| {
            r.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default();
    let done = project::add_layer_to_file(&list, &target)
        .map_err(Problem::from)
        .and_then(|_| {
            save(archive, Allow::default()).inspect_err(|_| {
                let _ = project::remove_layer_from_file(&list, &rel);
            })
        });
    if done.is_err() && made {
        let _ = fs::remove_file(&target);
    }
    done
}

/// Takes `layer` (as the list writes it, with or without `layers/`) out of the archive project and saves it; the file in the working folder is not touched.
pub fn remove_file(archive: &Path, layer: &str) -> Result<Saved, Problem> {
    let (list, _) = ready_to_change(archive)?;
    let mut project = Project::load(&list)?;
    let name = if project.layers.iter().any(|l| l.path == layer) {
        layer.to_string()
    } else {
        inside(layer)
    };
    let before = project.clone();
    project.remove_layer(&name)?;
    project.save(&list)?;
    save(archive, Allow::default()).inspect_err(|_| {
        let _ = before.save(&list);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::kind_of_path;

    #[test]
    fn the_names_that_leave_the_folder_are_refused() {
        assert!(stays_inside("layers/top.gtl"));
        assert!(stays_inside("layers/sub/top.gtl"));
        for bad in ["", "../x", "layers/../../x", "/abs", "layers\\x", "C:/x"] {
            assert!(!stays_inside(bad), "{bad}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_working_folder_is_found_and_a_plain_folder_is_not() {
        use std::os::unix::fs::symlink;
        let base = std::env::temp_dir().join(format!("slch_links_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        let other = base.join("other");
        fs::create_dir_all(real.join("layers")).unwrap();
        fs::create_dir_all(&other).unwrap();
        assert_eq!(first_link(&real, "layers/top.gtl"), None);
        // the folder of the files is itself a link to another folder
        let linked = base.join("board_files");
        symlink(&other, &linked).unwrap();
        assert_eq!(first_link(&linked, "layers/top.gtl"), Some(linked.clone()));
        // a link inside it: the `layers` folder points away, and a dangling link for a file counts as well
        symlink(&other, real.join("layers2")).unwrap();
        assert_eq!(
            first_link(&real, "layers2/top.gtl"),
            Some(real.join("layers2"))
        );
        symlink(base.join("nowhere"), real.join("layers").join("gone.gtl")).unwrap();
        assert_eq!(
            first_link(&real, "layers/gone.gtl"),
            Some(real.join("layers").join("gone.gtl"))
        );
        assert!(!is_link(&real));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_kind_of_a_file_in_the_job_comes_from_its_extension() {
        let kind = |name: &str| job_kind(Path::new(name), kind_of_path(Path::new(name)));
        assert_eq!(kind("a.gtl"), "copper");
        assert_eq!(kind("a.gbs"), "solder_mask");
        assert_eq!(kind("a.gto"), "silkscreen");
        assert_eq!(kind("a.gtp"), "paste");
        assert_eq!(kind("a.gko"), "outline");
        assert_eq!(kind("a.drl"), "drill");
        assert_eq!(kind("a.txt"), "other");
        assert_eq!(kind("a.gbr"), "other");
    }
}
