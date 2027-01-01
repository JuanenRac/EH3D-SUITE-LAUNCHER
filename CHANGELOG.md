# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.2.0] - Safer updates, installs and locks

**Updates and installs:** a hung updater is stopped, a cut unpacking or installation does not block the next one and an older version is announced before it is installed.

**What is told:** archives changed after unpacking, unknown settings and programs that could not be checked.

### Fixed

- **The register, the scope and the manifest say what the program does:** the call of the updater from the window is listed as done, what is written to disk is complete and the manifest no longer calls the project list `.eh3dproj`.
- **An updater that hangs is stopped** after `updater_timeout_s` (`launcher.cfg`, one hour by default), and only the end of what it writes is kept.
- **`install` says when it would go back** to a published version older than the installed one.
- **A cut unpacking no longer blocks the next one:** a folder that is not there yet is written under a temporary name and renamed when it is complete.
- **The window warns as it opens an archive that was changed since its folder was written,** not only when the project is verified or a program is started.
- **A long save keeps its lock:** the lock of a project is renewed while its owner works, and a run only removes the lock that it made.
- **A cut installation leaves less behind:** the unpacked files are flushed to disk before the version folder gets its name, and abandoned staging folders are removed at the next installation.
- **A key of `launcher.cfg` that nothing reads is told with its line** (in the command line and in the window) instead of being ignored in silence.
- **The window tells when a check could not ask:** it no longer shows only "new versions: 0"; the number of programs not checked is said and marked as a problem.

## [0.1.9] - Project files, installed versions and safer installs

### Fixed

- **`launch` starts the newest version:** an installed version newer than the build of the workspace wins (the build when both are the same).
- **`install` no longer says "installed" for a folder without its program:** it says so and, with `--yes`, moves the folder to `.trash` and installs again.
- **EH3D-PHOENIX-3DP is among the known programs:** its new versions are seen and a build of it is launched.
- **The eight README files no longer offer macOS downloads,** which are not built at present.
- **The workflows also run for changes of documents** (the tests read them) and build what `Cargo.lock` says (`--locked`).
- **A work zero of an archive that is not two numbers is refused:** it was read as 0, 0, which the next save wrote. An archive with no work zero still reads as 0, 0.
- **Opening an archive that fails half way takes back the files it wrote,** so that it can be tried again (a cut of the power can still leave them).
- **Saving over a project list that is a link writes where the link points** and keeps the link; a link to a file of another kind is refused.
- **The window says when the record of installations cannot be written.**
- **`list` uses the `workspace` of `launcher.cfg`** before the folder above.
- **The note after installing a new version also names the settings files** (`.cfg`, `.ini`, `.conf`) that the new version has with other contents.

### Added

- **A note of the files left behind after installing a new version** (command line and window): what you added beside the previous version stays there and is named. Nothing is copied or moved.

## [0.1.8] - Pending changes of the launcher

### Added

- **A picture of the window in the README**, in the eight languages, written by the picture mode (`--shot`) of the published program.

### Changed

- **The workflows are checked with zizmor** (advice below high severity), and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6, the version the program is already built against.

### Added

- **Retiring an installed version** (`retire NAME VERSION --yes`, or the button of the window and its question): the folder of the version is moved to `.trash` inside the install folder. Nothing is deleted, only a version folder inside the install folder is moved, and not the one that is running.
- **A record of installations** (`installs`, kept in `installs.txt`): what was installed and retired, with the version and the folder.
- **Update from the window** (`update NAME --yes`, or the button beside a program and its question): runs `eh3d-updater --cli update <project>` and shows what it told. It is offered only with `updater = FULL_PATH` in `launcher.cfg` (none by default). Tried with a stand-in program, not with the real updater; the window has not been looked at on a screen.

## [0.1.7] - Results without a signature are refused and factory packages from the launcher

### Security

- **Results without a verified signature are always refused** when they are imported: the option `--accept-unsigned` and the box of the window are gone. A `launcher.cfg` that has such a line is still read, and the line has no effect.

### Fixed

- **The tests of the releases no longer fail on a loaded computer:** their local fake server is given 60 seconds instead of 5; what they check is the same.

### Added

