<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The hub of the EH3D Fabrication Suite: finds the programs, starts them and keeps the project file

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line program (`eh3d-launcher`) with 298 tests that run on a computer: finds the programs of the suite by their manifests, starts them and starts them again when they fail, keeps the recent projects and writes and checks the project file with the SHA-256 of every file. A window (`eh3d-launcher-gui`, built with the `gui` feature) is written and its logic is tested, but it has not been looked at on a screen; nothing has been tried on a machine and nothing has been checked against a collection of real files.

---

> **Safety and security status:** this program does not control any machine and is not a safety system. What it produces must be checked by a person before anything is run on a machine; nothing here has run on real hardware.


## 📋 At a glance

| | |
|---|---|
| Version | `0.1.7` |
| Maturity | Functional |
| Tests | 298 |
| Stack | Rust |
| On real hardware | Not tried: nothing here has run on a machine |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Core | 🟡 | finds the programs of the suite by their manifests, starts them and starts them again when they fail, keeps the recent projects and writes and checks the project file with the SHA-256 of every file; tested on a computer with normal and damaged input, not with a collection of real files. |
| Command line | 🟡 | `eh3d-launcher` runs the same functions as the library and prints the result; every error comes back as a message and a non-zero exit code. |
| Tests | 🟡 | 298 tests pass (`cargo test`), with normal cases, edge cases and damaged input, and a simulated program that crashes, is started again, waits longer each time and is given up on. |
| Security | 🟡 | Plain safe Rust (`forbid(unsafe_code)`): nothing panics on the files it is given and a bad value is an error with its reason; no independent review. |
| Window | 🟠 | Written (egui, `--features gui`, program `eh3d-launcher-gui`): the recent projects, open or create a project, add and remove its files with the checks of the command line, and the programs of the suite with a button to start each one; its logic is tested, but it has not been looked at on a screen yet. It can also save an archive project, shows its history and takes entries out of the recent list. |
| Real hardware | 🔴 | Not tried: nothing here has been run on a machine. |
| Documentation | 🟡 | README in eight languages, the changelog and the two pictures drawn from `docs/`. |

## 🎯 Overview

* **Published versions and installation** (`src/releases.rs`, `src/install.rs`): with the check turned on, `updates` says which programs have a new release and `install NAME --yes` installs one. A package is taken only with the signed record of its release (`eh3d-release.json` and `eh3d-release.json.sig`) and the SHA-256 it gives; each version goes into a folder of its own, nothing is run and nothing is replaced. `launch` starts an installed program when none is built.
* **The registry** (`src/registry.rs`): every repository of the suite says what it is in its `eh3d.project.json`; the launcher reads them, skips the damaged ones with a reason and tells which programs are built.
* **The launcher** (`src/launch.rs`): starts a program of the suite and, if it ends with an error, starts it again up to two times with a waiting time that doubles; a program that ends well is left alone.
* **The project file** (`src/project.rs`, `.eh3dlist`): the name, the files of the job with their kind and SHA-256, and the work zero; reading refuses paths that leave the project and migrates the first format. A work zero that is not two numbers is refused and the file is left as it is. **Recent projects** (`src/recent.rs`) keeps the last ten.
* **The archive project** (`src/archive.rs`, `.eh3d`): the project with its files. `new-project` writes it, `add-layer` and `remove-layer` save it at once (a file from another folder is copied into the working folder `NAME_files` first), and `save` writes that folder back into the branch `manufacturing/` only, keeping what the archive says of each file and every other branch. A changed file needs `--accept-changes`, a job that another program changed since is not written over without `--replace-job`, and `verify` and `info` say whether folder and archive hold the same job. The history of what was done (`src/history.rs`) is kept beside the recent projects.
* **Local manufacture, with no server** (`src/fabrication.rs`): for a `.eh3d` project, the branches of manufacture it holds, a new signed package for a factory by profile, the signature of the project and the import of the results that come back, with `eh3d-launcher fabrication ...` or the section of the window. The steps are those of `eh3d-project` of EH3D-COMMON and give the same bytes. Nothing is written before it has been shown; tried with made-up projects only, not with a factory.
* **Finding and restarting:** the binary of a program is found by the `[[bin]]` name of its `Cargo.toml` (`eh3d-camdebug`, `eh3d-pnp`...), and a program the operator ended on purpose (a signal) or that refused its arguments (exit code 1 or 2) is not started again: only a crash is.
* **The window** (`src/window.rs`, `src/gui.rs`; `--features gui`, program `eh3d-launcher-gui`): the recent projects, open or create a project, add and remove its files with the same checks as `add-layer`, and the programs of the suite with a button to start each one with the project. The state, the actions, the settings and the words are plain code with tests; the drawing is thin. Written, not seen on a screen yet.
* **Installed versions and updates:** `retire` (or the button of the window, after a question) moves an installed version to the folder `.trash` of the installed programs and deletes nothing; `installs` shows what was installed and retired; with `updater = FULL_PATH` in `launcher.cfg`, `update` (or the button beside a program, after a question) runs EH3D-UPDATER for that project and shows what it told. Not tried with the real updater.

