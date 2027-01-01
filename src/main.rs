// =============================================================================
// EH3D-SUITE-LAUNCHER - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-SUITE-LAUNCHER - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

use eh3d_suite_launcher::archive::{self, Allow, Problem};
use eh3d_suite_launcher::cli_text::{help, syntax, Say, EXIT_FAILURE, EXIT_USAGE};
use eh3d_suite_launcher::fab_cli;
use eh3d_suite_launcher::history::{self, Action};
use eh3d_suite_launcher::install::{self, Installed};
use eh3d_suite_launcher::lang::{fill, Lang, Msg as Word};
use eh3d_suite_launcher::launch::{
    configured_workspace, data_dir, message, resolve, supervise, Msg, CONFIG_FILE,
};
use eh3d_suite_launcher::project::{self, Project};
use eh3d_suite_launcher::recent;
use eh3d_suite_launcher::registry::{
    discover_with_limit, find_binary, find_module, is_newer, KNOWN_PROGRAMS,
};
use eh3d_suite_launcher::releases::{self, Channel, State};
use eh3d_suite_launcher::settings::Settings;
use eh3d_suite_launcher::updater;
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Why a command did not do its work.
enum Fail {
    /// The command line was used wrongly (exit code 2).
    Usage(String),
    /// The work failed (exit code 1).
    Work(String),
}

impl From<String> for Fail {
    fn from(why: String) -> Fail {
        Fail::Work(why)
    }
}

/// The language of the command line: the one of `launcher.cfg`, or the one of the system.
fn lang() -> Lang {
    Settings::load(&data_dir())
        .ok()
        .and_then(|s| s.language)
        .unwrap_or_else(Lang::from_env)
}

/// The size limit of the manifests and of the lists of the launcher: `max_file_mib` of `launcher.cfg`.
fn max_bytes() -> Result<u64, String> {
    Ok(Settings::load(&data_dir())?.max_file_bytes())
}

/// The arguments of one command: its options taken out and the rest counted.
struct Args<'a> {
    command: &'a str,
    rest: Vec<String>,
    lang: Lang,
}

impl Args<'_> {
    fn flag(&mut self, name: &str) -> bool {
        match self.rest.iter().position(|a| a == name) {
            Some(i) => {
                self.rest.remove(i);
                true
            }
            None => false,
        }
    }

    fn needs(&self) -> Fail {
        Fail::Usage(Say::Needs.say(self.lang, &[self.command, syntax(self.command)]))
    }

    /// Exactly `n` arguments, none of them an option that the command does not have.
    fn exactly(&self, n: usize) -> Result<&[String], Fail> {
        self.between(n, n)
    }

    fn between(&self, low: usize, high: usize) -> Result<&[String], Fail> {
        if let Some(option) = self.rest.iter().find(|a| a.starts_with("--")) {
            return Err(Fail::Usage(Say::UnknownOption.say(self.lang, &[option])));
        }
        if self.rest.len() < low {
            return Err(self.needs());
        }
        if let Some(extra) = self.rest.get(high) {
            return Err(Fail::Usage(Say::Extra.say(self.lang, &[extra])));
        }
        Ok(&self.rest)
    }
}

/// Reads a project list; a file that is there and cannot be understood is a damaged project.
fn load_list(file: &str, lang: Lang) -> Result<Project, Fail> {
    let path = Path::new(file);
    Project::load(path).map_err(|e| {
        let other_format = std::fs::read(path).is_ok_and(|b| b.starts_with(b"PK"));
        if path.is_file() && !other_format {
            Fail::Work(fill(Word::Damaged.tr(lang), &[&e]))
        } else {
            Fail::Work(e)
        }
    })
}

/// Reads an archive; a file that is there and cannot be understood is a damaged project.
fn look(file: &str, lang: Lang) -> Result<archive::Contents, Fail> {
    let path = Path::new(file);
    archive::check(path).map_err(|e| {
        if path.is_file() {
            Fail::Work(fill(Word::Damaged.tr(lang), &[&e]))
        } else {
            Fail::Work(e)
        }
    })
}

