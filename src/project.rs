// =============================================================================
// EH3D-SUITE-LAUNCHER - src/project.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The project list (`.eh3dlist`; the files that older versions wrote as `.eh3dproj` are still read): a JSON document with the name of the project, the files it uses (each with its kind and its SHA-256) and the work zero.
//! The files stay where they are; the project says which ones and checks that they have not changed.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The version of the format this program writes; an older one is migrated when it is read, a newer one is refused.
pub const SCHEMA_VERSION: u64 = 1;
pub const MAX_NAME: usize = 120;
/// The extension of the files this program writes. `.eh3dproj` is the archive of EH3D-COMMON, a different format.
pub const EXTENSION: &str = "eh3dlist";
const MAX_LAYER_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gerber,
    Drill,
    Hpgl,
    Gcode,
    PickPlace,
    Image,
    Other,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Gerber => "gerber",
            Kind::Drill => "drill",
            Kind::Hpgl => "hpgl",
            Kind::Gcode => "gcode",
            Kind::PickPlace => "pick-place",
            Kind::Image => "image",
            Kind::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Kind {
        [
            Kind::Gerber,
            Kind::Drill,
            Kind::Hpgl,
            Kind::Gcode,
            Kind::PickPlace,
            Kind::Image,
        ]
        .into_iter()
        .find(|k| k.key() == key)
        .unwrap_or(Kind::Other)
    }
}

/// What a file is, from its extension.
pub fn kind_of_path(path: &Path) -> Kind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "gbr" | "gtl" | "gbl" | "gts" | "gbs" | "gto" | "gbo" | "gtp" | "gbp" | "gko" | "gm1"
        | "gml" | "ger" => Kind::Gerber,
        "drl" | "ncd" | "xln" | "exc" => Kind::Drill,
        "plt" | "hpgl" | "hgl" => Kind::Hpgl,
        "nc" | "gcode" | "ngc" | "tap" | "cnc" => Kind::Gcode,
        "pos" | "csv" => Kind::PickPlace,
        "png" | "jpg" | "jpeg" | "pgm" | "bmp" => Kind::Image,
        _ => Kind::Other,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// Relative to the folder of the project file, with `/` as separator.
    pub path: String,
    pub kind: Kind,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub name: String,
    pub layers: Vec<Layer>,
    pub zero: (f64, f64),
}