## 🧩 Role in EH3D

EH3D-SUITE-LAUNCHER is one program of the EH3D Fabrication Suite. It works as a library, a command line and, built with the `gui` feature, a window (`eh3d-launcher-gui`) in the look the other programs of the suite share. It reads and writes plain files, so it can be used on its own or between the other programs.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-SUITE-LAUNCHER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>


How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="the window with the example project and the programs of the suite" width="100%">
</p>

<p align="center"><em>The window with the example project of `examples/` and a workspace that holds the manifests of the programs of the suite (none of them built). The picture was written by the picture mode (`--shot`) of the published program.</em></p>

## ✨ Features

* **A library and a command line:** every command of `eh3d-launcher` is a function of the library, so another program of the suite can call it without starting a process.
* **Tests with damaged input:** the tests also feed empty files, garbage, huge numbers and cut files, and none of them may panic.
* **No guessing:** a value that does not make sense is an error that says which value and why, never a result that only looks right.
* **Size limit on the files it reads:** the manifests of the repositories and the list of recent projects are read only when they are not larger than `max_file_mib` of `launcher.cfg` (16 MiB by default, 1 to 1024), in the command line and in the window, and `launcher.cfg` itself up to 1 MiB; a manifest that is too big is skipped with the code `file_too_large` and its name like any other damaged manifest, `eh3d-launcher recent` ends with that code for a list that is too big, and the window starts with an empty list. The other codes are `file_unreadable` and `file_not_text`.
* **No unsafe code:** `#![forbid(unsafe_code)]` in the library and the program.
* **Safer lists and projects:** a layer path may not be `.`, a name that Windows refuses (`CON`, `AUX`, `COM1`...) or end in a dot or a space, two layers that differ only in case are one, the recent list keeps the full path of an existing file and two runs at the same time (`recent`, `add-layer`) do not lose each other's change because the file is locked while it is changed, a layer is hashed in blocks of 64 KiB before the project list is locked, and a program ended by a signal is told as such and not as a failure.

## 🔒 Security & Safety

| Threat | Defense |
|---|---|
| A damaged, truncated or empty file | no panic: the tests cut valid input at every position and feed garbage |
| A number that makes no sense (negative, not finite, absurdly large) | refused with an error that names the value; nothing is rounded into something plausible |
| A download that is not what was published | the record of the release must carry a good signature of the EH3D key and name this program, version, package, size and SHA-256; anything missing or different installs nothing |
| Unsafe memory use | plain safe Rust with `forbid(unsafe_code)` |