- **The published versions of the programs** (`updates`, and a section of the window): which programs have a new release and which are not installed. The check over the network is off by default; `check_updates = on` in `launcher.cfg` turns it on (the window also has a box for the session).
- **Installation from the releases** (`install NAME --yes`, or the Install button and its question): only with the signed record of the release (`eh3d-release.json` and `eh3d-release.json.sig`, the key and the format EH3D-BUNGARD-GUI checks) and the size and SHA-256 it gives; anything missing or different installs nothing, and file names with folders are refused. Each version goes into its own folder (`install_dir`, by default the folder `apps` of the launcher); no installer is run and no file is replaced.
- **Local manufacture, with no server** (`fabrication list|profiles|export|sign|import`, and a section of the window): for a `.eh3d` project, its branches of manufacture, a new signed package for a factory by profile, the signature of the project and the import of the results that come back, through the same functions as `eh3d-project` of EH3D-COMMON 0.5.4, which the tests compare byte for byte (the identifier of each release is random). Nothing is written before it has been shown, and results that no given public key stands behind are refused: there is no option that takes them without a signature. Tried with made-up projects only; the section of the window has not been looked at on a screen.
- **Installed programs** (`installed`, and a section of the window): they are listed and started; `launch NAME` starts the newest installed one when the workspace has none built.

## [0.1.6] - Stricter reading of .eh3d project files

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Security

- **`.eh3d` project files are read more strictly:** this version is built with EH3D-COMMON 0.5.3, so the checks of a project file and the reading of it always apply to the same content. Update to this version.

## [0.1.5] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Changed

- **The job inside a `.eh3d` project has the format of a `.eh3dproj` project:** `manufacturing/project.json` now holds `format_version`, `id` (UUID version 7), `name`, `created`, `modified`, `units`, `zero_piece`, `layers` (`path`, `kind`, `name`), `tools`, `toolpaths`, `fiducials` and `notes`, and no `manufacturing.json` or checksum of a layer is written beside them. The shorter form of 0.1.4 is still read and is turned into the full one by the next `save`; what another program put there (members, tools, tool paths, files) is kept, `modified` moves only when something of the job changes, and a job of a newer major version is not written over. A new project gets a UUID version 7.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places). The term the suite already used most was taken; no native speaker reviewed it.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.1.4] - A project as one file with its layers and history

### Added

- **The project of the launcher is an archive with its files (`SLCH-026`):** `new-project FILE.eh3d NAME` writes a new `.eh3d` project with an empty job and its working folder `NAME_files`; `add-layer` and the new `remove-layer` work on the archive and save it at once, and a file from another folder is copied into the working folder first (never over another one). In the window a name with no extension is now an archive, and the archive (not the list inside its folder) is what is remembered.
- **`save FILE.eh3d` writes the working folder back into the archive:** only the branch `manufacturing/` is written, what it says of each file (kind, name and any other field) is kept and every other branch stays. A file that changed in the folder is refused unless `--accept-changes` records it, a missing file is always refused, and a job that another program changed since the folder was written is not written over unless `--replace-job` asks for it. `verify` and `info` say whether the folder and the archive hold the same job, and the window has the buttons to save and does not start a program with the project while there is something unsaved.
- **A project made by another program, with no job yet, opens as an empty project.**
- **Recent projects and history:** `recent remove FILE` and `recent clear` (and the menu of each entry in the window) take projects out of the list without touching them, an entry whose file is gone is marked as missing, and `history [PROJECT]` (and a section of the window) shows what was done with the projects, newest first, kept in `history.txt` in the folder of the launcher (at most 500 lines).
- **The command line speaks the eight languages:** its help, its results and its refusals come in the language of `launcher.cfg` or of the system; the reasons that come from the library stay in English. `info PROJECT` shows the name, the files and the work zero.

### Fixed

- **A damaged project ends with 1, not 2:** the exit code was guessed from the words of the reason, so a project list with a path that leaves the project ("must be a relative path") was reported as a wrong use of the command line. The code now comes from the kind of failure: 1 for the work (also a damaged list or archive, told as such), 2 only for the command line.
- **`--help` and `-h` after a command show the help** (they were taken as a file name), the help lists every command with its arguments and the exit codes, and an option or an argument that a command does not have is refused with 2 instead of being ignored.
- Packing the list of the working folder of an archive no longer nests its files under `layers/layers/`.

