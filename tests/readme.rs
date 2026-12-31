// =============================================================================
// EH3D-SUITE-LAUNCHER - tests/readme.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the README promises can be run: every `cargo run --release -- ...` line of the quick start works on the repository, and the help runs.

use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-launcher");

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn of_readme() -> Vec<Vec<String>> {
    std::fs::read_to_string(root().join("README.md"))
        .expect("the README is there")
        .lines()
        .filter_map(|l| l.trim().strip_prefix("cargo run --release -- "))
        .map(|rest| rest.split_whitespace().map(str::to_string).collect())
        .collect()
}

#[test]
fn the_commands_of_the_readme_run() {
    let commands = of_readme();
    assert!(!commands.is_empty(), "the README shows no command");
    for args in commands {
        let out = Command::new(BIN)
            .args(&args)
            .current_dir(root())
            .output()
            .expect("the program runs");
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn the_help_runs_and_names_the_commands() {
    let out = Command::new(BIN)
        .arg("help")
        .output()
        .expect("the program runs");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for command in [
        "list",
        "launch",
        "new-project",
        "add-layer",
        "verify",
        "recent",
    ] {
        assert!(text.contains(command), "the help does not name {command}");
    }
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(root().join(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .replace('\r', "")
}

/// The systems a README offers for download are the ones the release workflow builds.
#[test]
fn no_readme_offers_a_system_that_is_not_built() {
    let workflow = text_of(".github/workflows/release-binaries.yml");
    if workflow.contains("os: macos") {
        return;
    }
    assert!(!workflow
        .lines()
        .any(|l| l.starts_with("# Builds") && l.contains("macOS")));
    for suffix in ["", "_spa", "_deu", "_fra", "_ita", "_jpn", "_por", "_zho"] {
        let name = format!("README{suffix}.md");
        let text = text_of(&name);
        let downloads = text
            .lines()
            .find(|l| l.contains("eh3d-release.json"))
            .unwrap_or_else(|| panic!("{name} has no paragraph of downloads"));
        assert!(!downloads.contains("macOS"), "{name}: {downloads}");
    }
}

/// The documents are tested, so a change of them runs the tests; and what is built is what the lock file says.
#[test]
fn the_workflow_tests_document_changes_and_builds_what_the_lock_file_says() {
    let rust = text_of(".github/workflows/rust.yml");
    assert!(
        !rust.contains("\"**.md\""),
        "a README change skips the tests"
    );
    assert!(
        !rust.contains("\"docs/**\""),
        "a docs change skips the tests"
    );
    let release = text_of(".github/workflows/release-binaries.yml");
    for line in rust.lines().chain(release.lines()) {
        let builds = ["cargo build ", "cargo test ", "cargo clippy "]
            .iter()
            .any(|c| line.contains(c));
        if builds && !line.trim_start().starts_with('#') {
            assert!(line.contains("--locked"), "{line}");
        }
    }
}
