// =============================================================================
// EH3D-SUITE-LAUNCHER - tests/fabrication.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Local manufacture with no server, by the command line and by the state of the window. The records are the made-up vectors of the specification of EH3D-COMMON. With
//! `EH3D_PROJECT_BIN` (the `eh3d-project` of EH3D-COMMON, set by the CI) the files the launcher writes are compared with the ones that program writes.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use eh3d_project::ed25519::{generate_key_files, generate_locked_key_files};
use eh3d_project::manufacture;
use eh3d_project::{NewProject, OpenOptions, Password, Project, SaveOptions};
use eh3d_suite_launcher::lang::Lang;
use eh3d_suite_launcher::window::{Status, Window};

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-launcher");

/// A folder of this test, removed when it ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("eh3d-fab-test-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_in(data: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .env("EH3D_LAUNCHER_DIR", data)
        .env("LC_ALL", "en")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn said(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn open(path: &Path) -> Project {
    Project::open(path, &OpenOptions::default()).unwrap()
}

fn vector(name: &str, branch: &str) -> (String, BTreeMap<String, Vec<u8>>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../EH3D-COMMON/crates/project/tests/data/spec-1.1")
        .join(format!("{name}.eh3d"));
    let mut project = open(&path);
    let files = manufacture::read_files(&mut project, branch)
        .unwrap()
        .unwrap();
    (project.record().id.clone(), files)
}

/// The project of the owner, with the branches of assembly, test and product.
fn owner(dir: &Scratch) -> PathBuf {
    let (id, _) = vector("return-package", "production");
    let path = dir.join("owner.eh3d");
    let mut project = Project::create(
        &path,
        NewProject {
            id,
            name: "Synthetic test project".into(),
            units: "millimetres".into(),
            created: None,
        },
        &OpenOptions::default(),
        &eh3d_container::AtomicOptions::default(),
    )
    .unwrap();
    for (name, branch) in [
        ("assembly", "assembly"),
        ("test-plan", "test"),
        ("product", "product"),
    ] {
        let (_, files) = vector(name, branch);
        project =
            manufacture::write_files(project, branch, files, "0.0.1", &SaveOptions::default())
                .unwrap();
    }
    path
}

/// What a factory sends back: the lot written into the package it got, exported with the profile `return`.
fn returned(dir: &Scratch, source: &Path, key: &Path) -> PathBuf {
    let data = dir.join("data");
    let package = dir.join("ems.eh3d");
    let done = run_in(
        &data,
        &[
            "fabrication",
            "export",
            &text(source),
            &text(&package),
            "--profile",
            "ems",
            "--key",
            &text(key),
            "--yes",
        ],
        "",
    );
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    let (_, lots) = vector("return-package", "production");
    manufacture::write_files(
        open(&package),
        "production",
        lots,
        "0.0.1",
        &SaveOptions::default(),
    )
    .unwrap();
    let back = dir.join("return.eh3d");
    let done = run_in(
        &data,
        &[
            "fabrication",
            "export",
            &text(&package),
            &text(&back),
            "--profile",
            "return",
            "--key",
            &text(key),
            "--yes",
        ],
        "",
    );
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    back
}

#[test]
fn the_command_line_lists_exports_signs_and_imports() {
    let dir = Scratch::new("cli");
    let data = dir.join("data");
    let source = owner(&dir);
    let key = dir.join("owner.key");
    let pair = generate_key_files(&key).unwrap();
    let run = |args: &[&str]| run_in(&data, args, "");
    let from = text(&source);

    let listed = run(&["fabrication", "list", &from]);
    assert_eq!(listed.status.code(), Some(0), "{}", said(&listed));
    for branch in ["assembly", "test", "product"] {
        assert!(said(&listed).contains(branch), "{}", said(&listed));
    }
    let profiles = run(&["fabrication", "profiles"]);
    assert_eq!(profiles.status.code(), Some(0));
    assert!(said(&profiles).contains("pcb-fab"));

    // the list is shown first and nothing is written; a package is always signed
    let out = dir.join("out.eh3d");
    let to = text(&out);
    let mut args = vec!["fabrication", "export", &from, &to, "--profile", "ems"];
    let asked = run(&args);
    assert_eq!(asked.status.code(), Some(1), "{}", said(&asked));
    assert!(
        said(&asked).contains("files that leave"),
        "{}",
        said(&asked)
    );
    args.push("--yes");
    assert_eq!(run(&args).status.code(), Some(1));
    assert!(!out.exists());
    let key_text = text(&key);
    args.extend(["--key", key_text.as_str()]);
    let done = run(&args);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert!(said(&done).contains("no password"), "{}", said(&done));
    let before = std::fs::read(&out).unwrap();
    // a file is never written over
    assert_eq!(run(&args).status.code(), Some(1));
    assert_eq!(std::fs::read(&out).unwrap(), before);

    // wrong use is told with 2
    for wrong in [
        &["fabrication"][..],
        &["fabrication", "nothing"],
        &["fabrication", "list"],
        &["fabrication", "export", &from, &to],
        &["fabrication", "sign", &from],
        &["fabrication", "list", &from, "--odd"],
    ] {
        let o = run(wrong);
        assert_eq!(o.status.code(), Some(2), "{wrong:?}: {}", said(&o));
    }

    let back = text(&returned(&dir, &source, &key));
    let public = text(&pair.public_path);
    let asked = run(&["fabrication", "import", &from, &back, "--pubkey", &public]);
    assert_eq!(asked.status.code(), Some(1), "{}", said(&asked));
    assert!(open(&source).branch("production").is_none());
    // with no key that stands behind them, the results are not taken
    let unsigned = run(&["fabrication", "import", &from, &back, "--yes"]);
    assert_eq!(unsigned.status.code(), Some(1), "{}", said(&unsigned));
    assert!(said(&unsigned).contains("--pubkey"), "{}", said(&unsigned));
    assert!(open(&source).branch("production").is_none());
    // there is no option that takes them without a signature
    let forced = run(&[
        "fabrication",
        "import",
        &from,
        &back,
        "--accept-unsigned",
        "--yes",
    ]);
    assert_eq!(forced.status.code(), Some(2), "{}", said(&forced));
    assert!(open(&source).branch("production").is_none());
    let done = run(&[
        "fabrication",
        "import",
        &from,
        &back,
        "--pubkey",
        &public,
        "--yes",
    ]);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert!(said(&done).contains("imported 1 lot(s)"), "{}", said(&done));
    let again = run(&["fabrication", "import", &from, &back, "--pubkey", &public]);
    assert_eq!(again.status.code(), Some(0), "{}", said(&again));
    assert!(said(&again).contains("nothing new"), "{}", said(&again));

    let signed = run(&["fabrication", "sign", &from, "--key", &key_text]);
    assert_eq!(signed.status.code(), Some(0), "{}", said(&signed));
    assert!(open(&source).record().signature.is_some());
    let twice = run(&["fabrication", "sign", &from, "--key", &key_text]);
    assert_eq!(twice.status.code(), Some(1), "{}", said(&twice));
    let replaced = run(&[
        "fabrication",
        "sign",
        &from,
        "--key",
        &key_text,
        "--replace-signature",
    ]);
    assert_eq!(replaced.status.code(), Some(0), "{}", said(&replaced));
}

#[test]
fn a_key_with_a_password_takes_it_from_the_standard_input() {
    let dir = Scratch::new("password");
    let data = dir.join("data");
    let source = text(&owner(&dir));
    let key = dir.join("locked.key");
    generate_locked_key_files(&key, &Password::new("a made up phrase".to_owned())).unwrap();
    let key = text(&key);
    let args = [
        "fabrication",
        "sign",
        source.as_str(),
        "--key",
        key.as_str(),
    ];
    // no terminal and no --password-stdin: it says what to do
    let none = run_in(&data, &args, "");
    assert_eq!(none.status.code(), Some(1), "{}", said(&none));
    assert!(said(&none).contains("--password-stdin"), "{}", said(&none));
    let mut with = args.to_vec();
    with.push("--password-stdin");
    let wrong = run_in(&data, &with, "another phrase\n");
    assert_eq!(wrong.status.code(), Some(1), "{}", said(&wrong));
    let right = run_in(&data, &with, "a made up phrase\n");
    assert_eq!(right.status.code(), Some(0), "{}", said(&right));
    assert!(!said(&right).contains("a made up phrase"));
}

#[test]
fn a_project_with_unsaved_changes_or_that_is_not_an_archive_is_not_exported() {
    let dir = Scratch::new("unsaved");
    let data = dir.join("data");
    let run = |args: &[&str]| run_in(&data, args, "");
    let project = text(&dir.join("board.eh3d"));
    assert_eq!(
        run(&["new-project", &project, "Board"]).status.code(),
        Some(0)
    );
    assert_eq!(run(&["open", &project]).status.code(), Some(0));
    // a file added to the list of the folder, not saved into the archive
    let folder = dir.join("board_files");
    std::fs::write(folder.join("a.drl"), "M48\n").unwrap();
    let list = text(&folder.join("project.eh3dlist"));
    assert_eq!(
        run(&["add-layer", &list, &text(&folder.join("a.drl"))])
            .status
            .code(),
        Some(0)
    );
    let out = text(&dir.join("out.eh3d"));
    let refused = run(&[
        "fabrication",
        "export",
        &project,
        &out,
        "--profile",
        "pcb-fab",
    ]);
    assert_eq!(refused.status.code(), Some(1), "{}", said(&refused));
    assert!(!said(&refused).contains("files that leave"));
    let not_archive = run(&["fabrication", "list", &list]);
    assert_eq!(not_archive.status.code(), Some(1));
    assert!(said(&not_archive).contains(".eh3d project is needed"));
}

#[test]
fn the_window_shows_before_it_writes() {
    let dir = Scratch::new("window");
    let source = owner(&dir);
    let key = dir.join("owner.key");
    let public = generate_key_files(&key).unwrap().public_path;
    let back = returned(&dir, &source, &key);
    let mut w = Window::new(dir.join("window-data"));
    w.lang = Lang::En;
    assert!(!w.fab_preview());
    assert_eq!(w.status, Status::NoProjectOpen);
    assert!(w.open_project(&source), "{:?}", w.status);
    w.fab_follow();
    let ids: Vec<&str> = w.fab.branches.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["assembly", "test", "product"]);

    // nothing is written without the list, nor after the choice changed
    w.fab.key = text(&key);
    w.fab.profile = 3;
    assert!(!w.fab.may_export());
    assert!(!w.fab_export());
    assert!(w.fab_preview(), "{:?}", w.status);
    assert!(w.fab.may_export());
    w.fab.profile = 2;
    assert!(!w.fab.may_export());
    assert!(!w.fab_export());
    assert!(w.fab_preview(), "{:?}", w.status);
    w.fab.password = "typed by mistake".to_owned();
    assert!(w.fab_export(), "{:?}", w.status);
    assert!(w.fab.password.is_empty());
    let package = PathBuf::from(w.fab.default_package());
    assert!(package.ends_with("owner-ems.eh3d") && package.is_file());
    // never over a file
    assert!(!w.fab_export());

    w.fab.results = text(&back);
    assert!(!w.fab.may_import());
    assert!(w.fab_look(), "{:?}", w.status);
    // with no key behind them they are not taken
    assert!(!w.fab.may_import());
    assert!(!w.fab_import());
    assert!(open(&source).branch("production").is_none());
    w.fab.pubkey = text(&public);
    assert!(!w.fab.may_import());
    assert!(w.fab_look(), "{:?}", w.status);
    assert!(w.fab.may_import());
    assert!(open(&source).branch("production").is_none());
    assert!(w.fab_import(), "{:?}", w.status);
    assert!(w.fab.branches.iter().any(|b| b.id == "production"));
    assert!(w.fab_look());
    assert!(!w.fab.may_import());

    assert!(w.fab_sign(), "{:?}", w.status);
    assert!(!w.fab_sign());
    w.fab.replace_signature = true;
    assert!(w.fab_sign(), "{:?}", w.status);
}