/// Before an archive is worked on: it and the list of its working folder, when there is one, can be read.
fn sound(file: &str, lang: Lang) -> Result<(), Fail> {
    look(file, lang)?;
    let list = archive::working_list(Path::new(file));
    if list.is_file() {
        load_list(&list.to_string_lossy(), lang)?;
    }
    Ok(())
}

fn problem(p: &Problem, lang: Lang) -> Fail {
    Fail::Work(p.text(lang))
}

/// Writes a line of the history; a history that cannot be written does not undo what was done.
fn log(lang: Lang, action: Action, project: &str, detail: &str) {
    let full = recent::canonical(project).unwrap_or_else(|_| project.to_string());
    let written = max_bytes().and_then(|max| {
        history::add(
            &data_dir().join(history::HISTORY_FILE),
            action,
            &full,
            detail,
            max,
        )
    });
    if let Err(e) = written {
        eprintln!("{}", Say::Note.say(lang, &[&e]));
    }
}

fn remember(file: &str) -> Result<(), String> {
    recent::add_with_limit(&data_dir().join("recent.txt"), file, max_bytes()?).map(|_| ())
}

fn notes(lang: Lang, notes: &[String]) {
    for n in notes {
        eprintln!("{}", Say::Note.say(lang, &[n]));
    }
}

