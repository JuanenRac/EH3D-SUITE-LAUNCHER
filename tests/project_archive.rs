// =============================================================================
// EH3D-SUITE-LAUNCHER - tests/project_archive.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A project that is an archive with its files (`SLCH-026`), the recent projects and the history, and what the command line says and ends with. Every file is made here from invented data.

use eh3d_project::appbranch::{BranchKit, Identity};
use eh3d_project::manufacturing::read_job;
use eh3d_suite_launcher::archive::{
    add_file, archive_of, check, create, open, remove_file, save, status, Allow, Problem, MARK_FILE,
};
use eh3d_suite_launcher::history::{self, Action};
use eh3d_suite_launcher::lang::Lang;
use eh3d_suite_launcher::project::Project;
use eh3d_suite_launcher::recent;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-launcher");

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("project_{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the command line with its folder in `data` and the language `lang`; returns the exit code and what was written on each output.
fn cli_in(data: &Path, lang: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(BIN)
        .args(args)
        .env("EH3D_LAUNCHER_DIR", data)
        .env("LC_ALL", lang)
        .output()
        .expect("the program runs");
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// A new archive project with one file that came from another folder.
fn made(name: &str) -> (PathBuf, PathBuf) {
    let dir = scratch(name);
    let other = scratch(&format!("{name}_source"));
    fs::write(other.join("top.gtl"), "G04 one*\nM02*\n").unwrap();
    let archive = dir.join("board.eh3d");
    create(&archive, "Invented board").unwrap();
    add_file(&archive, &other.join("top.gtl")).unwrap();
    (dir, archive)
}

fn job(archive: &Path) -> Vec<(String, Vec<u8>)> {
    read_job(archive, &[])
        .unwrap()
        .into_iter()
        .map(|f| (f.rel, f.bytes))
        .collect()
}

#[test]
fn a_new_archive_holds_an_empty_job_and_has_its_working_folder() {
    let dir = scratch("new");
    let archive = dir.join("a.eh3d");
    let list = create(&archive, "A").unwrap();
    assert_eq!(list, dir.join("a_files").join("project.eh3dlist"));
    let held = check(&archive).unwrap();
    assert_eq!((held.name.as_str(), held.files.len()), ("A", 0));
    assert_eq!(archive_of(&list), Some(archive.clone()));
    let state = status(&archive).unwrap();
    assert!(!state.archive_changed && !state.unsaved);
    // nothing is overwritten: not the archive and not a list that is in the folder
    assert!(create(&archive, "B")
        .unwrap_err()
        .contains("already exists"));
    fs::remove_file(&archive).unwrap();
    assert!(create(&archive, "B")
        .unwrap_err()
        .contains("already exists"));
    assert!(!archive.exists());
    assert!(create(&dir.join("a.zip"), "B").is_err());
    assert!(create(&dir.join("b.eh3d"), " ").is_err());
    assert!(!dir.join("b.eh3d").exists());
}

#[test]
fn a_file_from_another_folder_is_copied_in_and_saved_and_taken_out_again() {
    let (dir, archive) = made("copy");
    assert_eq!(
        job(&archive),
        [("layers/top.gtl".to_string(), b"G04 one*\nM02*\n".to_vec())]
    );
    assert!(dir.join("board_files/layers/top.gtl").is_file());
    // another file with the same name is not written over the first one
    let other = scratch("copy_other");
    fs::write(other.join("top.gtl"), "different").unwrap();
    let why = add_file(&archive, &other.join("top.gtl")).unwrap_err();
    assert!(why.text(Lang::En).contains("already exists"), "{why:?}");
    let saved = remove_file(&archive, "top.gtl").unwrap();
    assert_eq!(saved.files, 0);
    assert!(job(&archive).is_empty());
    assert!(dir.join("board_files/layers/top.gtl").is_file());
    assert!(remove_file(&archive, "top.gtl").is_err());
}

#[test]
fn a_changed_file_is_saved_only_when_the_person_says_so() {
    let (dir, archive) = made("changed");
    let work = dir.join("board_files/layers/top.gtl");
    fs::write(&work, "edited").unwrap();
    assert!(status(&archive).unwrap().unsaved);
    let why = save(&archive, Allow::default()).unwrap_err();
    assert!(matches!(why, Problem::Files(_)), "{why:?}");
    assert_eq!(job(&archive)[0].1, b"G04 one*\nM02*\n");
    let allow = Allow {
        changed_files: true,
        replace_job: false,
    };
    assert_eq!(save(&archive, allow).unwrap().files, 1);
    assert_eq!(job(&archive)[0].1, b"edited");
    let state = status(&archive).unwrap();
    assert!(!state.archive_changed && !state.unsaved);
    // a missing file is never saved as removed
    fs::remove_file(&work).unwrap();
    assert!(save(&archive, allow).is_err());
    assert_eq!(job(&archive)[0].1, b"edited");
}

#[test]
fn a_job_that_another_program_changed_is_not_written_over_unless_asked() {
    let (dir, archive) = made("other_program");
    let kit: BranchKit<'_> =
        eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "9.9.9");
    kit.update(&archive, &Identity::default(), |_, copy| {
        copy.put("layers/top.gtl", b"theirs".to_vec())
    })
    .unwrap();
    assert!(status(&archive).unwrap().archive_changed);
    fs::write(dir.join("board_files/layers/top.gtl"), "mine").unwrap();
    let allow = Allow {
        changed_files: true,
        replace_job: false,
    };
    let why = save(&archive, allow).unwrap_err();
    assert!(matches!(why, Problem::ArchiveChanged(_)), "{why:?}");
    assert_eq!(job(&archive)[0].1, b"theirs");
    for l in Lang::ALL {
        assert!(why.text(l).contains("--replace-job"), "{}", l.code());
    }
    let allow = Allow {
        changed_files: true,
        replace_job: true,
    };
    save(&archive, allow).unwrap();
    assert_eq!(job(&archive)[0].1, b"mine");
    assert!(!status(&archive).unwrap().archive_changed);
}

#[test]
fn the_window_says_when_the_archive_of_the_folder_was_changed_as_it_opens_it() {
    let (dir, archive) = made("opened_changed");
    let kit: BranchKit<'_> =
        eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "9.9.9");
    kit.update(&archive, &Identity::default(), |_, copy| {
        copy.put("layers/top.gtl", b"theirs".to_vec())
    })
    .unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let mut window = eh3d_suite_launcher::window::Window::new(dir.join("data"));
    assert!(window.open_project(&archive));
    assert!(window.status.is_problem(), "{:?}", window.status);
}