## [0.1.3] - Current shared library and checksum list

- This release is built against EH3D-COMMON v0.5.0.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.

### Fixed

- The documentation matches the code and the releases: the window is built by the release workflow and has not been looked at on a screen, and a download is listed in `eh3d-release.json` and signed.

## [0.1.2] - Open a project archive as a project

### Added

- **A project archive is opened as a project (`SLCH-026`):** `eh3d-launcher open FILE.eh3d` and the open dialog of the window (which now lists `.eh3d` besides `.eh3dlist`) unpack the archive beside itself into `NAME_files` the first time and work on the project list there, which is remembered in the recent projects; a second opening gives the list that is there and never writes over a file that was changed in the folder, a folder that holds files with no list stops it with nothing overwritten, and a name that is not `.eh3d`, a missing file or a file that is not an archive is refused. The creation of a new project still asks for `.eh3dlist`. Four new tests (three in `tests/archive.rs`, one of the window); tried with invented files only; the programs of the suite still do not start from the archive.

### Changed

- **Opening a project archive never writes through a link:** the working folder of an archive (`NAME_files` beside it) and every folder and file of the way to a file of the job are looked at without following links, and the archive is refused, with nothing written, when one of them is a symbolic link or a junction (also a dangling one); each file is created new, never over another. A link put in that place could send the layers and the project list to another folder of the person. New test of the check on a folder with links (Unix).

- Documentation: the Interfaces section of the eight READMEs lists the commands again (it showed a copy of the file tree), the descriptions of launch.rs, project.rs, recent.rs and registry.rs are real, and the quick start says that EH3D-COMMON must be cloned beside the repository

- The README now starts with the name and e-mail of the author.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.
- The third-party notices list every dependency of this version again.

- A packed project with a name that carries a drive letter or a colon is refused on every system, not only on Windows.

- The workflows fetch EH3D-COMMON beside the repository, which the project files need to build.

## [0.1.1] - A project can be packed with its files into one .eh3d archive and unpacked

- **The exit codes follow the one convention of the suite (changes exit codes):** an unknown command, or something a command needs that is missing, now ends with 2 (it was 1, like every error); a failure of the work, such as a file that cannot be read, stays 1. The supervision does not start again a program that ends with 1 or 2, as before, which now reads a check that was not passed or a failure (1) and a wrong use (2). The README files in the eight languages say the codes and a new test checks them. Checked with the tests of the command line only.

- **A project as one archive that holds its files:** `eh3d-launcher pack FILE.eh3dlist OUT.eh3d` puts the project list and its files into a new `.eh3d` project of the suite, in its branch `manufacturing/` (`project.json` and the files under `layers/`, with the kind of each as the manufacturing programs read it: copper, solder mask, silkscreen, paste, outline, drill or other), and `eh3d-launcher unpack FILE.eh3d DIR` writes the files out under `DIR/layers/` with a new `project.eh3dlist` that has their checksums and the work zero (`src/archive.rs`, requirement `SLCH-026`). The files are checked against their SHA-256 before anything is packed (a missing, changed or checksum-less file stops it), an existing archive or file is never overwritten, a name in an archive that would leave the folder stops the unpacking before the first file is written, and the files that are read back are the same bytes. The `.eh3dlist` stays the working file and the programs of the suite do not start from the archive yet. With 6 tests in `tests/archive.rs` and 2 in the module; tried with invented files only; `eh3d-project` of EH3D-COMMON is a new path dependency.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).

## [0.1.0] - Maintenance updates

- **A layer that differs only in case from one in the project is refused (fix):** `add-layer` and the window added `TOP.gtl` beside `top.gtl` and said the project had one file more, and the next reading dropped it, as the reading takes the two for one file, so the next change wrote the list without it. 1 new test.

## [0.0.9] - Third-party notices in every package

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

## [0.0.8] - A work zero that is not a number is refused and project files are written safely