fn run(mut args: Vec<String>) -> Result<(), Fail> {
    let lang = lang();
    // what comes after `--` belongs to the program that is started
    let own = args.iter().position(|a| a == "--").unwrap_or(args.len());
    let asks_help = args[..own].iter().any(|a| a == "--help" || a == "-h");
    if args.is_empty() || args[0] == "help" || asks_help {
        println!("{}", help(lang));
        return Ok(());
    }
    let cmd = args.remove(0);
    // a file that cannot be understood is refused by the command that reads it
    for (line, key) in Settings::load(&data_dir()).unwrap_or_default().ignored {
        eprintln!("{}", Say::Ignored.say(lang, &[&line.to_string(), &key]));
    }
    let mut a = Args {
        command: &cmd,
        rest: args,
        lang,
    };
    match cmd.as_str() {
        "list" => list(a),
        "launch" => launch(a),
        "updates" => {
            a.exactly(0)?;
            updates(lang)
        }
        "installed" => {
            a.exactly(0)?;
            installed_command(lang)
        }
        "install" => install_command(a),
        "retire" => retire_command(a),
        "installs" => {
            a.exactly(0)?;
            installs_command(lang)
        }
        "update" => update_command(a),
        "fabrication" => fab_cli::run(a.rest, lang).map_err(|f| {
            if f.usage {
                Fail::Usage(f.why)
            } else {
                Fail::Work(f.why)
            }
        }),
        "new-project" => {
            let args = a.exactly(2)?;
            let (file, name) = (&args[0], &args[1]);
            if archive::is_archive(Path::new(file)) {
                archive::create(Path::new(file), name)?;
            } else {
                project::create_file(file, name)?;
            }
            remember(file)?;
            log(lang, Action::Created, file, "");
            println!("{}", Say::Written.say(lang, &[file]));
            Ok(())
        }
        "add-layer" => {
            let args = a.exactly(2)?;
            let (file, layer) = (&args[0], &args[1]);
            let count = if archive::is_archive(Path::new(file)) {
                sound(file, lang)?;
                let saved = archive::add_file(Path::new(file), Path::new(layer))
                    .map_err(|p| problem(&p, lang))?;
                notes(lang, &saved.notes);
                saved.files
            } else {
                load_list(file, lang)?;
                project::add_layer_to_file(Path::new(file), Path::new(layer))?
            };
            log(lang, Action::Added, file, layer);
            println!("{}", Say::Added.say(lang, &[layer, &count.to_string()]));
            Ok(())
        }
        "remove-layer" => {
            let args = a.exactly(2)?;
            let (file, layer) = (&args[0], &args[1]);
            let count = if archive::is_archive(Path::new(file)) {
                sound(file, lang)?;
                let saved =
                    archive::remove_file(Path::new(file), layer).map_err(|p| problem(&p, lang))?;
                notes(lang, &saved.notes);
                saved.files
            } else {
                load_list(file, lang)?;
                project::remove_layer_from_file(Path::new(file), layer)?
            };
            log(lang, Action::Removed, file, layer);
            println!("{}", Say::Removed.say(lang, &[layer, &count.to_string()]));
            Ok(())
        }
        "save" => {
            let allow = Allow {
                changed_files: a.flag("--accept-changes"),
                replace_job: a.flag("--replace-job"),
            };
            let file = &a.exactly(1)?[0];
            sound(file, lang)?;
            let saved = archive::save(Path::new(file), allow).map_err(|p| problem(&p, lang))?;
            notes(lang, &saved.notes);
            log(lang, Action::Saved, file, "");
            println!(
                "{}",
                fill(Word::Saved.tr(lang), &[file, &saved.files.to_string()])
            );
            Ok(())
        }
        "pack" => {
            let args = a.exactly(2)?;
            let (list, out) = (&args[0], &args[1]);
            load_list(list, lang)?;
            let (count, told) = archive::pack(Path::new(list), Path::new(out))?;
            notes(lang, &told);
            log(lang, Action::Packed, out, list);
            println!("{}", Say::Packed.say(lang, &[&count.to_string(), out]));
            Ok(())
        }
        "unpack" => {
            let args = a.exactly(2)?;
            let (file, dir) = (&args[0], &args[1]);
            look(file, lang)?;
            let (list, count) = archive::unpack(Path::new(file), Path::new(dir))?;
            log(lang, Action::Unpacked, file, dir);
            println!(
                "{}",
                Say::Unpacked.say(lang, &[&count.to_string(), &list.display().to_string()])
            );
            Ok(())
        }
        "open" => {
            let file = &a.exactly(1)?[0];
            if archive::is_archive(Path::new(file)) {
                sound(file, lang)?;
            }
            let (list, count, fresh) = archive::open(Path::new(file))?;
            remember(file)?;
            log(lang, Action::Opened, file, "");
            let say = if fresh { Say::Unpacked } else { Say::There };
            println!(
                "{}",
                say.say(lang, &[&count.to_string(), &list.to_string_lossy()])
            );
            if !fresh {
                let state = archive::status(Path::new(file))?;
                if state.archive_changed {
                    let why = Problem::ArchiveChanged(PathBuf::from(file)).text(lang);
                    eprintln!("{}", Say::Note.say(lang, &[&why]));
                } else if state.unsaved {
                    let why = fill(Word::Unsaved.tr(lang), &[file]);
                    eprintln!("{}", Say::Note.say(lang, &[&why]));
                }
            }
            Ok(())
        }
        "verify" => verify(&a.exactly(1)?[0], lang),
        "info" => info(&a.exactly(1)?[0], lang),
        "recent" => recent_command(a),
        "history" => {
            let file = a.between(0, 1)?.first();
            let mut entries = history::load(&data_dir().join(history::HISTORY_FILE), max_bytes()?)?;
            if let Some(file) = file {
                let full = recent::canonical(file).unwrap_or_else(|_| file.clone());
                entries = history::of_project(&entries, &full);
            }
            for e in &entries {
                println!("{}", e.text(lang));
            }
            if entries.is_empty() {
                println!("{}", Word::NoHistory.tr(lang));
            }
            Ok(())
        }
        other => Err(Fail::Usage(Say::UnknownCommand.say(lang, &[other]))),
    }
}

fn list(mut a: Args) -> Result<(), Fail> {
    let all = a.flag("--all");
    let mut ws = None;
    if let Some(i) = a.rest.iter().position(|x| x == "--workspace") {
        if i + 1 >= a.rest.len() {
            return Err(a.needs());
        }
        ws = Some(PathBuf::from(a.rest.remove(i + 1)));
        a.rest.remove(i);
    }
    a.exactly(0)?;
    let ws = ws
        .or_else(|| env::var_os("EH3D_WORKSPACE").map(PathBuf::from))
        .or_else(|| configured_workspace(&data_dir(), a.lang.code()).ok())
        .unwrap_or_else(|| PathBuf::from(".."));
    let (modules, problems) = discover_with_limit(&ws, max_bytes()?);
    for m in modules.iter().filter(|m| all || m.is_desktop()) {
        let built = if find_binary(m).is_some() {
            Word::Built
        } else {
            Word::NotBuilt
        };
        println!(
            "{:<28} {:<10} {:<12} {:<9} {}",
            m.name,
            m.version,
            m.maturity,
            m.role,
            built.tr(a.lang)
        );
    }
    for p in problems {
        eprintln!("skipped: {p}");
    }
    Ok(())
}

