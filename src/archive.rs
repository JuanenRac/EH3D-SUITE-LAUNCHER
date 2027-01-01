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
//!
//! `manufacturing/project.json` is the one of the `.eh3dproj` 1.0.0 package (EH3D-SPEC, branch `manufacturing`). The shorter object that 0.1.4 wrote (`name`, `layers`, `zero`, with a
//! program record `manufacturing.json`) is still read, and is turned into the full one by the next save. Members and files this program does not know are kept.

use crate::lang::{fill, Lang, Msg};
use crate::project::{self, Kind, Project};
use eh3d_project::appbranch::{self, Identity};
use eh3d_project::manufacturing::{self as suite, SOURCE_BRANCH};
use eh3d_project::{BranchUpdate, SaveOptions, Writer};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The program record that 0.1.4 put beside `project.json`; the format of the job has none, so it is only read.
const OLD_RECORD: &str = "manufacturing.json";

/// The branch of this program inside the project: the job, as the other programs read it. It is read with this; it is written by `write_job`, which adds no program record.
const KIT: appbranch::BranchKit<'static> =
    suite::kit(SOURCE_BRANCH, OLD_RECORD, env!("CARGO_PKG_VERSION"));

/// The version of the job format this program writes.
const JOB_FORMAT_VERSION: &str = "1.0.0";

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
    let mut record = job_record(
        None,
        &project.name,
        project.zero,
        records,
        SystemTime::now(),
    )?;
    set_modified(&mut record, SystemTime::now());
    let record = record_bytes(&record)?;
    let identity = new_identity(&project.name)?;
    let notices = write_job(out, &identity, |branch| {
        branch.insert("project.json".to_string(), record);
        branch.extend(files);
    })?;
    Ok((project.layers.len(), notices))
}

/// The identity of a project that is being created: its name and a UUID of version 7.
fn new_identity(name: &str) -> Result<Identity, String> {
    Ok(Identity {
        name: Some(name.to_string()),
        id: Some(uuid7(SystemTime::now())?),
    })
}

/// A UUID of version 7 (RFC 9562), lower-case and hyphenated.
fn uuid7(now: SystemTime) -> Result<String, String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|_| "the system gave no random bytes".to_string())?;
    let millis = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis()) as u64;
    b[..6].copy_from_slice(&millis.to_be_bytes()[2..]);
    b[6] = (b[6] & 0x0f) | 0x70;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

fn is_uuid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// The days from 1970-01-01 to a date of the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `time` as an RFC 3339 text in UTC, to the second.
fn rfc3339(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// The moment an RFC 3339 text names, as seconds since 1970 and nanoseconds; `None` when the text is not one.
fn parse_rfc3339(text: &str) -> Option<(i64, u32)> {
    let b = text.as_bytes();
    if !text.is_ascii() || b.len() < 20 {
        return None;
    }
    let number = |from: usize, to: usize| -> Option<i64> {
        let part = &text[from..to];
        part.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| part.parse().ok())?
    };
    if b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    if b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + i64::from(leap),
        _ => return None,
    };
    if day < 1 || day > last || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let mut at = 19;
    let mut nanos = 0u32;
    if b[at] == b'.' {
        at += 1;
        let start = at;
        let mut scale = 100_000_000u32;
        while at < b.len() && b[at].is_ascii_digit() {
            nanos += u32::from(b[at] - b'0') * scale;
            scale /= 10;
            at += 1;
        }
        if at == start {
            return None;
        }
    }
    let offset = match b.get(at)? {
        b'Z' | b'z' if at + 1 == b.len() => 0,
        sign @ (b'+' | b'-') if at + 6 == b.len() && b[at + 3] == b':' => {
            let (h, m) = (number(at + 1, at + 3)?, number(at + 4, at + 6)?);
            if h > 23 || m > 59 {
                return None;
            }
            (h * 3600 + m * 60) * if *sign == b'+' { 1 } else { -1 }
        }
        _ => return None,
    };
    let secs = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    Some((secs - offset, nanos))
}

/// The major of the format version a job declares, when it declares one that can be read.
fn job_major(record: &Value) -> Option<u64> {
    let text = record.get("format_version")?.as_str()?;
    text.split('.').next()?.parse().ok()
}