/// The entries of an archive by name.
fn entries(path: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut file = zip.by_index(i).unwrap();
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).unwrap();
            (file.name().unwrap().into_owned(), bytes)
        })
        .collect()
}

#[test]
fn the_files_are_the_ones_eh3d_project_writes() {
    let Some(tool) = std::env::var_os("EH3D_PROJECT_BIN") else {
        eprintln!("skipped: EH3D_PROJECT_BIN does not name the eh3d-project of EH3D-COMMON");
        return;
    };
    let dir = Scratch::new("same");
    let data = dir.join("data");
    let source = owner(&dir);
    let key = dir.join("owner.key");
    let public_key = generate_key_files(&key).unwrap().public_path;
    let key_text = text(&key);
    let tool_run = |args: &[&str]| {
        let o = Command::new(&tool).args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", said(&o));
    };
    let launcher_run = |args: &[&str]| {
        let o = run_in(&data, args, "");
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", said(&o));
    };

    // a package: everything but the random identifier of the release and what follows from it
    let (a, b) = (dir.join("a.eh3d"), dir.join("b.eh3d"));
    let from = text(&source);
    let (a_text, b_text) = (text(&a), text(&b));
    let choice = [
        "--profile",
        "ems",
        "--revision",
        "r1",
        "--yes",
        "--key",
        key_text.as_str(),
    ];
    let mut args = vec!["export", from.as_str(), a_text.as_str()];
    args.extend(choice);
    tool_run(&args);
    let mut args = vec!["fabrication", "export", from.as_str(), b_text.as_str()];
    args.extend(choice);
    launcher_run(&args);
    let (mut a, mut b) = (entries(&a), entries(&b));
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    let release = |all: &BTreeMap<String, Vec<u8>>| {
        let mut value: serde_json::Value =
            serde_json::from_slice(&all["common/release.json"]).unwrap();
        value.as_object_mut().unwrap().remove("id");
        value
    };
    assert_eq!(release(&a), release(&b));
    for name in [
        "common/release.json",
        "common/branch.json",
        "project.json",
        "integrity.json",
    ] {
        a.remove(name);
        b.remove(name);
    }
    assert!(!a.is_empty());
    assert_eq!(a, b);

    // an import and a signature: the whole file
    let back = text(&returned(&dir, &source, &key));
    let public = text(&public_key);
    let (a, b) = (dir.join("import-a.eh3d"), dir.join("import-b.eh3d"));
    std::fs::copy(&source, &a).unwrap();
    std::fs::copy(&source, &b).unwrap();
    let a_text = text(&a);
    tool_run(&[
        "import-results",
        &a_text,
        &back,
        "--pubkey",
        &public,
        "--yes",
    ]);
    let b_text = text(&b);
    launcher_run(&[
        "fabrication",
        "import",
        &b_text,
        &back,
        "--pubkey",
        &public,
        "--yes",
    ]);
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    tool_run(&["sign", &text(&a), "--key", &key_text, "--project"]);
    launcher_run(&["fabrication", "sign", &text(&b), "--key", &key_text]);
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
}