fn launch(mut a: Args) -> Result<(), Fail> {
    // what is started comes from the folders of the configuration file only: not from the current directory, the command line or the environment
    let code = a.lang.code();
    let config = data_dir();
    // only the options before `--` are the launcher's: the rest belongs to the program that is started
    let split = a
        .rest
        .iter()
        .position(|x| x == "--")
        .unwrap_or(a.rest.len());
    let passed: Vec<String> = a.rest.split_off(split).into_iter().skip(1).collect();
    if a.rest.iter().any(|x| x == "--workspace") {
        return Err(Fail::Work(message(
            Msg::NoWorkspace,
            code,
            &config.join(CONFIG_FILE).display().to_string(),
        )));
    }
    let name = a.exactly(1)?[0].clone();
    let (program, bin) = find_program(&config, &name, code)?;
    let out = supervise(&bin, &passed, Settings::load(&config)?.policy())?;
    if out.signalled {
        // the operator (or the system) ended it: that is not a failure and it is not started again
        eprintln!("{}", Say::Signal.say(a.lang, &[&program]));
        return Ok(());
    }
    if out.gave_up {
        let last = out
            .last_code
            .map_or_else(|| "-".to_string(), |c| c.to_string());
        return Err(Fail::Work(
            Say::GaveUp.say(a.lang, &[&program, &out.runs.to_string(), &last]),
        ));
    }
    Ok(())
}

/// The program to start for `name`: the newest of the one built in the workspace and the one installed from the releases (the built one when both are the same version).
fn find_program(config: &Path, name: &str, code: &str) -> Result<(String, PathBuf), Fail> {
    let built = configured_workspace(config, code).and_then(|ws| {
        let (modules, _) = discover_with_limit(&ws, max_bytes()?);
        let module = find_module(&modules, name)
            .ok_or_else(|| format!("{name}: no such program in {}", ws.display()))?;
        let bin = resolve(module, &ws, code)?;
        Ok((module.name.clone(), bin, module.version.clone()))
    });
    let root = Settings::load(config)?.install_root(config);
    let installed = install::newest(&root, name);
    match (built, installed) {
        (Ok((repo, bin, version)), Some(found)) if !is_newer(&found.version, &version) => {
            Ok((repo, bin))
        }
        (Ok((repo, bin, _)), None) => Ok((repo, bin)),
        (_, Some(found)) => {
            let bin = install::resolve(&root, &found)?;
            Ok((found.repo, bin))
        }
        (Err(why), None) => Err(Fail::Work(why)),
    }
}

/// The settings, when they allow the network; a refusal that says how to turn it on otherwise.
fn online(lang: Lang) -> Result<Settings, Fail> {
    let settings = Settings::load(&data_dir())?;
    if settings.check_updates {
        Ok(settings)
    } else {
        let file = data_dir().join(CONFIG_FILE).display().to_string();
        Err(Fail::Work(fill(Word::UpdatesOff.tr(lang), &[&file])))
    }
}

/// The version of a program that is on this computer: the newest installed one or the one built in the workspace, whichever is later.
fn version_here(repo: &str, installed: &[Installed], built: &[(String, String)]) -> Option<String> {
    let mut here = installed
        .iter()
        .find(|i| i.repo == repo)
        .map(|i| i.version.clone());
    if let Some((_, v)) = built.iter().find(|(name, _)| name == repo) {
        if here.as_ref().is_none_or(|h| is_newer(v, h)) {
            here = Some(v.clone());
        }
    }
    here
}

