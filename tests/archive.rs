// =============================================================================
// EH3D-SUITE-LAUNCHER - tests/archive.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A project as one archive that holds its files (`SLCH-026`): packed into a `.eh3d` project, read back as the job that the manufacturing programs read, and unpacked again. Every file is
//! made here from invented data.

use eh3d_project::manufacturing::read_job;
use eh3d_suite_launcher::archive::{pack, unpack};
use eh3d_suite_launcher::project::{add_layer_to_file, create_file, Project};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-launcher");

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("archive_{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A folder with a project list of three invented files; returns the folder and the list.
fn job(name: &str) -> (PathBuf, PathBuf) {
    let dir = scratch(name);
    fs::write(dir.join("board.gtl"), "G04 copper*\nM02*\n").unwrap();
    fs::write(dir.join("board.gtp"), "G04 paste*\nM02*\n").unwrap();
    fs::create_dir_all(dir.join("drills")).unwrap();
    fs::write(dir.join("drills").join("board.drl"), "M48\nM30\n").unwrap();
    let list = dir.join("board.eh3dlist");
    create_file(list.to_str().unwrap(), "Invented board").unwrap();
    for f in ["board.gtl", "board.gtp", "drills/board.drl"] {
        add_layer_to_file(&list, &dir.join(f)).unwrap();
    }
    (dir, list)
}

#[test]
fn a_project_is_packed_with_its_files_and_read_back_as_a_job() {
    let (dir, list) = job("pack");
    let out = dir.join("board.eh3d");
    let (count, _) = pack(&list, &out).unwrap();
    assert_eq!(count, 3);
    let files = read_job(&out, &[]).unwrap();
    assert_eq!(files.len(), 3);
    let kind = |rel: &str| {
        files
            .iter()
            .find(|f| f.rel == rel)
            .map(|f| (f.kind.clone(), f.bytes.clone()))
            .unwrap_or_else(|| panic!("{rel} is not in the job"))
    };
    assert_eq!(
        kind("layers/board.gtl"),
        ("copper".to_string(), b"G04 copper*\nM02*\n".to_vec())
    );
    assert_eq!(kind("layers/board.gtp").0, "paste");
    assert_eq!(kind("layers/drills/board.drl").0, "drill");
    // the paste layers are the ones the stencil program looks for
    let paste = eh3d_project::manufacturing::layers_of(&out, "paste").unwrap();
    assert_eq!(paste.len(), 1);
}

#[test]
fn what_is_packed_is_unpacked_with_the_same_bytes_and_a_list_that_verifies() {
    let (dir, list) = job("roundtrip");
    let mut p = Project::load(&list).unwrap();
    p.zero = (1.5, -2.25);
    p.save(&list).unwrap();
    let out = dir.join("board.eh3d");
    pack(&list, &out).unwrap();
    let there = scratch("roundtrip_there");
    let (new_list, count) = unpack(&out, &there).unwrap();
    assert_eq!(count, 3);
    assert_eq!(
        fs::read(there.join("layers/board.gtp")).unwrap(),
        b"G04 paste*\nM02*\n"
    );
    let back = Project::load(&new_list).unwrap();
    assert_eq!(back.name, "Invented board");
    assert_eq!(back.zero, (1.5, -2.25));
    assert_eq!(back.layers.len(), 3);
    assert!(back.verify(&there).is_empty());
    // the checksums are those of the list that was packed
    let first = Project::load(&list).unwrap();
    let mut a: Vec<String> = first.layers.iter().map(|l| l.sha256.clone()).collect();
    let mut b: Vec<String> = back.layers.iter().map(|l| l.sha256.clone()).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

#[test]
fn nothing_is_packed_from_a_list_whose_files_changed_or_are_missing_or_to_a_file_that_is_there() {
    let (dir, list) = job("refuse");
    let out = dir.join("board.eh3d");
    fs::write(dir.join("board.gtl"), "changed").unwrap();
    let why = pack(&list, &out).unwrap_err();
    assert!(
        why.contains("board.gtl") && why.contains("changed"),
        "{why}"
    );
    assert!(!out.exists());
    fs::remove_file(dir.join("board.gtp")).unwrap();
    let why = pack(&list, &out).unwrap_err();
    assert!(why.contains("missing"), "{why}");
    assert!(!out.exists());
    // a file that is there is never overwritten
    let (dir, list) = job("refuse_there");
    let out = dir.join("board.eh3d");
    fs::write(&out, b"mine").unwrap();
    let why = pack(&list, &out).unwrap_err();
    assert!(why.contains("already exists"), "{why}");
    assert_eq!(fs::read(&out).unwrap(), b"mine");
    // a name that does not end in .eh3d is not a project
    assert!(pack(&list, &dir.join("board.zip")).is_err());
    assert!(!dir.join("board.zip").exists());
}

#[test]
fn an_unpack_never_writes_over_a_file_and_writes_nothing_when_one_is_there() {
    let (dir, list) = job("unpack_there");
    let out = dir.join("board.eh3d");
    pack(&list, &out).unwrap();
    let there = scratch("unpack_target");
    fs::create_dir_all(there.join("layers")).unwrap();
    fs::write(there.join("layers/board.gtp"), "mine").unwrap();
    let why = unpack(&out, &there).unwrap_err();
    assert!(why.contains("already exists"), "{why}");
    assert_eq!(fs::read(there.join("layers/board.gtp")).unwrap(), b"mine");
    assert!(!there.join("layers/board.gtl").exists());
    assert!(!there.join("project.eh3dlist").exists());
    // a second unpack into a folder that holds the list is refused too
    let fresh = scratch("unpack_twice");
    unpack(&out, &fresh).unwrap();
    assert!(unpack(&out, &fresh).is_err());
}

#[test]
fn a_file_that_is_not_a_project_is_refused() {
    let dir = scratch("not_a_project");
    let fake = dir.join("fake.eh3d");
    fs::write(&fake, b"not a project").unwrap();
    assert!(unpack(&fake, &dir.join("out")).is_err());
    assert!(!dir.join("out").exists());
    let none = dir.join("none.eh3d");
    assert!(unpack(&none, &dir.join("out2")).is_err());
    assert!(pack(&dir.join("none.eh3dlist"), &dir.join("x.eh3d")).is_err());
}

#[test]
fn the_commands_pack_and_unpack_and_say_what_they_did() {
    let (dir, list) = job("cli");
    let out = dir.join("board.eh3d");
    let run = |args: &[&str]| {
        let o = Command::new(BIN)
            .args(args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (code, stdout, stderr) = run(&["pack", list.to_str().unwrap(), out.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("3 files packed"), "{stdout}");
    let there = scratch("cli_there");
    let (code, stdout, stderr) = run(&["unpack", out.to_str().unwrap(), there.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("3 files written"), "{stdout}");
    let (code, stdout, _) = run(&["verify", there.join("project.eh3dlist").to_str().unwrap()]);
    assert_eq!(code, Some(0), "{stdout}");
    // a second pack to the same file is refused with a code that is not 0
    let (code, _, stderr) = run(&["pack", list.to_str().unwrap(), out.to_str().unwrap()]);
    assert_ne!(code, Some(0));
    assert!(stderr.contains("already exists"), "{stderr}");
    let (code, _, stderr) = run(&["pack", list.to_str().unwrap()]);
    assert_ne!(code, Some(0));
    assert!(stderr.contains("ARCHIVE.eh3d"), "{stderr}");
    let (code, _, _) = run(&["unpack"]);
    assert_ne!(code, Some(0));
}

#[test]
fn an_archive_is_opened_by_unpacking_it_beside_itself_once_and_never_written_over() {
    use eh3d_suite_launcher::archive::{is_archive, open, working_folder};
    let (dir, list) = job("open");
    let out = dir.join("board.eh3d");
    pack(&list, &out).unwrap();
    assert!(is_archive(&out));
    assert!(is_archive(Path::new("A.EH3D")));
    assert!(!is_archive(Path::new("a.eh3dlist")));
    assert!(!is_archive(Path::new("eh3d")));
    assert_eq!(working_folder(&out), dir.join("board_files"));
    let (opened, count, fresh) = open(&out).unwrap();
    assert_eq!((count, fresh), (3, true));
    assert_eq!(opened, dir.join("board_files").join("project.eh3dlist"));
    assert!(Project::load(&opened)
        .unwrap()
        .verify(&dir.join("board_files"))
        .is_empty());
    // a file that was changed there is not written over by a second opening
    let work = dir.join("board_files").join("layers").join("board.gtl");
    fs::write(&work, "changed by a person").unwrap();
    let (again, count, fresh) = open(&out).unwrap();
    assert_eq!((again, count, fresh), (opened, 3, false));
    assert_eq!(fs::read(&work).unwrap(), b"changed by a person");
}

#[test]
fn something_that_is_not_an_archive_or_not_there_is_not_opened_and_nothing_is_written() {
    use eh3d_suite_launcher::archive::open;
    let (dir, list) = job("open_refuse");
    let why = open(&list).unwrap_err();
    assert!(why.contains("ends in .eh3d"), "{why}");
    let why = open(&dir.join("missing.eh3d")).unwrap_err();
    assert!(why.contains("not a file"), "{why}");
    // a folder that is there without a list is refused with its files untouched
    let out = dir.join("board.eh3d");
    pack(&list, &out).unwrap();
    fs::create_dir_all(dir.join("board_files").join("layers")).unwrap();
    fs::write(
        dir.join("board_files").join("layers").join("board.gtp"),
        "mine",
    )
    .unwrap();
    let why = open(&out).unwrap_err();
    assert!(why.contains("already exists"), "{why}");
    assert_eq!(
        fs::read(dir.join("board_files").join("layers").join("board.gtp")).unwrap(),
        b"mine"
    );
    // garbage with the right name is not a project
    let junk = dir.join("junk.eh3d");
    fs::write(&junk, b"not an archive").unwrap();
    assert!(open(&junk).is_err());
    assert!(!dir.join("junk_files").join("project.eh3dlist").exists());
}

#[test]
fn the_command_open_remembers_the_list_of_an_archive() {
    let (dir, list) = job("open_cli");
    let out = dir.join("board.eh3d");
    pack(&list, &out).unwrap();
    let data = scratch("open_cli_data");
    let run = |args: &[&str]| {
        let o = Command::new(BIN)
            .args(args)
            .env("EH3D_LAUNCHER_DIR", &data)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (code, stdout, stderr) = run(&["open", out.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("3 files written"), "{stdout}");
    let (code, stdout, _) = run(&["open", out.to_str().unwrap()]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("that is there"), "{stdout}");
    let (code, stdout, _) = run(&["recent"]);
    assert_eq!(code, Some(0));
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    assert!(stdout.trim().ends_with("board.eh3d"), "{stdout}");
    let (code, _, stderr) = run(&["open"]);
    assert_ne!(code, Some(0));
    assert!(stderr.contains(".eh3d"), "{stderr}");
}
