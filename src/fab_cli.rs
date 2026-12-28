// =============================================================================
// EH3D-SUITE-LAUNCHER - src/fab_cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The `fabrication` commands of the command line: they read their options and print what `fabrication` says.

use std::io::{BufRead, IsTerminal, Read};
use std::path::{Path, PathBuf};

use eh3d_project::export::Profile;
use eh3d_project::{Password, Signer};
use zeroize::Zeroizing;

use crate::cli_text::{syntax, Say};
use crate::fab_text::Fab;
use crate::fabrication::{self, ProfileChoice, Refusal, Request, PROFILES};
use crate::lang::Lang;

/// Why a command did not do its work: the sentence, and whether the command line was used wrongly.
#[derive(Debug, PartialEq, Eq)]
pub struct Failed {
    pub why: String,
    pub usage: bool,
}

struct Cli {
    command: &'static str,
    rest: Vec<String>,
    lang: Lang,
}

impl Cli {
    fn needs(&self) -> Failed {
        Failed {
            why: Say::Needs.say(self.lang, &[self.command, syntax(self.command)]),
            usage: true,
        }
    }

    fn flag(&mut self, name: &str) -> bool {
        let before = self.rest.len();
        self.rest.retain(|a| a != name);
        self.rest.len() != before
    }

    /// Every value of an option that takes one.
    fn values(&mut self, name: &str) -> Result<Vec<String>, Failed> {
        let mut found = Vec::new();
        while let Some(i) = self.rest.iter().position(|a| a == name) {
            if i + 1 >= self.rest.len() {
                return Err(self.needs());
            }
            found.push(self.rest.remove(i + 1));
            self.rest.remove(i);
        }
        Ok(found)
    }

    fn value(&mut self, name: &str) -> Result<Option<String>, Failed> {
        let mut found = self.values(name)?;
        if found.len() > 1 {
            return Err(self.needs());
        }
        Ok(found.pop())
    }

    /// The arguments that are left: exactly `n`, none an option.
    fn exactly<const N: usize>(&self) -> Result<[PathBuf; N], Failed> {
        if let Some(option) = self.rest.iter().find(|a| a.starts_with("--")) {
            return Err(Failed {
                why: Say::UnknownOption.say(self.lang, &[option]),
                usage: true,
            });
        }
        if let Some(extra) = self.rest.get(N) {
            return Err(Failed {
                why: Say::Extra.say(self.lang, &[extra]),
                usage: true,
            });
        }
        let paths: Vec<PathBuf> = self.rest.iter().map(PathBuf::from).collect();
        paths.try_into().map_err(|_| self.needs())
    }

    fn work(&self, refusal: Refusal) -> Failed {
        Failed {
            why: refusal.text(self.lang),
            usage: false,
        }
    }

    fn refuse(&self, word: Fab, values: &[&str]) -> Failed {
        Failed {
            why: word.say(self.lang, values),
            usage: false,
        }
    }

    fn line(&self, word: Fab, values: &[&str]) {
        println!("{}", word.say(self.lang, values));
    }
}

/// The password of a key file: one line of the standard input, or asked at the terminal, which does not show it.
fn password(from_stdin: bool, lang: Lang) -> Result<Password, Refusal> {
    let failed = |e: std::io::Error| Refusal::Library(e.to_string());
    if from_stdin {
        let mut line = Zeroizing::new(String::with_capacity(2048));
        std::io::stdin()
            .lock()
            .take(2048)
            .read_line(&mut line)
            .map_err(failed)?;
        // a mark of the byte order that a pipe puts first is not typed at a terminal
        let text = line.strip_prefix('\u{feff}').unwrap_or(&line);
        return Ok(Password::new(
            text.trim_end_matches(['\r', '\n']).to_owned(),
        ));
    }
    if !std::io::stdin().is_terminal() {
        return Err(Refusal::Said(Fab::NeedTerminal, Vec::new()));
    }
    rpassword::prompt_password(format!("{}: ", Fab::Password.tr(lang)))
        .map(Password::new)
        .map_err(failed)
}

/// Runs `fabrication <what> ...`.
pub fn run(mut rest: Vec<String>, lang: Lang) -> Result<(), Failed> {
    let what = if rest.is_empty() {
        String::new()
    } else {
        rest.remove(0)
    };
    let command = match what.as_str() {
        "list" => "fabrication list",
        "profiles" => "fabrication profiles",
        "export" => "fabrication export",
        "sign" => "fabrication sign",
        "import" => "fabrication import",
        "" => {
            return Err(Failed {
                why: Say::Needs.say(lang, &["fabrication", syntax("fabrication")]),
                usage: true,
            })
        }
        other => {
            return Err(Failed {
                why: Say::UnknownCommand.say(lang, &[&format!("fabrication {other}")]),
                usage: true,
            })
        }
    };
    let cli = Cli {
        command,
        rest,
        lang,
    };
    match what.as_str() {
        "list" => list(cli),
        "profiles" => profiles(cli),
        "export" => export(cli),
        "sign" => sign(cli),
        _ => import(cli),
    }
}