/// The programs of the workspace that are built, with their versions; none when no workspace is configured.
fn built_programs(lang: Lang) -> Result<Vec<(String, String)>, Fail> {
    let Ok(ws) = configured_workspace(&data_dir(), lang.code()) else {
        return Ok(Vec::new());
    };
    let (modules, _) = discover_with_limit(&ws, max_bytes()?);
    Ok(modules
        .iter()
        .filter(|m| find_binary(m).is_some())
        .map(|m| (m.name.clone(), m.version.clone()))
        .collect())
}

fn state_word(state: State) -> Word {
    match state {
        State::NotInstalled => Word::StNotInstalled,
        State::Newer => Word::StNewer,
        State::Current => Word::StCurrent,
        State::NoPackage => Word::StNoPackage,
        State::Failed => Word::StFailed,
    }
}

fn updates(lang: Lang) -> Result<(), Fail> {
    let settings = online(lang)?;
    let installed = install::installed(&settings.install_root(&data_dir()));
    let built = built_programs(lang)?;
    let rows = releases::check(&Channel::default(), KNOWN_PROGRAMS, |repo| {
        version_here(repo, &installed, &built)
    });
    let mut failure = None;
    for row in &rows {
        let published = match &row.published {
            Ok(p) => p.version.as_str(),
            Err(why) => {
                failure = Some(format!("{}: {why}", row.repo));
                "-"
            }
        };
        println!(
            "{:<28} {:<10} {:<10} {}",
            row.repo,
            row.installed.as_deref().unwrap_or("-"),
            published,
            state_word(row.state).tr(lang)
        );
    }
    match failure {
        Some(why) => Err(Fail::Work(why)),
        None => Ok(()),
    }
}

fn installed_command(lang: Lang) -> Result<(), Fail> {
    let root = Settings::load(&data_dir())?.install_root(&data_dir());
    let found = install::installed(&root);
    for i in &found {
        println!("{:<28} {:<10} {}", i.repo, i.version, i.dir.display());
    }
    if found.is_empty() {
        println!("{}", Word::NoneInstalled.tr(lang));
    }
    Ok(())
}

fn install_command(mut a: Args) -> Result<(), Fail> {
    let yes = a.flag("--yes");
    let name = a.exactly(1)?[0].clone();
    let lang = a.lang;
    let settings = online(lang)?;
    let root = settings.install_root(&data_dir());
    let app = releases::find_app(&name)
        .ok_or_else(|| message(Msg::UnknownProgram, lang.code(), &name))?;
    let label = releases::platform_label()
        .ok_or_else(|| format!("{}: {}", app.repo, Word::StNoPackage.tr(lang)))?;
    let channel = Channel::default();
    let release = releases::latest(&channel, app.repo).map_err(|e| e.to_string())?;
    let dir = install::version_dir(&root, app, &release.version);
    let shown = dir.display().to_string();
    if install::is_installed(&root, app, &release.version) {
        println!(
            "{}",
            fill(
                Word::InstallDone.tr(lang),
                &[app.repo, &release.version, &shown]
            )
        );
        return Ok(());
    }
    // a folder without its program is not an installed version: it is put aside, when the person says so, and installed again
    if dir.exists() {
        if !yes {
            return Err(Fail::Work(Say::Incomplete.say(lang, &[&shown])));
        }
        let moved = install::set_aside(&root, app, &release.version).map_err(|e| e.to_string())?;
        note_install(lang, Action::Retired, app.repo, &release.version, &moved);
    }
    // the latest published one may be older than what is here (a release that was withdrawn): going back is said
    if let Some(here) = install::later_installed(&root, app, &release.version) {
        println!(
            "{}",
            Say::Older.say(lang, &[app.repo, &release.version, &here])
        );
    }
    if !yes {
        println!(
            "{}",
            Say::Plan.say(lang, &[app.repo, &release.version, &shown])
        );
        return Err(Fail::Work(Say::NeedYes.say(lang, &[])));
    }
    let previous = install::newest(&root, app.repo);
    let done =
        install::install(&channel, app, &release, label, &root).map_err(|e| e.to_string())?;
    note_install(
        lang,
        Action::Installed,
        &done.repo,
        &done.version,
        &done.dir,
    );
    println!(
        "{}",
        fill(
            Word::InstallDone.tr(lang),
            &[&done.repo, &done.version, &done.dir.display().to_string()]
        )
    );
    if let Some(old) = previous {
        let left = install::left_behind(&old.dir, &done.dir);
        if !left.is_empty() {
            let folder = old.dir.display().to_string();
            println!(
                "{}",
                Say::LeftBehind.say(lang, &[&left.join(", "), &folder])
            );
        }
    }
    Ok(())
}