**What is not defended:** a result that was produced cleanly is not a verified result. Nothing here knows the limits of a machine, and the program has had no independent review. Report a vulnerability privately (see [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

The library is `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`); the command line is `eh3d-launcher`. The commands are these; each prints its result on the standard output and reports an error on the standard error with a non-zero exit code: 1 for a failure of the work (for example a file that cannot be read) and 2 when the command line was used wrongly (an unknown command or option, or something a command needs that is missing). The network is used only by `updates` and `install`, and only when `launcher.cfg` says `check_updates = on` (or the box of the window is ticked); it is off by default. A damaged project is a failure of the work (1). The help, the results and the refusals come in the eight languages (`language` of `launcher.cfg`, or the system).

```text
eh3d-launcher list [--workspace DIR] [--all]     the programs found (--all also lists firmware, services and apps)
eh3d-launcher launch NAME [-- ARGS...]           start a program of the suite, again up to 2 times if it crashes
eh3d-launcher new-project FILE.eh3d NAME         a new project: an archive with its files (FILE.eh3dlist writes a plain list)
eh3d-launcher add-layer PROJECT LAYER            add a file (an archive copies a file of another folder and is saved)
eh3d-launcher remove-layer PROJECT LAYER         take a file out of the project (the file itself is not deleted)
eh3d-launcher verify PROJECT                     check that the files are there and unchanged (and saved, for an archive)
eh3d-launcher info PROJECT                       the name, the files and the work zero
eh3d-launcher open FILE.eh3d                     work on an archive: its files are unpacked beside it into NAME_files the first time
eh3d-launcher save FILE.eh3d [--accept-changes] [--replace-job]   write NAME_files back into the archive
eh3d-launcher pack LIST.eh3dlist ARCHIVE.eh3d    put a project list and its files into a new archive
eh3d-launcher unpack ARCHIVE.eh3d DIR            write the files of an archive into DIR with project.eh3dlist (nothing is overwritten)
eh3d-launcher recent [add FILE | remove FILE | clear]   show or change the recent projects
eh3d-launcher history [PROJECT]                  what was done with the projects, the newest first
eh3d-launcher updates                            the published versions of the programs (needs check_updates = on)
eh3d-launcher installed                          the programs installed from the releases
eh3d-launcher install NAME [--yes]               install the latest release, checked against its signed record
eh3d-launcher retire NAME VERSION [--yes]        move an installed version to the trash folder (never deleted)
eh3d-launcher installs                           what was installed and retired
eh3d-launcher update NAME [--yes]                update a program with EH3D-UPDATER (needs updater = FULL_PATH)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Configuration

The configuration file is `launcher.cfg` in the folder of the launcher, read by `launch` and by the window: its line `workspace = FULL_PATH` is the folder the programs are started from (only the known programs of the suite are started), and the optional lines `language`, `max_restarts`, `backoff_ms`, `window_width` and `window_height` set the language of the window, how many times a program that crashed is started again, the waiting time and the size of the window. `launcher.cfg.example` lists every key with its default and its limits. Apart from it, what a person chooses is given as arguments of the command line (see Interfaces) and every default is written in the help of the command (`eh3d-launcher help`). The limits of a value are named constants of the code and are covered by tests. The lines `check_updates = on` (off by default) and `install_dir = FULL_PATH` (default: the folder `apps` of the launcher) govern the published versions. The line `updater = FULL_PATH` (none by default) names the program of EH3D-UPDATER that `update` may run.

## 🚀 Quick start

You need a stable Rust toolchain (1.95 or newer). The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# the window (needs the gui feature)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

To take a picture of the window without opening it by hand, run it with `--shot FILE.png` (also `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): it opens at that size, saves the PNG, keeps no settings and closes by itself (exit code 0 when the file was written, 1 when it was not, 2 for wrong arguments).

## 🧪 Testing

The suite has 298 tests (`cargo test`, run on Windows and Linux in the CI). They check the normal cases, the edge cases and damaged input: empty files, garbage and cut files never panic. The CI also runs `cargo fmt --check`, `cargo clippy` (also with `--features gui`) with warnings as errors and `python -I tools/ci_validate.py`.

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`; each version has its entry in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` build the program, `test.bat` / `test.sh` run the tests and `run.bat` / `run.sh` run it with a sample. Releases are published on GitHub.

### Downloads