/// `manufacturing/project.json` for a job with this name, work zero and layers, starting from what the archive says (`old`): everything else it holds is kept, and what it
/// lacks or holds in a form nothing can read (no version, no identifier, no time) is filled in. `modified` is kept when it can be; `set_modified` moves it.
fn job_record(
    old: Option<&Value>,
    name: &str,
    zero: (f64, f64),
    layers: Vec<Value>,
    now: SystemTime,
) -> Result<Map<String, Value>, String> {
    let mut record = old.and_then(Value::as_object).cloned().unwrap_or_default();
    // the member of the short form
    record.remove("zero");
    if !record
        .get("format_version")
        .and_then(Value::as_str)
        .is_some_and(|v| {
            let parts: Vec<&str> = v.split('.').collect();
            parts.len() == 3 && parts[0] == "1" && parts.iter().all(|p| p.parse::<u64>().is_ok())
        })
    {
        record.insert("format_version".into(), JOB_FORMAT_VERSION.into());
    }
    if !record
        .get("id")
        .and_then(Value::as_str)
        .is_some_and(is_uuid)
    {
        record.insert("id".into(), uuid7(now)?.into());
    }
    let time = |record: &Map<String, Value>, key: &str| {
        record
            .get(key)
            .and_then(Value::as_str)
            .and_then(parse_rfc3339)
    };
    let created = match time(&record, "created") {
        Some(t) => t,
        None => {
            record.insert("created".into(), rfc3339(now).into());
            parse_rfc3339(&rfc3339(now)).unwrap_or_default()
        }
    };
    if time(&record, "modified").is_none_or(|m| m < created) {
        record.remove("modified");
    }
    record
        .entry("units")
        .or_insert_with(|| "millimetres".into());
    let mut point = record.get("zero_piece").and_then(Value::as_object).cloned();
    // a work zero that was never set stays unset: the list writes the origin for it
    if point.is_some() || zero != (0.0, 0.0) {
        let point = point.get_or_insert_with(Map::new);
        point.insert("x".into(), zero.0.into());
        point.insert("y".into(), zero.1.into());
        point.entry("z").or_insert_with(|| 0.0.into());
    }
    record.insert(
        "zero_piece".into(),
        point.map_or(Value::Null, Value::Object),
    );
    record.insert("name".into(), name.into());
    record.insert("layers".into(), layers.into());
    for list in ["tools", "toolpaths", "fiducials"] {
        record.entry(list).or_insert_with(|| json!([]));
    }
    record.entry("notes").or_insert(Value::Null);
    Ok(record)
}

/// Says that the job changed `now`; `modified` is never before `created`.
fn set_modified(record: &mut Map<String, Value>, now: SystemTime) {
    let now = rfc3339(now);
    let created = record.get("created").and_then(Value::as_str);
    let later = match created {
        Some(c) if parse_rfc3339(c) > parse_rfc3339(&now) => c.to_string(),
        _ => now,
    };
    record.insert("modified".into(), later.into());
}

fn record_bytes(record: &Map<String, Value>) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(record).map_err(failed)
}

/// Writes the branch `manufacturing/` of the project at `path` (made with `identity` when it is not there): `change` gets the files it holds and leaves the ones it has to hold.
/// Unlike `BranchKit::update` it adds no program record; the one of 0.1.4 is taken out. Everything else of the branch record and of the project stays. Returns what a person should
/// be told.
fn write_job(
    path: &Path,
    identity: &Identity,
    change: impl FnOnce(&mut BTreeMap<String, Vec<u8>>),
) -> Result<Vec<String>, String> {
    let mut project = appbranch::open_or_create(path, identity).map_err(failed)?;
    // loading refuses a branch of another format or without a readable record
    let mut files = KIT.load(&mut project).map_err(failed)?.files().clone();
    let empty_record = files
        .get(OLD_RECORD)
        .and_then(|b| serde_json::from_slice::<Value>(b).ok())
        .is_some_and(|v| v == json!({"schema": 1}));
    if empty_record {
        files.remove(OLD_RECORD);
    }
    let had: Vec<String> = files.keys().cloned().collect();
    change(&mut files);
    let record = project.branch(SOURCE_BRANCH).and_then(|b| b.record.clone());
    let mut notices = Vec::new();
    if project.record().signature.is_some() {
        notices.push(appbranch::Notice::ProjectSignatureRemoved.to_string());
    }
    let mut update = BranchUpdate::new(SOURCE_BRANCH, suite::FORMAT, env!("CARGO_PKG_VERSION"));
    if let Some(record) = record {
        if record.signature.is_some() {
            notices.push(appbranch::Notice::BranchSignatureRemoved.to_string());
        }
        update.extra = record.extra;
        update.depends = record.depends;
        // a reference that lost its last file goes, as the branch of another program
        update.depends.retain_mut(|dep| {
            let used = !dep.uses.is_empty();
            dep.uses
                .retain(|u| files.contains_key(u) || !had.contains(u));
            !(used && dep.uses.is_empty()) && project.branch(&dep.branch).is_some()
        });
    }
    update.entries = files;
    project
        .save_branch(
            &Writer::for_app(SOURCE_BRANCH),
            update,
            &SaveOptions::default(),
        )
        .map_err(failed)?;
    Ok(notices)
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
        // 0.1.4 wrote a checksum here; the integrity record of the project is the one that holds them
        record.remove("sha256");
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
    let zero = zero_of(&record).map_err(|e| format!("{}: {e}", archive.display()))?;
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
    let files: Vec<(&str, &[u8])> = job
        .iter()
        .map(|f| (f.rel.as_str(), f.bytes.as_slice()))
        .collect();
    if fs::symlink_metadata(dir).is_err() {
        write_new_folder(dir, &files, &mut project)?;
    } else {
        let root = dir
            .canonicalize()
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        write_files(&root, &files, &mut project, &list)?;
    }
    Ok((list, job.len()))
}

