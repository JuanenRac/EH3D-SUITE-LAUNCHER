// =============================================================================
// EH3D-SUITE-LAUNCHER - src/archive.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A project as one archive that holds its files (`SLCH-026`): the project list (`.eh3dlist`) packed into a `.eh3d` project of the suite, with the files of the job in its branch
//! `manufacturing/` (`project.json` and the files under `layers/`, as the manufacturing programs read them), and unpacked again into a folder with a new project list. Only the branch
//! `manufacturing/` is written; nothing in a project is run. A list whose files are missing or have changed since they were added is not packed, and a file in an archive that would be
//! written outside the folder, or over a file that is there, stops the unpacking with nothing written.

use crate::project::{Kind, Project};
use eh3d_project::appbranch::{self, Identity};
use eh3d_project::manufacturing::{self as suite, SOURCE_BRANCH};
use serde_json::{json, Value};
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

/// The name of a layer inside the job: under `layers/`, with `/` for a separator.
fn inside(rel: &str) -> String {
    format!("layers/{rel}")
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
        KIT.check_name(&rel).map_err(failed)?;
        records.push(json!({
            "path": rel,
            "kind": job_kind(Path::new(&l.path), l.kind),
            "name": l.path.rsplit('/').next().unwrap_or(&l.path),
            "sha256": l.sha256,
        }));
        files.push((rel, bytes));
    }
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
    let job = suite::read_job(archive, &[])?;
    let mut open = appbranch::open_project(archive).map_err(failed)?;
    let record: Value = serde_json::from_slice(
        &open
            .read_entry(SOURCE_BRANCH, "project.json")
            .map_err(failed)?,
    )
    .map_err(|e| format!("{}: project.json is not a record: {e}", archive.display()))?;
    let name = record
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("project")
        .to_string();
    let coordinate = |key: &str| {
        record
            .pointer(&format!("/zero/{key}"))
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    };
    let zero = (coordinate("x"), coordinate("y"));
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
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let root = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut project = Project::new(&name)?;
    project.zero = zero;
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
    let (list, count) = unpack(archive, &dir)?;
    Ok((list, count, true))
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