Each release has the command line program and the window for Windows (64 and 32 bits), Linux (64 bits) and macOS (Apple silicon and Intel), as `<name>-<version>-<system>.zip` (Windows) or `.tar.gz` with the two programs, the licence, the readme, the icon and `launcher.cfg.example`. The files are built by GitHub Actions listed with their SHA-256 in `eh3d-release.json` and signed with the EH3D key (the `.sig` file next to each one). To check a download, compare its hash with the `.sha256` file next to it (`sha256sum -c`). Each release also has a `SHA256SUMS` file with the SHA-256 of all its files (`sha256sum -c --ignore-missing SHA256SUMS`); releases published before this file was added do not have it.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               a project and its files packed into one .eh3d archive and unpacked
│   ├── browse.rs                                the list of files of the window that opens a file
│   ├── cli_text.rs                              the help and the sentences of the command line in the eight languages
│   ├── fab_cli.rs                               the fabrication commands of the command line
│   ├── fab_text.rs                              the sentences of local manufacture in the eight languages
│   ├── fab_window.rs                            the section of local manufacture of the window, no screen needed
│   ├── fabrication.rs                           local manufacture: branches, package by profile, signature and results
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── gui_main.rs                              the window as a program of its own, without a console on Windows
│   ├── history.rs                               what was done with the projects, newest first
│   ├── install.rs                               the programs installed from the releases, one folder per version
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── launch.rs                                starting a program and starting it again when it fails
│   ├── limit.rs                                 files read with a size limit and a code for each refusal
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── project.rs                               the project list: its files with kind and SHA-256
│   ├── recent.rs                                the list of recent projects, newest first
│   ├── registry.rs                              the programs of the suite, found by their manifests
│   ├── releases.rs                              the published versions, checked against the signed record of a release
│   ├── settings.rs                              the settings of launcher.cfg: language, restarts and window size
│   ├── shot.rs                                  the picture mode of the window (--shot): its arguments, read and checked without a screen
│   ├── sshsig.rs                                the check of the OpenSSH signature of the release key
│   ├── store.rs                                 the part of the window about published versions and installed programs
│   ├── updater.rs                               the calls to EH3D-UPDATER (only with updater = FULL_PATH)
│   └── window.rs                                the state of the window, no screen needed: programs, projects, files and launching
├── tests/
│   ├── fabrication.rs                           tests of local manufacture, against eh3d-project when it is named
│   ├── launcher.rs                              tests of the library and the command line
│   ├── project_archive.rs                       tests of the archive project, the history and the command line
│   ├── releases.rs                              tests of the published versions and the installation, against a server of this computer
│   ├── read_limit.rs                            tests of the size limit of the files that are read
│   ├── shot_sample.rs                           tests of the samples in the window of a picture
│   └── reqs.rs                                  tests of the register of requirements
├── examples/
│   ├── workspace/                               sample manifests of programs of the suite, to show in the window of a picture
│   └── demo/                                    a sample project list with three files and their checksums
├── docs/
│   ├── architecture.json                        data of the Architecture picture
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   └── structure.json                           data of the Repository Structure picture
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
└── launcher.cfg.example                         every setting of launcher.cfg with its default
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* The window is written and its logic is tested, but it has not been looked at on a screen yet.
* It has not been tried on a machine nor with a collection of real files, and it has had no independent review.
* It does not discover machines on the network yet and does not update anything by itself (checking and installing are asked for by a person; EH3D-UPDATER updates the server and its nodes); the installation from real releases has not been tried yet. The project is a `.eh3d` archive worked on in the folder beside it; no other program of the suite has been tried with an archive written by the launcher, and it has been tried only with invented files. A `.eh3dlist` is a JSON file that only points at the files.

**Next**

* Discover the machines of the workshop on the network and try the installation from the published releases on each system.
* Look at the window on a screen of each system and adjust what is found.
* Try it with real files and with the other programs of the suite.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): the project container and the shared types of the suite
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): the updater of the suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): the drilling program
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): the contour milling program
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): the window of the Bungard machines
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): the machine control program

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.
* [Architecture and structure data](docs/architecture.json): the data the two pictures are drawn from.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