/// Writes a folder that is not there yet under another name beside it and gives it its name at the end: a run that is cut (the power, a killed process) leaves no half
/// written folder that would stop the next try.
fn write_new_folder(
    dir: &Path,
    files: &[(&str, &[u8])],
    project: &mut Project,
) -> Result<(), String> {
    let at = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| at(parent, e))?;
    }
    let mut number = 0;
    let part = loop {
        let mut name = dir.as_os_str().to_owned();
        name.push(format!(".part-{}-{number}", std::process::id()));
        let part = PathBuf::from(name);
        match fs::create_dir(&part) {
            Ok(()) => break part,
            // left by an earlier run: another name, it is not touched
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(e) => return Err(at(&part, e)),
        }
    };
    let written = part
        .canonicalize()
        .map_err(|e| at(&part, e))
        .and_then(|root| {
            let list = root.join(format!("project.{}", crate::project::EXTENSION));
            write_files(&root, files, project, &list)
        })
        .and_then(|()| fs::rename(&part, dir).map_err(|e| at(dir, e)));
    if written.is_err() {
        // only what this call made is in it
        let _ = fs::remove_dir_all(&part);
    }
    written
}

/// Writes the files below `root` and then the project list. When one of them fails, the files this call made are removed again, so that the same unpacking can be
/// repeated. Nothing that was there before is touched: every file is only ever made new.
fn write_files(
    root: &Path,
    files: &[(&str, &[u8])],
    project: &mut Project,
    list: &Path,
) -> Result<(), String> {
    let mut made = Vec::new();
    let mut write = || -> Result<(), String> {
        for (rel, bytes) in files {
            let target = root.join(rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            let mut out = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            made.push(target.clone());
            out.write_all(bytes)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            project.add_layer(root, &target)?;
        }
        project.save(list)
    };
    let written = write();
    if written.is_err() {
        for file in &made {
            let _ = fs::remove_file(file);
        }
    }
    written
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

fn zero_of(record: &Value) -> Result<(f64, f64), String> {
    // `zero` is what the short form of 0.1.4 wrote
    let member = if record.get("zero_piece").is_some() {
        "zero_piece"
    } else {
        "zero"
    };
    // the origin only when the record holds no zero: one that cannot be read is never taken for (0, 0), which the next save would write
    let Some(zero) = record.get(member).filter(|v| !v.is_null()) else {
        return Ok((0.0, 0.0));
    };
    let coordinate = |key: &str| {
        zero.get(key)
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(|| "the work zero of the job is not two numbers".to_string())
    };
    Ok((coordinate("x")?, coordinate("y")?))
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
    let now = SystemTime::now();
    let mut record = job_record(None, &project.name, (0.0, 0.0), Vec::new(), now)?;
    set_modified(&mut record, now);
    let record = record_bytes(&record)?;
    write_job(archive, &new_identity(&project.name)?, |branch| {
        branch.insert("project.json".to_string(), record);
    })?;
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
    let zero = zero_of(&record).map_err(|e| format!("{}: {e}", archive.display()))?;
    Ok(Contents {
        name: record
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("project")
            .to_string(),
        files: job.into_iter().map(|f| (f.rel, f.kind)).collect(),
        zero,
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
    let zero = zero_of(&record).map_err(|e| format!("{}: {e}", archive.display()))?;
    Ok(Sync {
        archive_changed,
        unsaved: there != here || name_differs || zero != project.zero,
    })
}

/// Why something with an archive project was not done. Nothing was written in the archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The job in the archive is not the one the folder comes from.
    ArchiveChanged(PathBuf),
    /// Files of the folder are changed, missing or without a checksum.
    Files(Vec<String>),
    /// The job of the archive is of a format of a newer major version, which is not written over.
    NewerJob(PathBuf),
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
            Problem::NewerJob(archive) => {
                fill(Msg::NewerJob.tr(lang), &[&archive.display().to_string()])
            }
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
    if job_major(&record).is_some_and(|major| major > 1) {
        return Err(Problem::NewerJob(archive.to_path_buf()));
    }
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
    let now = SystemTime::now();
    // an archive that has no job yet gives only the name of the project, which is not a job to start from
    let there = record.get("layers").is_some().then_some(&record);
    let mut new = job_record(there, &project.name, project.zero, records, now)?;
    let same_files = {
        let (job, _) = read_archive(archive)?;
        job.len() == files.len()
            && files
                .iter()
                .all(|(rel, bytes)| job.iter().any(|f| f.rel == *rel && f.bytes == *bytes))
    };
    // `modified` moves only when something of the job does: saving what is there changes nothing
    if !same_files
        || !new.contains_key("modified")
        || there.and_then(Value::as_object) != Some(&new)
    {
        set_modified(&mut new, now);
    }
    let bytes = record_bytes(&new)?;
    let count = project.layers.len();
    let notes = write_job(archive, &Identity::default(), |branch| {
        branch.retain(|n, _| !n.starts_with("layers/") || files.iter().any(|(r, _)| r == n));
        branch.insert("project.json".to_string(), bytes);
        branch.extend(files);
    })?;
    project.save(list)?;
    write_mark(&dir, archive, &branch_hash(archive)?)?;
    Ok(Saved {
        files: count,
        notes,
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
    use std::time::Duration;

    #[test]
    fn a_time_is_written_and_read_back_as_rfc_3339() {
        let at = |secs| UNIX_EPOCH + Duration::from_secs(secs);
        for (secs, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_827_696, "2000-02-29T12:34:56Z"),
            (4_102_444_799, "2099-12-31T23:59:59Z"),
        ] {
            assert_eq!(rfc3339(at(secs)), text);
            assert_eq!(parse_rfc3339(text), Some((secs as i64, 0)));
        }
        assert_eq!(
            parse_rfc3339("1970-01-01T01:00:00.5+01:00"),
            Some((0, 500_000_000))
        );
        for bad in [
            "",
            "yesterday",
            "2001-02-29T00:00:00Z",
            "2000-01-01T00:00:00",
            "2000-01-01T24:00:00Z",
            "2000-01-01T00:00:00.Z",
            "2000-01-01T00:00:00+0100",
        ] {
            assert_eq!(parse_rfc3339(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_new_identifier_is_a_uuid_of_version_7() {
        let now = UNIX_EPOCH + Duration::from_millis(0x0123_4567_89ab);
        let id = uuid7(now).unwrap();
        assert!(is_uuid(&id), "{id}");
        assert!(id.starts_with("01234567-89ab-7"), "{id}");
        assert!("89ab".contains(&id[19..20]), "{id}");
        assert_ne!(id, uuid7(now).unwrap());
    }

    #[test]
    fn a_job_record_keeps_what_it_holds_and_fills_what_it_lacks() {
        let now = UNIX_EPOCH + Duration::from_secs(1000);
        let old = json!({"format_version": "1.3.0", "id": "00dc6acf-ac00-4000-8000-000000000002", "created": "2090-01-01T00:00:00Z",
            "modified": "2091-01-01T00:00:00Z", "units": "inches", "zero_piece": {"x": 1.0, "y": 2.0, "z": 3.0},
            "tools": [{"id": "a", "name": "A"}], "notes": "n", "other": 1});
        let mut new = job_record(Some(&old), "N", (4.0, 5.0), Vec::new(), now).unwrap();
        for key in [
            "format_version",
            "id",
            "created",
            "modified",
            "units",
            "tools",
            "notes",
            "other",
        ] {
            assert_eq!(new[key], old[key], "{key}");
        }
        assert_eq!(new["zero_piece"], json!({"x": 4.0, "y": 5.0, "z": 3.0}));
        // the clock is behind the one that made it: `modified` is not put before `created`
        set_modified(&mut new, now);
        assert_eq!(new["modified"], old["created"]);
        let none = job_record(None, "N", (0.0, 0.0), Vec::new(), now).unwrap();
        assert_eq!(none["zero_piece"], Value::Null);
        assert_eq!(none["units"], "millimetres");
        assert_eq!(none["format_version"], "1.0.0");
        assert_eq!(none["created"], "1970-01-01T00:16:40Z");
        assert!(!none.contains_key("modified"));
    }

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
    fn an_unpacking_that_fails_half_way_leaves_no_file_behind() {
        let base = std::env::temp_dir().join(format!("slch_half_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let mut project = Project::new("p").unwrap();
        // the second file needs a folder where the first one is a file
        let files: [(&str, &[u8]); 2] =
            [("layers/a.drl", b"M48\n"), ("layers/a.drl/b.drl", b"M48\n")];
        let list = base.join("project.eh3dlist");
        assert!(write_files(&base, &files, &mut project, &list).is_err());
        assert!(!base.join("layers").join("a.drl").exists());
        assert!(!list.exists());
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