/// Writes a line of the record of installations; a record that cannot be written does not undo what was done.
fn note_install(lang: Lang, action: Action, repo: &str, version: &str, dir: &Path) {
    let written = max_bytes()
        .and_then(|max| history::add_install(&data_dir(), action, repo, version, dir, max));
    if let Err(e) = written {
        eprintln!("{}", Say::Note.say(lang, &[&e]));
    }
}

fn retire_command(mut a: Args) -> Result<(), Fail> {
    let yes = a.flag("--yes");
    let lang = a.lang;
    let args = a.exactly(2)?;
    let (name, version) = (args[0].clone(), args[1].clone());
    let root = Settings::load(&data_dir())?.install_root(&data_dir());
    let app = releases::find_app(&name)
        .ok_or_else(|| message(Msg::UnknownProgram, lang.code(), &name))?;
    let found = install::installed(&root)
        .into_iter()
        .find(|i| i.repo == app.repo && i.version == version)
        .ok_or_else(|| Say::NotInstalled.say(lang, &[app.repo, &version]))?;
    if !yes {
        let dir = found.dir.display().to_string();
        println!("{}", Say::RetirePlan.say(lang, &[app.repo, &version, &dir]));
        return Err(Fail::Work(Say::NeedYesRetire.say(lang, &[])));
    }
    let moved = install::retire(&root, &found).map_err(|e| e.to_string())?;
    note_install(lang, Action::Retired, app.repo, &version, &moved);
    println!(
        "{}",
        fill(
            Word::Retired.tr(lang),
            &[app.repo, &version, &moved.display().to_string()]
        )
    );
    Ok(())
}

fn installs_command(lang: Lang) -> Result<(), Fail> {
    let entries = history::load(&data_dir().join(history::INSTALLS_FILE), max_bytes()?)?;
    for e in &entries {
        println!("{}", e.text(lang));
    }
    if entries.is_empty() {
        println!("{}", Word::NoHistory.tr(lang));
    }
    Ok(())
}

fn update_command(mut a: Args) -> Result<(), Fail> {
    let yes = a.flag("--yes");
    let lang = a.lang;
    let name = a.exactly(1)?[0].clone();
    let config = data_dir().join(CONFIG_FILE).display().to_string();
    let settings = Settings::load(&data_dir())?;
    let limit = std::time::Duration::from_secs(settings.updater_timeout_s);
    let program = settings
        .updater
        .ok_or_else(|| Say::NoUpdater.say(lang, &[&config]))?;
    let repo = updater::repository(&name)
        .ok_or_else(|| message(Msg::UnknownProgram, lang.code(), &name))?;
    if !yes {
        let shown = program.display().to_string();
        println!("{}", Say::UpdatePlan.say(lang, &[&shown, repo]));
        return Err(Fail::Work(Say::NeedYesUpdate.say(lang, &[])));
    }
    let report = updater::run_within(&program, repo, limit)?;
    for line in &report.lines {
        println!("{line}");
    }
    if report.ok {
        println!("{}", fill(Word::Updated.tr(lang), &[repo]));
        Ok(())
    } else {
        Err(Fail::Work(fill(Word::UpdateFailed.tr(lang), &[repo])))
    }
}

/// The sentence of a list of files that are all there.
fn all_there(lang: Lang, name: &str, files: usize, unchecked: &[&str]) -> String {
    if unchecked.is_empty() {
        Say::Verified.say(lang, &[name, &files.to_string()])
    } else {
        // a layer with no checksum cannot be said to be unchanged
        Say::Partly.say(
            lang,
            &[
                name,
                &files.to_string(),
                &unchecked.len().to_string(),
                &unchecked.join(", "),
            ],
        )
    }
}