/// Writes `text` to a temporary file beside `file` and renames it over `file`, so that a cut or a full disk leaves the old file whole. The temporary file has
/// a name of its own for each process and call, is only ever made new and is on the disk before the rename.
pub fn write_atomic(file: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // a list kept as a link to a shared folder is written where the link points and stays a link; a link to a file of another kind is not written through
    let linked;
    let file = if fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        linked = fs::canonicalize(file)?;
        if linked.extension() != file.extension() {
            return Err(std::io::Error::other("is a link to a file of another kind"));
        }
        linked.as_path()
    } else {
        file
    };
    let mut tmp = file.as_os_str().to_owned();
    tmp.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let tmp = std::path::PathBuf::from(tmp);
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let written = out.write_all(text.as_bytes()).and_then(|()| out.sync_all());
    drop(out);
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, file) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub fn sha256_hex(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_LAYER_BYTES {
        return Err(format!(
            "{}: {} bytes is more than the {} bytes a layer may have",
            path.display(),
            meta.len(),
            MAX_LAYER_BYTES
        ));
    }
    // read in blocks of 64 KiB: a layer of many megabytes is never held whole in memory
    let mut file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut block = vec![0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut block)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&block[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Runs `work` while this program holds the lock `file.lock` (a file made with `create_new`, which only one process can do), so that two runs that read a file, change it and write it
/// back do not lose each other's changes. It waits up to five seconds; a lock older than ten seconds belongs to a run that died and is taken over. While `work` runs the lock
/// is renewed, so that a long save is not taken for a dead one, and at the end only the lock that this call made is removed.
pub fn with_lock<T>(file: &Path, work: impl FnOnce() -> T) -> Result<T, String> {
    static LOCKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let token = format!(
        "{}-{}",
        std::process::id(),
        LOCKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let mut name = file.as_os_str().to_owned();
    name.push(".lock");
    let lock = std::path::PathBuf::from(name);
    let mut tries = 0;
    loop {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
        {
            Ok(mut made) => {
                std::io::Write::write_all(&mut made, token.as_bytes())
                    .map_err(|e| format!("{}: {e}", lock.display()))?;
                break;
            }
            // on Windows a lock that another run is removing at that moment answers "access denied" instead of "exists": it is tried again
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::AlreadyExists | std::io::ErrorKind::PermissionDenied
                ) =>
            {
                let stale = fs::metadata(&lock)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_some_and(|age| age.as_secs() > 10);
                if stale {
                    let _ = fs::remove_file(&lock);
                    continue;
                }
                tries += 1;
                if tries > 250 {
                    return Err(format!("{}: another run holds the lock", lock.display()));
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => return Err(format!("{}: {e}", lock.display())),
        }
    }
    let ours = || fs::read_to_string(&lock).is_ok_and(|held| held == token);
    let result = std::thread::scope(|scope| {
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let held = &lock;
        scope.spawn(move || {
            let pause = std::time::Duration::from_secs(2);
            while wait.recv_timeout(pause) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                if ours() {
                    let _ = fs::OpenOptions::new()
                        .write(true)
                        .open(held)
                        .and_then(|f| f.set_modified(std::time::SystemTime::now()));
                }
            }
        });
        let result = work();
        drop(done);
        result
    });
    if ours() {
        let _ = fs::remove_file(&lock);
    }
    Ok(result)
}

/// A layer path as the project writes it: relative, with `/`, no empty part, no `..` part (a file name that merely contains two dots is fine), no drive or stream colon.
fn is_inside_path(path: &str) -> bool {
    !path.contains(':')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != ".." && part != "." && usable_part(part))
}

/// Whether a part of a path is a name every system takes: Windows refuses `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9` and `LPT1` to `LPT9` (with any extension) and a name that ends
/// in a dot or a space.
fn usable_part(part: &str) -> bool {
    if part.ends_with('.') || part.ends_with(' ') {
        return false;
    }
    let stem = part
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    !reserved
}

/// A file that was read and hashed and is ready to be put in a list. Hashing a large file takes longer than the lock of a project list lasts, so it is done before the lock is
/// taken; what is done under the lock is only checked: that the list does not have the file and that the file is still the one that was hashed.
struct Prepared {
    abs: PathBuf,
    layer: Layer,
    stamp: (u64, Option<SystemTime>),
}

/// The size and the time of the last change of a file: what tells, without reading it again, that it is not the one that was hashed.
fn stamp_of(file: &Path) -> Result<(u64, Option<SystemTime>), String> {
    let meta = fs::metadata(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok((meta.len(), meta.modified().ok()))
}

/// Reads and hashes `file`, which must lie under `root`.
fn prepare_layer(root: &Path, file: &Path) -> Result<Prepared, String> {
    let abs = if file.is_absolute() {
        file.to_path_buf()
    } else {
        root.join(file)
    };
    let rel = abs.strip_prefix(root).map_err(|_| {
        format!(
            "{}: the file is not under the folder of the project",
            abs.display()
        )
    })?;
    let rel = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    if rel.split('/').any(|p| p == ".." || p.is_empty()) {
        return Err(format!("{rel}: not a path inside the project"));
    }
    // taken before the file is read: a change while it is being hashed is seen too
    let stamp = stamp_of(&abs)?;
    let sha256 = sha256_hex(&abs)?;
    Ok(Prepared {
        layer: Layer {
            kind: kind_of_path(&abs),
            path: rel,
            sha256,
        },
        abs,
        stamp,
    })
}

fn check_name(name: &str) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("the name of the project is empty".into());
    }
    if n.chars().count() > MAX_NAME {
        return Err(format!(
            "the name of the project has more than {MAX_NAME} characters"
        ));
    }
    if n.chars().any(|c| c.is_control()) {
        return Err("the name of the project has a control character".into());
    }
    Ok(())
}

impl Project {
    pub fn new(name: &str) -> Result<Project, String> {
        check_name(name)?;
        Ok(Project {
            name: name.trim().to_string(),
            layers: Vec::new(),
            zero: (0.0, 0.0),
        })
    }

    /// Adds a file that lies under `root` (the folder of the project file); a file outside of it, or one already added, is an error.
    pub fn add_layer(&mut self, root: &Path, file: &Path) -> Result<(), String> {
        self.insert_prepared(prepare_layer(root, file)?)
    }

    /// Puts in the list a file that was hashed before; one already in it, or one that is not what was hashed any more, is an error.
    fn insert_prepared(&mut self, ready: Prepared) -> Result<(), String> {
        let rel = &ready.layer.path;
        // the same rule as when the list is read: paths that differ only in case are one file on Windows and on macOS, and
        // the second one would be dropped by the next reading
        let key = rel.to_lowercase();
        if let Some(there) = self.layers.iter().find(|l| l.path.to_lowercase() == key) {
            if there.path == *rel {
                return Err(format!("{rel}: already in the project"));
            }
            return Err(format!(
                "{rel}: already in the project as {} (the names differ only in case)",
                there.path
            ));
        }
        if stamp_of(&ready.abs)? != ready.stamp {
            return Err(format!(
                "{rel}: the file changed while it was being added; add it again"
            ));
        }
        self.layers.push(ready.layer);
        Ok(())
    }

    /// Takes a file out of the list (the file itself is not touched); one that is not in the list is an error.
    pub fn remove_layer(&mut self, path: &str) -> Result<(), String> {
        let before = self.layers.len();
        self.layers.retain(|l| l.path != path);
        if self.layers.len() == before {
            return Err(format!("{path}: not in the project"));
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        let layers: Vec<Value> = self
            .layers
            .iter()
            .map(|l| json!({"path": l.path, "kind": l.kind.key(), "sha256": l.sha256}))
            .collect();
        serde_json::to_string_pretty(&json!({"schema_version": SCHEMA_VERSION, "name": self.name, "layers": layers, "zero": {"x": self.zero.0, "y": self.zero.1}})).unwrap_or_default() + "\n"
    }

    pub fn from_json(text: &str) -> Result<Project, String> {
        let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("the project file is not JSON: {e}"))?;
        let schema = v
            .get("schema_version")
            .and_then(|s| s.as_u64())
            .unwrap_or(0);
        if schema > SCHEMA_VERSION {
            return Err(format!(
                "the project file has format {schema}; this program reads up to {SCHEMA_VERSION}"
            ));
        }
        let name = v
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or("the project file has no name")?;
        check_name(name)?;
        let mut layers = Vec::new();
        // a `layers` that is something else than a list is damage, not an empty list: read as empty, the next change would write the file without what it held
        let listed = match v.get("layers") {
            None | Some(Value::Null) => &[][..],
            Some(Value::Array(a)) => a.as_slice(),
            Some(_) => return Err("the layers of the project file are not a list".into()),
        };
        for item in listed {
            if let Some(path) = item.as_str() {
                // format 0: a list of paths without kind or checksum
                if !is_inside_path(path) {
                    return Err(format!(
                        "{path}: a layer must be a relative path inside the project"
                    ));
                }
                layers.push(Layer {
                    path: path.to_string(),
                    kind: kind_of_path(Path::new(path)),
                    sha256: String::new(),
                });
            } else {
                let path = item
                    .get("path")
                    .and_then(|p| p.as_str())
                    .ok_or("a layer has no path")?;
                if !is_inside_path(path) {
                    return Err(format!(
                        "{path}: a layer must be a relative path inside the project"
                    ));
                }
                layers.push(Layer {
                    path: path.to_string(),
                    kind: Kind::from_key(
                        item.get("kind").and_then(|k| k.as_str()).unwrap_or("other"),
                    ),
                    sha256: item
                        .get("sha256")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
        // two layers whose paths differ only in case are one file on Windows and on macOS: the first is kept
        let mut seen: Vec<String> = Vec::new();
        layers.retain(|l: &Layer| {
            let key = l.path.to_lowercase();
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        });
        // no `zero` at all is the origin; one that is written must be two numbers: read as 0, the next change would write that 0 over what the file held
        let zero = match v.get("zero") {
            None | Some(Value::Null) => (0.0, 0.0),
            Some(z) => {
                let num = |key: &str| {
                    z.get(key)
                        .and_then(Value::as_f64)
                        .filter(|n| n.is_finite())
                        .ok_or_else(|| {
                            format!("the work zero of the project file has no number for {key}")
                        })
                };
                (num("x")?, num("y")?)
            }
        };
        Ok(Project {
            name: name.trim().to_string(),
            layers,
            zero,
        })
    }

    pub fn save(&self, file: &Path) -> Result<(), String> {
        // JSON has no word for such a number: it would be written as `null`, which is not read back
        if !(self.zero.0.is_finite() && self.zero.1.is_finite()) {
            return Err(format!(
                "{}: the work zero is not a number; nothing was written",
                file.display()
            ));
        }
        write_atomic(file, &self.to_json()).map_err(|e| format!("{}: {e}", file.display()))
    }

    pub fn load(file: &Path) -> Result<Project, String> {
        let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        if bytes.starts_with(b"PK") {
            return Err(format!(
                "{}: this is an archive of EH3D-COMMON (.eh3dproj), not a project list (.{EXTENSION})",
                file.display()
            ));
        }
        let text = String::from_utf8(bytes).map_err(|_| format!("{}: not text", file.display()))?;
        Project::from_json(&text)
    }

    /// The layers that have no checksum (a list of format 0, or an entry written without one): `verify` can only look for their files, not tell if they changed.
    pub fn unchecked(&self) -> Vec<&str> {
        self.layers
            .iter()
            .filter(|l| l.sha256.is_empty())
            .map(|l| l.path.as_str())
            .collect()
    }

    /// Checks every layer against the disk: a missing file or a changed checksum is one message. A layer of format 0 has no checksum and is only looked for.
    pub fn verify(&self, root: &Path) -> Vec<String> {
        let mut problems = Vec::new();
        for l in &self.layers {
            let file = root.join(&l.path);
            if !file.is_file() {
                problems.push(format!("{}: the file is missing", l.path));
            } else if !l.sha256.is_empty() {
                match sha256_hex(&file) {
                    Ok(h) if h == l.sha256 => {}
                    Ok(_) => problems.push(format!(
                        "{}: the file has changed since it was added",
                        l.path
                    )),
                    Err(e) => problems.push(e),
                }
            }
        }
        problems
    }
}

/// Writes an empty project list `file` called `name`. The file must end in `.eh3dlist` and must not exist: nothing is overwritten.
pub fn create_file(file: &str, name: &str) -> Result<(), String> {
    if Path::new(file).extension().and_then(|e| e.to_str()) != Some(EXTENSION) {
        return Err(format!(
            "{file}: a project list ends in .{EXTENSION} (.eh3dproj is the archive of EH3D-COMMON)"
        ));
    }
    if Path::new(file).exists() {
        return Err(format!("{file}: already exists; nothing was overwritten"));
    }
    Project::new(name)?.save(Path::new(file))
}

/// Adds `layer` to the project list `file` (kind and SHA-256 are recorded) and says how many files the project has now. The file must lie under the folder of the project.
/// The file is hashed first; reading the list, adding and writing happen under a lock: two runs at the same time do not lose a layer.
pub fn add_layer_to_file(file: &Path, layer: &Path) -> Result<usize, String> {
    let root = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    let layer_abs = layer
        .canonicalize()
        .map_err(|e| format!("{}: {e}", layer.display()))?;
    let ready = prepare_layer(&root, &layer_abs)?;
    with_lock(file, || {
        let mut p = Project::load(file)?;
        p.insert_prepared(ready)?;
        p.save(file)?;
        Ok::<usize, String>(p.layers.len())
    })?
}

/// Takes the layer `layer` (as the project writes it) out of the project list `file` and says how many files are left; under the same lock as `add_layer_to_file`.
pub fn remove_layer_from_file(file: &Path, layer: &str) -> Result<usize, String> {
    with_lock(file, || {
        let mut p = Project::load(file)?;
        p.remove_layer(layer)?;
        p.save(file)?;
        Ok::<usize, String>(p.layers.len())
    })?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_whose_path_differs_only_in_case_is_not_added() {
        let dir = std::env::temp_dir().join(format!("eh3d-launcher-case-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("top.gtl"), "one").unwrap();
        // on Windows and macOS this is the same file; elsewhere it is a second one
        fs::write(dir.join("TOP.gtl"), "two").unwrap();
        let mut p = Project::new("P").unwrap();
        p.add_layer(&dir, &dir.join("top.gtl")).unwrap();
        let e = p.add_layer(&dir, &dir.join("TOP.gtl")).unwrap_err();
        assert!(e.contains("differ only in case"), "{e}");
        assert_eq!(p.layers.len(), 1);
        assert_eq!(Project::from_json(&p.to_json()).unwrap(), p);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_that_changes_after_it_was_hashed_is_not_added() {
        let dir = std::env::temp_dir().join(format!("eh3d-launcher-stamp-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.gtl");
        fs::write(&file, "one").unwrap();
        let ready = prepare_layer(&dir, &file).unwrap();
        fs::write(&file, "another text").unwrap();
        let mut p = Project::new("P").unwrap();
        let e = p.insert_prepared(ready).unwrap_err();
        assert!(e.contains("changed while it was being added"), "{e}");
        assert!(p.layers.is_empty());
        let ready = prepare_layer(&dir, &file).unwrap();
        p.insert_prepared(ready).unwrap();
        assert_eq!(p.layers[0].sha256, sha256_hex(&file).unwrap());
        fs::remove_dir_all(&dir).unwrap();
    }
}