- **A work zero that is not a number is refused (fix):** it was read as 0 and the next change of the project wrote that 0 over what the file held. A project list without `zero` still has the origin; one with it needs a number for `x` and for `y`, and the error says which is missing. A zero that is not finite is not written either.
- **A layer is hashed before the project list is locked (fix):** hashing a large file could take longer than the ten seconds after which a lock is taken to be abandoned, so a second run could write the list at the same time. Under the lock the list is only read, checked and written; a file that changed after it was hashed is not added. Three new tests.
- **The first project of a new installation is remembered (fix):** when the folder of the launcher was not there yet, `new-project`, `recent add` and opening a project in the window ended with an error on the lock of the recent list.
- **A temporary file of its own for every write (fix):** two writes of the same file at once shared one temporary name and could mix their text, and a file of the person with that name was lost.
- **A damaged list of layers is no longer written over (fix):** a project file whose `layers` was not a list was read as a project with no layer, so adding one wrote the file without what it held. It is now an error and the file is left as it is. One new test.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.7] - Behaviour tests of the launcher and its eight languages

- **Behaviour tests at the exact edge:** `tests/behaviour.rs` adds 85 deterministic tests without changing the behaviour: every bound of the settings (window, restarts, wait, size limit of the files) tested on both sides, the size limit of what is read to the byte, the file browser, the arguments of the window and of the pictures, the words of the eight languages, the restart policy (the wait doubles and stops at thirty seconds, a crash is given up on), the workspace of the configuration, the manifests of the programs, the list of recent projects and the project list (damaged files, reserved names, case-only duplicates, safe writing without lock or temporary files).
- **The README says the maturity of the manifest:** the badge and the Maturity row of the eight READMEs read functional, as the manifest does, and the check of the status lights now fails when they differ.
- **A program started with `--start` is not started again after a crash:** the supervision of `launch` leaves a program that begins its job by itself (`--start`, `--start-real`) alone when it dies, because starting it again would begin the job again on a machine that may be in the middle of it.
- **A simulated program that crashes (`launch::sim`):** the supervision now takes the start of the program and the wait as two things handed in (`supervise_with`; `supervise` gives it the real ones and behaves as before), so a script of runs (an exit code, a crash, a signal or a failure to start) and a clock that only writes the waits down can drive it with no process and no time. Nine new tests (128 in all) cover a clean exit, a crash that recovers, a program that keeps crashing and is given up on, the errors of use that are never started again, a signal, a program that cannot be started, the wait doubling up to thirty seconds and 40 seeded campaigns. It has only run on a computer: no real program of the suite was supervised this way.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`SLCH-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.

## [0.0.6] - Size-limited file reads and a picture mode for the window

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The files it reads have a size limit:** the manifests of the repositories and the list of recent projects are read (command line and window) only when they are not larger than the new key `max_file_mib` of `launcher.cfg` (16 MiB by default, 1 to 1024, listed in `launcher.cfg.example`, which a test keeps equal to the defaults), and `launcher.cfg` itself up to 1 MiB, never reading more than one byte past the limit. A refusal starts with a code that does not change (`file_too_large`, `file_unreadable`, `file_not_text`) followed by the file name: a manifest that is too big is skipped like any damaged one, `eh3d-launcher recent` ends with the code, and the window starts with an empty list. New functions `registry::discover_with_limit`, `read_manifest_with_limit` and `recent::load_with_limit`, `load_checked`, `add_with_limit`; the old ones use the default limit. Tests in `tests/read_limit.rs`.
- Update the SHA-256 library to its newer version.
- **A picture mode for the window:** `eh3d-launcher-gui --shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and, from `--open`, a folder of programs and a project list, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window starts from the default settings, reads no `launcher.cfg` and keeps its list of recent projects only in memory in this mode (nothing of the person's files is read or written, and the paths show as they were given), the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments. The arguments are read by plain code with its tests, and `examples/` holds a sample folder of programs and a sample project list that the pictures show.
- Update the PNG decoder that reads the window icon to its newer version.

## [0.0.5] - The window with recent projects, layers and the launcher of the suite programs

- **A window:** built with the `gui` feature (egui, the look the other programs of the suite share), program `eh3d-launcher-gui`, which opens without a console on Windows. It lists the recent projects, opens or creates a project, adds and removes its files with the same checks as the command line, verifies the files, lists the programs of the suite and starts each one (with the file of the project as its argument when the person wants), in the eight languages. A program runs on its own thread, so the window keeps answering, and every error is the message of the library.
- **Settings in `launcher.cfg`:** `language`, `max_restarts`, `backoff_ms`, `window_width` and `window_height` (limits checked, a bad line is an error that names it); `launcher.cfg.example` lists every key with its default. The command line reads the restart settings too.
- **One implementation for the command line and the window:** creating a project, adding and removing a file, finding a program by name and the checks before a program is started are functions of the library that both use; the state and the actions of the window live in a module with tests and the screen only draws them.
- **Release binaries workflow:** builds the command line and the window for Windows (64 and 32 bits), Linux and macOS, with their hashes and attestations; the CI also runs the lints with the `gui` feature.
- **The validation job is the shared one of the documentation hub:** the checks of the manifest, the documents and the pictures run through the reusable workflow, fixed to a full commit of EH3D-DOCS whose actions are pinned by commit.
- **A layer path is checked harder:** `.`, a name that Windows refuses (`CON`, `AUX`, `COM1`...) and a part that ends in a dot or a space are refused, and two layers that differ only in case are one.
- **The recent list keeps full paths and `recent add` needs the file to exist:** the same file is not listed twice under two spellings.
- **Two runs at the same time do not lose a change:** `recent` and `add-layer` hold a lock file while they read, change and write.
- **A layer is hashed in blocks of 64 KiB** instead of being read whole.
- **A program ended by a signal is not a failure:** `launch` says it was ended by a signal and does not report that it failed.
- **The commands of the README are run by a test.**

## [0.0.4] - Audit fixes, the new reading limits, tests and the application icon

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **Safer files and options:** the project list and the recent list are written through a temporary file, a manifest with a byte order mark is read, and `--workspace` after `--` is left to the program that is started.
- **`launch` starts only what it should:** it runs only the known programs of the suite, from the folder named by `workspace` in `launcher.cfg` (not the current directory), and refuses a binary name with separators or dots; the refusal is written in the eight languages.
- **`verify` is honest:** a layer with no checksum is reported as not verified instead of "unchanged".
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **More tests:** how files are told apart, the versions that are compared, the list of recent projects, and the project files that are damaged or hold files outside their folder.

## [0.0.3] - Reusable validation and CI hardening

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **The shared validation job:** the repository calls the reusable validation workflow of the documentation hub instead of carrying its own copy of the steps.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions and the Cargo dependencies.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).
- **More tests:** the project list is checked with paths that climb out of the folder, file names with two dots, a byte order mark and the first format; the manifests, the list of recent projects, the restarts of a program that crashes and every command of the command line. A path in the first format of the project list is now checked like any other, and a file name with two dots no longer makes a saved project unreadable, a byte order mark is skipped, and a name of a program in Cargo.toml followed by a comment is read.