fn verify(file: &str, lang: Lang) -> Result<(), Fail> {
    let is_archive = archive::is_archive(Path::new(file));
    let list = if is_archive {
        let contents = look(file, lang)?;
        let list = archive::working_list(Path::new(file));
        if !list.is_file() {
            // nothing has been unpacked: what the archive holds is what was checked when it was read
            println!(
                "{}",
                all_there(lang, &contents.name, contents.files.len(), &[])
            );
            return Ok(());
        }
        list
    } else {
        PathBuf::from(file)
    };
    let root = list
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let p = load_list(&list.to_string_lossy(), lang)?;
    let problems = p.verify(root);
    if !problems.is_empty() {
        return Err(Fail::Work(problems.join("\n")));
    }
    println!(
        "{}",
        all_there(lang, &p.name, p.layers.len(), &p.unchecked())
    );
    if is_archive {
        let state = archive::status(Path::new(file))?;
        if state.archive_changed {
            return Err(problem(&Problem::ArchiveChanged(PathBuf::from(file)), lang));
        }
        if state.unsaved {
            return Err(Fail::Work(fill(Word::Unsaved.tr(lang), &[file])));
        }
        println!("{}", fill(Word::InSync.tr(lang), &[file]));
    }
    Ok(())
}

fn info(file: &str, lang: Lang) -> Result<(), Fail> {
    let is_archive = archive::is_archive(Path::new(file));
    let opened = archive::working_list(Path::new(file)).is_file();
    let (name, files, zero) = if is_archive && !opened {
        let c = look(file, lang)?;
        (c.name, c.files, c.zero)
    } else {
        let list = if is_archive {
            sound(file, lang)?;
            archive::working_list(Path::new(file))
        } else {
            PathBuf::from(file)
        };
        let p = load_list(&list.to_string_lossy(), lang)?;
        let files = p
            .layers
            .iter()
            .map(|l| (l.path.clone(), l.kind.key().to_string()))
            .collect();
        (p.name, files, p.zero)
    };
    println!(
        "{}",
        fill(Word::Opened.tr(lang), &[&name, &files.len().to_string()])
    );
    for (path, kind) in &files {
        println!("  {path}  ({kind})");
    }
    println!(
        "{}",
        Say::Zero.say(lang, &[&zero.0.to_string(), &zero.1.to_string()])
    );
    if is_archive && opened {
        let state = archive::status(Path::new(file))?;
        let line = if state.archive_changed {
            Problem::ArchiveChanged(PathBuf::from(file)).text(lang)
        } else if state.unsaved {
            fill(Word::Unsaved.tr(lang), &[file])
        } else {
            fill(Word::InSync.tr(lang), &[file])
        };
        println!("{line}");
    }
    Ok(())
}

fn recent_command(a: Args) -> Result<(), Fail> {
    let path = data_dir().join("recent.txt");
    let args = a.between(0, 2)?;
    match (args.first().map(String::as_str), args.get(1)) {
        (None, _) => {
            for e in recent::load_checked(&path, max_bytes()?)? {
                if Path::new(&e).is_file() {
                    println!("{e}");
                } else {
                    println!("{e}  ({})", Word::Missing.tr(a.lang));
                }
            }
        }
        (Some("add"), Some(file)) => {
            for e in recent::add_with_limit(&path, file, max_bytes()?)? {
                println!("{e}");
            }
        }
        (Some("remove"), Some(file)) => {
            recent::remove(&path, file, max_bytes()?)?;
            println!("{}", Say::Forgotten.say(a.lang, &[file]));
        }
        (Some("clear"), None) => {
            recent::clear(&path)?;
            println!("{}", Say::Cleared.say(a.lang, &[]));
        }
        (Some("add" | "remove"), None) => return Err(a.needs()),
        (Some("clear"), Some(extra)) => return Err(Fail::Usage(Say::Extra.say(a.lang, &[extra]))),
        (Some(other), _) => return Err(Fail::Usage(Say::UnknownCommand.say(a.lang, &[other]))),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            let (why, code) = match failure {
                Fail::Usage(why) => (why, EXIT_USAGE),
                Fail::Work(why) => (why, EXIT_FAILURE),
            };
            eprintln!("{}", Say::Error.say(lang(), &[&why]));
            ExitCode::from(code)
        }
    }
}