#[test]
fn the_folder_of_an_archive_gets_its_name_when_it_is_complete() {
    let (dir, archive) = made("whole_folder");
    fs::remove_dir_all(dir.join("board_files")).unwrap();
    // what a killed run leaves does not stop the next one
    fs::create_dir_all(dir.join("board_files.part-1-0").join("layers")).unwrap();
    assert!(eh3d_suite_launcher::archive::open(&archive).unwrap().2);
    assert!(dir.join("board_files/layers/top.gtl").is_file());
    let parts = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().contains(".part-"))
        .count();
    assert_eq!(parts, 1, "only the one that was left before");
}

#[test]
fn a_folder_that_says_nothing_of_its_archive_is_not_saved_and_a_mark_cannot_name_a_path() {
    let (dir, archive) = made("mark");
    let list = dir.join("board_files/project.eh3dlist");
    let mark = dir.join("board_files").join(MARK_FILE);
    fs::remove_file(&mark).unwrap();
    assert_eq!(archive_of(&list), None);
    assert!(matches!(
        save(&archive, Allow::default()),
        Err(Problem::ArchiveChanged(_))
    ));
    for bad in [
        "../board.eh3d",
        "..\\board.eh3d",
        "/board.eh3d",
        "other.eh3d",
    ] {
        fs::write(
            &mark,
            format!(r#"{{"archive":{},"job":""}}"#, serde_json::json!(bad)),
        )
        .unwrap();
        assert_eq!(archive_of(&list), None, "{bad}");
    }
}

#[test]
fn what_the_archive_says_of_a_file_is_kept_when_it_is_saved() {
    let (dir, archive) = made("keep");
    let kit: BranchKit<'_> =
        eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "9.9.9");
    kit.update(&archive, &Identity::default(), |_, copy| {
        let mut record: serde_json::Value =
            serde_json::from_slice(copy.file("project.json").unwrap()).unwrap();
        record["layers"][0]["kind"] = "outline".into();
        record["layers"][0]["note"] = "kept".into();
        record["extra"] = 7.into();
        copy.put("project.json", serde_json::to_vec(&record).unwrap())
    })
    .unwrap();
    let allow = Allow {
        changed_files: false,
        replace_job: true,
    };
    save(&archive, allow).unwrap();
    assert_eq!(check(&archive).unwrap().files[0].1, "outline");
    let mut open_project = eh3d_project::appbranch::open_project(&archive).unwrap();
    let record: serde_json::Value = serde_json::from_slice(
        &open_project
            .read_entry("manufacturing", "project.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(record["layers"][0]["note"], "kept");
    assert_eq!(record["extra"], 7);
    assert!(dir.join("board_files").is_dir());
}

#[test]
fn an_archive_packed_and_opened_again_does_not_nest_its_folders() {
    let (dir, archive) = made("nest");
    let again = dir.join("again.eh3d");
    eh3d_suite_launcher::archive::pack(&dir.join("board_files/project.eh3dlist"), &again).unwrap();
    assert_eq!(job(&again)[0].0, "layers/top.gtl");
    let (list, count, fresh) = open(&again).unwrap();
    assert_eq!((count, fresh), (1, true));
    assert_eq!(
        Project::load(&list).unwrap().layers[0].path,
        "layers/top.gtl"
    );
    assert_eq!(job(&archive)[0].0, "layers/top.gtl");
}

#[test]
fn the_history_keeps_the_newest_first_and_no_more_than_its_limit() {
    let dir = scratch("history");
    let file = dir.join("sub").join(history::HISTORY_FILE);
    assert!(history::load(&file, 1 << 20).unwrap().is_empty());
    for n in 0..(history::MAX_ENTRIES + 5) {
        history::add_at(&file, n as u64, Action::Opened, "/p.eh3d", "", 1 << 20).unwrap();
    }
    history::add_at(&file, 1, Action::Added, "/q\t.eh3d", "a\nb", 1 << 20).unwrap();
    let all = history::load(&file, 1 << 20).unwrap();
    assert_eq!(all.len(), history::MAX_ENTRIES);
    assert_eq!(all[0].action, Action::Added);
    assert_eq!(all[0].project, "/q .eh3d");
    assert_eq!(all[0].detail, "a b");
    assert_eq!(all[1].time, (history::MAX_ENTRIES + 4) as u64);
    assert_eq!(history::of_project(&all, "/q\t.eh3d").len(), 1);
    assert!(history::load(&file, 3)
        .unwrap_err()
        .contains("file_too_large"));
    for l in Lang::ALL {
        assert!(all[0].text(l).contains("/q .eh3d"));
    }
}

#[test]
fn the_recent_list_can_lose_one_entry_or_all_of_them() {
    let dir = scratch("recent_remove");
    let list = dir.join("recent.txt");
    let (a, b) = (dir.join("a.eh3d"), dir.join("b.eh3d"));
    for f in [&a, &b] {
        fs::write(f, "x").unwrap();
        recent::add(&list, text(f)).unwrap();
    }
    assert!(recent::remove(&list, "nobody", 1 << 20)
        .unwrap_err()
        .contains("not in the list"));
    // a file that is gone is taken out by the text the list holds
    let stored = recent::load(&list)[1].clone();
    fs::remove_file(&a).unwrap();
    assert_eq!(recent::remove(&list, &stored, 1 << 20).unwrap().len(), 1);
    recent::clear(&list).unwrap();
    assert!(recent::load(&list).is_empty());
    recent::clear(&dir.join("none.txt")).unwrap();
    assert!(!dir.join("none.txt").exists());
}

#[test]
fn a_damaged_project_ends_with_1_and_a_wrong_use_with_2() {
    let dir = scratch("damaged");
    let data = scratch("damaged_data");
    // the reason of this one holds words of a wrong use, which made the command line end with 2
    let outside = dir.join("outside.eh3dlist");
    fs::write(&outside, r#"{"name":"p","layers":["../x.gtl"]}"#).unwrap();
    let junk = dir.join("junk.eh3dlist");
    fs::write(&junk, "{").unwrap();
    let archive = dir.join("junk.eh3d");
    fs::write(&archive, "not an archive").unwrap();
    let out = dir.join("out.eh3d");
    let there = dir.join("there");
    for args in [
        vec!["verify", text(&outside)],
        vec!["info", text(&outside)],
        vec!["add-layer", text(&outside), "x.gtl"],
        vec!["remove-layer", text(&junk), "x.gtl"],
        vec!["pack", text(&outside), text(&out)],
        vec!["verify", text(&junk)],
        vec!["verify", text(&archive)],
        vec!["info", text(&archive)],
        vec!["open", text(&archive)],
        vec!["unpack", text(&archive), text(&there)],
        vec!["save", text(&archive)],
        vec!["add-layer", text(&archive), "x.gtl"],
    ] {
        let (code, _, stderr) = cli_in(&data, "en", &args);
        assert_eq!(code, Some(1), "{args:?}: {stderr}");
        assert!(stderr.contains("damaged"), "{args:?}: {stderr}");
    }
    assert!(!out.exists() && !there.exists() && !dir.join("junk_files").exists());
    for (lang, word) in [
        ("es", "dañado"),
        ("de", "beschädigt"),
        ("fr", "endommagé"),
        ("it", "danneggiato"),
        ("ja", "壊れています"),
        ("zh", "已损坏"),
        ("pt", "danificado"),
    ] {
        let (code, _, stderr) = cli_in(&data, lang, &["verify", text(&junk)]);
        assert_eq!(code, Some(1));
        assert!(stderr.contains(word), "{lang}: {stderr}");
    }
    for args in [
        vec!["frobnicate"],
        vec!["verify"],
        vec!["verify", "a", "b"],
        vec!["verify", "--fast", "a"],
        vec!["save"],
        vec!["remove-layer", "a"],
        vec!["recent", "remove"],
        vec!["recent", "tidy"],
        vec!["recent", "clear", "x"],
        vec!["history", "a", "b"],
        vec!["list", "--workspace"],
    ] {
        let (code, _, stderr) = cli_in(&data, "en", &args);
        assert_eq!(code, Some(2), "{args:?}: {stderr}");
    }
}

#[test]
fn help_after_a_command_is_help_and_it_is_in_the_language_of_the_person() {
    let data = scratch("help_data");
    for args in [
        vec![],
        vec!["help"],
        vec!["--help"],
        vec!["-h"],
        vec!["new-project", "--help"],
        vec!["save", "x.eh3d", "-h"],
        vec!["frobnicate", "--help"],
    ] {
        let (code, stdout, stderr) = cli_in(&data, "en", &args);
        assert_eq!(code, Some(0), "{args:?}: {stderr}");
        assert!(stdout.contains("Exit codes"), "{args:?}: {stdout}");
    }
    assert!(!Path::new("--help").exists());
    for (lang, word) in [
        ("es", "Códigos de salida"),
        ("de", "Exit-Codes"),
        ("fr", "Codes de sortie"),
        ("it", "Codici di uscita"),
        ("ja", "終了コード"),
        ("zh", "退出码"),
        ("pt", "Códigos de saída"),
    ] {
        let (_, stdout, _) = cli_in(&data, lang, &["--help"]);
        assert!(stdout.contains(word), "{lang}: {stdout}");
    }
    // the language of launcher.cfg comes before the one of the system
    fs::write(data.join("launcher.cfg"), "language = pt\n").unwrap();
    let (_, stdout, _) = cli_in(&data, "de", &["help"]);
    assert!(stdout.contains("Códigos de saída"), "{stdout}");
}

#[test]
fn the_command_line_works_on_an_archive_from_the_first_file_to_the_history() {
    let dir = scratch("cli_flow");
    let data = scratch("cli_flow_data");
    let other = scratch("cli_flow_source");
    fs::write(other.join("top.gtl"), "one").unwrap();
    let archive = dir.join("b.eh3d");
    let a = text(&archive);
    let file = other.join("top.gtl");
    let run = |args: &[&str]| cli_in(&data, "en", args);
    let ok = |args: &[&str]| {
        let (code, stdout, stderr) = run(args);
        assert_eq!(code, Some(0), "{args:?}: {stderr}");
        stdout
    };
    assert!(ok(&["new-project", a, "B"]).contains("written"));
    assert!(ok(&["add-layer", a, text(&file)]).contains("(1 files"));
    let told = ok(&["info", a]);
    assert!(
        told.contains("layers/top.gtl") && told.contains("same job"),
        "{told}"
    );
    assert!(ok(&["verify", a]).contains("unchanged"));
    fs::write(dir.join("b_files/layers/top.gtl"), "two").unwrap();
    let (code, _, stderr) = run(&["verify", a]);
    assert_eq!(code, Some(1), "{stderr}");
    let (code, _, stderr) = run(&["save", a]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(ok(&["save", a, "--accept-changes"]).contains("Saved into"));
    assert!(ok(&["verify", a]).contains("same job"));
    assert!(ok(&["remove-layer", a, "top.gtl"]).contains("0 files left"));
    let recent = ok(&["recent"]);
    assert_eq!(recent.lines().count(), 1, "{recent}");
    assert!(recent.trim().ends_with("b.eh3d"), "{recent}");
    let told = ok(&["history", a]);
    let lines: Vec<&str> = told.lines().collect();
    assert_eq!(lines.len(), 4, "{told}");
    assert!(
        lines[0].contains("file removed") && lines[3].contains("created"),
        "{told}"
    );
    fs::remove_file(&archive).unwrap();
    assert!(ok(&["recent"]).contains("(missing)"));
    assert!(ok(&["recent", "clear"]).contains("empty"));
    assert!(ok(&["recent"]).is_empty());
}

fn entry(archive: &Path, name: &str) -> Vec<u8> {
    eh3d_project::appbranch::open_project(archive)
        .unwrap()
        .read_entry("manufacturing", name)
        .unwrap()
}

fn record(archive: &Path) -> serde_json::Value {
    serde_json::from_slice(&entry(archive, "project.json")).unwrap()
}

fn names(archive: &Path) -> Vec<String> {
    eh3d_project::appbranch::open_project(archive)
        .unwrap()
        .branch("manufacturing")
        .unwrap()
        .files
        .keys()
        .cloned()
        .collect()
}

#[test]
fn the_job_has_the_members_of_a_project_package_and_no_other_record() {
    let (_, archive) = made("format");
    let r = record(&archive);
    let mut keys: Vec<&str> = r.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "created",
            "fiducials",
            "format_version",
            "id",
            "layers",
            "modified",
            "name",
            "notes",
            "toolpaths",
            "tools",
            "units",
            "zero_piece"
        ]
    );
    assert_eq!(r["format_version"], "1.0.0");
    assert_eq!(r["units"], "millimetres");
    assert_eq!(r["zero_piece"], serde_json::Value::Null);
    assert_eq!(r["id"].as_str().unwrap().as_bytes()[14], b'7');
    assert!(r["modified"].as_str() >= r["created"].as_str());
    assert_eq!(
        r["layers"],
        serde_json::json!([{"path": "layers/top.gtl", "kind": "copper", "name": "top.gtl"}])
    );
    assert_eq!(
        names(&archive),
        ["branch.json", "layers/top.gtl", "project.json"]
    );
    let listing = eh3d_project::appbranch::list(&archive).unwrap();
    assert_eq!(listing.id.as_bytes()[14], b'7');
    // saving what is there leaves the job byte for byte, so nothing made from it goes out of date
    let before = entry(&archive, "project.json");
    save(&archive, Allow::default()).unwrap();
    assert_eq!(entry(&archive, "project.json"), before);
}

#[test]
fn the_short_job_of_an_older_version_is_read_and_the_next_save_writes_the_full_one() {
    let dir = scratch("short");
    let archive = dir.join("old.eh3d");
    let kit: BranchKit<'_> =
        eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "0.1.4");
    let identity = Identity {
        name: Some("Old".into()),
        id: None,
    };
    kit.update(&archive, &identity, |_, copy| {
        copy.put(
            "project.json",
            br#"{"name":"Old","layers":[{"path":"layers/a.drl","kind":"drill","name":"Holes","sha256":"00","note":"kept"}],"zero":{"x":1.5,"y":-2.0},"extra":7}"#.to_vec(),
        )?;
        copy.put("layers/a.drl", b"M48\nM30\n".to_vec())?;
        copy.put("toolpaths/iso.nc", b"G0\n".to_vec())
    })
    .unwrap();
    assert!(names(&archive).contains(&"manufacturing.json".to_string()));
    let held = check(&archive).unwrap();
    assert_eq!((held.files.len(), held.zero), (1, (1.5, -2.0)));
    let (list, _, _) = open(&archive).unwrap();
    assert_eq!(Project::load(&list).unwrap().zero, (1.5, -2.0));
    assert!(!status(&archive).unwrap().unsaved);
    save(&archive, Allow::default()).unwrap();
    let r = record(&archive);
    assert_eq!(r["format_version"], "1.0.0");
    assert!(r.get("zero").is_none());
    assert_eq!(
        r["zero_piece"],
        serde_json::json!({"x": 1.5, "y": -2.0, "z": 0.0})
    );
    assert_eq!(r["extra"], 7);
    assert_eq!(
        r["layers"],
        serde_json::json!([{"path": "layers/a.drl", "kind": "drill", "name": "Holes", "note": "kept"}])
    );
    assert_eq!(
        names(&archive),
        [
            "branch.json",
            "layers/a.drl",
            "project.json",
            "toolpaths/iso.nc"
        ]
    );
    assert_eq!(entry(&archive, "toolpaths/iso.nc"), b"G0\n");
    let state = status(&archive).unwrap();
    assert!(!state.archive_changed && !state.unsaved);
}

#[test]
fn a_work_zero_of_an_archive_that_is_not_two_numbers_is_refused_and_not_read_as_the_origin() {
    for zero in [r#"{"x":"12","y":-2.0}"#, r#"{"x":1.5}"#, r#""origin""#] {
        let dir = scratch("bad_zero");
        let archive = dir.join("old.eh3d");
        let kit: BranchKit<'_> =
            eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "0.1.4");
        let identity = Identity {
            name: Some("Old".into()),
            id: None,
        };
        let record = format!(
            r#"{{"name":"Old","layers":[{{"path":"layers/a.drl","kind":"drill","name":"Holes","sha256":"00"}}],"zero":{zero}}}"#
        );
        kit.update(&archive, &identity, |_, copy| {
            copy.put("project.json", record.clone().into_bytes())?;
            copy.put("layers/a.drl", b"M48\nM30\n".to_vec())
        })
        .unwrap();
        let why = check(&archive).unwrap_err();
        assert!(why.contains("work zero"), "{zero}: {why}");
        assert!(open(&archive).is_err(), "{zero}");
        assert!(!dir.join("old_files").exists(), "{zero}");
    }
}

#[test]
fn a_job_of_a_newer_major_version_is_not_written_over() {
    let (_, archive) = made("newer");
    let kit: BranchKit<'_> =
        eh3d_project::manufacturing::kit("manufacturing", "manufacturing.json", "9.9.9");
    kit.update(&archive, &Identity::default(), |_, copy| {
        let mut r: serde_json::Value =
            serde_json::from_slice(copy.file("project.json").unwrap()).unwrap();
        r["format_version"] = "2.0.0".into();
        copy.put("project.json", serde_json::to_vec(&r).unwrap())
    })
    .unwrap();
    let before = fs::read(&archive).unwrap();
    let allow = Allow {
        changed_files: false,
        replace_job: true,
    };
    let why = save(&archive, allow).unwrap_err();
    assert!(matches!(why, Problem::NewerJob(_)), "{why:?}");
    for l in Lang::ALL {
        assert!(why.text(l).contains("board.eh3d"), "{}", l.code());
    }
    assert_eq!(fs::read(&archive).unwrap(), before);
}