## [0.0.2] - Projects in .eh3dlist, programs found by the name of their binary and no restart of a program that was ended on purpose

- **The project list is `.eh3dlist`:** the file this program writes no longer shares the extension `.eh3dproj` with the archive of EH3D-COMMON. `new-project` asks for `.eh3dlist`, the old files are still read, and an archive of EH3D-COMMON given by mistake is told apart with a clear message.

- **The programs are found by the name of their binary:** the `[[bin]]` names of the `Cargo.toml` of each repository are tried first, so `eh3d-camdebug`, `eh3d-isocam`, `eh3d-pnp` and the rest are found and started.
- **A program the operator ended on purpose is not started again:** only a crash is repeated, not a signal or an exit code 1 or 2.

## [0.0.1] - The programs of the suite found by their manifests, started and kept alive, and the project file

- **The registry:** the EH3D repositories of a folder are read by their `eh3d.project.json`; a damaged or foreign manifest is reported with its reason and does not stop the rest; a built program is found in `target/release` before `target/debug`.
- **The launcher:** a program that fails is started again up to two times with a doubling wait; one that ends well runs once.
- **The project file:** name, files with kind and SHA-256, work zero; paths that leave the project are refused, the first format is migrated and a file that changed or went missing is reported by `verify`.
- **Recent projects:** the last ten, without repeats; a damaged list is an empty list, not an error.
- **The command line** `eh3d-launcher` with `list`, `launch`, `new-project`, `add-layer`, `verify` and `recent`.
- **15 tests** run on a computer, with damaged input.