fn list(cli: Cli) -> Result<(), Failed> {
    let [file] = cli.exactly()?;
    let branches = fabrication::list(&file).map_err(|e| cli.work(e))?;
    for branch in &branches {
        println!("{}", branch.text(cli.lang));
    }
    if branches.is_empty() {
        cli.line(Fab::NoBranches, &[]);
    }
    Ok(())
}

fn profiles(cli: Cli) -> Result<(), Failed> {
    let [] = cli.exactly()?;
    for name in PROFILES {
        if let Some(profile) = Profile::of_suite(name) {
            println!("{}", serde_json::to_string(&profile).unwrap_or_default());
        }
    }
    Ok(())
}

fn export(mut cli: Cli) -> Result<(), Failed> {
    let yes = cli.flag("--yes");
    let from_stdin = cli.flag("--password-stdin");
    let sign_branches = cli.flag("--sign-branches");
    let profile = match (cli.value("--profile")?, cli.value("--profile-file")?) {
        (Some(name), None) => ProfileChoice::Suite(name),
        (None, Some(path)) => ProfileChoice::File(PathBuf::from(path)),
        _ => return Err(cli.needs()),
    };
    let request = Request {
        profile,
        include: cli.values("--include")?.into_iter().collect(),
        exclude: cli.values("--exclude")?.into_iter().collect(),
        marked: cli.values("--mark")?.into_iter().collect(),
        revision: cli.value("--revision")?,
        created: cli.value("--created")?,
    };
    let key = cli.value("--key")?;
    let [file, out] = cli.exactly()?;
    if out.exists() {
        return Err(cli.refuse(Fab::Exists, &[&out.display().to_string()]));
    }
    let planned = fabrication::plan(&file, &request).map_err(|e| cli.work(e))?;
    let report = planned.report();
    cli.line(Fab::FilesLeave, &[&report.files.len().to_string()]);
    for (name, _) in &report.files {
        println!("  {name}");
    }
    if !report.left_out.is_empty() {
        cli.line(Fab::Stay, &[&report.left_out.join(" ")]);
    }
    for warning in &report.warnings {
        cli.line(Fab::Warning, &[warning]);
    }
    if !yes {
        return Err(cli.refuse(Fab::NothingWritten, &[]));
    }
    let Some(key) = key else {
        return Err(cli.refuse(Fab::NeedKey, &[]));
    };
    let (signer, open_key) =
        fabrication::signer(Path::new(&key), || password(from_stdin, cli.lang))
            .map_err(|e| cli.work(e))?;
    if open_key {
        eprintln!(
            "{}",
            Fab::Warning.say(cli.lang, &[Fab::NoKeyPassword.tr(cli.lang)])
        );
    }
    planned
        .write(&out, &signer, sign_branches)
        .map_err(|e| cli.work(e))?;
    cli.line(Fab::Written, &[&out.display().to_string(), signer.key_id()]);
    Ok(())
}

fn sign(mut cli: Cli) -> Result<(), Failed> {
    let from_stdin = cli.flag("--password-stdin");
    let replace = cli.flag("--replace-signature");
    let key = cli.value("--key")?;
    let [file] = cli.exactly()?;
    let Some(key) = key else {
        return Err(cli.needs());
    };
    let (id, open_key) = fabrication::sign(&file, replace, Path::new(&key), || {
        password(from_stdin, cli.lang)
    })
    .map_err(|e| cli.work(e))?;
    if open_key {
        eprintln!(
            "{}",
            Fab::Warning.say(cli.lang, &[Fab::NoKeyPassword.tr(cli.lang)])
        );
    }
    cli.line(Fab::Signed, &[&id]);
    Ok(())
}

fn import(mut cli: Cli) -> Result<(), Failed> {
    let yes = cli.flag("--yes");
    let replace = cli.flag("--replace");
    let accept_unsigned = cli.flag("--accept-unsigned");
    let pubkeys: Vec<PathBuf> = cli
        .values("--pubkey")?
        .into_iter()
        .map(PathBuf::from)
        .collect();
    let [file, from] = cli.exactly()?;
    let looked = fabrication::look(&file, &from, &pubkeys).map_err(|e| cli.work(e))?;
    for (line, _) in looked.lines(cli.lang) {
        println!("{line}");
    }
    // a lot that cannot be imported is told before the yes is asked for
    let blocked = looked
        .incoming
        .signatures
        .values()
        .any(|s| *s == eh3d_project::SignatureStatus::Invalid)
        || (!looked.verified && !accept_unsigned)
        || (!looked.incoming.conflicts.is_empty() && !replace);
    if !blocked {
        if looked.nothing_new() {
            cli.line(Fab::NothingNew, &[]);
            return Ok(());
        }
        if !yes {
            return Err(cli.refuse(Fab::NothingWritten, &[]));
        }
    }
    let unverified = !looked.verified;
    let (count, was_signed) = looked
        .apply(replace, accept_unsigned)
        .map_err(|e| cli.work(e))?;
    if unverified {
        cli.line(Fab::Warning, &[Fab::AcceptUnsigned.tr(cli.lang)]);
    }
    cli.line(Fab::Imported, &[&count.to_string()]);
    if was_signed {
        cli.line(Fab::SignAgain, &[]);
    }
    Ok(())
}
