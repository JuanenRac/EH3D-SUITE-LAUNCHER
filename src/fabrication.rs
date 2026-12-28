// =============================================================================
// EH3D-SUITE-LAUNCHER - src/fabrication.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Local manufacture, with no server: the branches of manufacture of a `.eh3d` project, the signed package of a profile for a factory, the signature of the project and the import of
//! the results that come back. Every step that writes is the one `eh3d-project` of EH3D-COMMON makes (the same functions, with the same arguments), so both give the same bytes; what
//! is here is the order of the steps, which the command line and the window share. Nothing is written by [`plan`] or [`look`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use eh3d_container::AtomicOptions;
use eh3d_project::export::{self, ExportOptions, Package, Profile};
use eh3d_project::manufacture::{self, BRANCHES, INVENTORY_FILE};
use eh3d_project::results::{self, Incoming};
use eh3d_project::{
    appbranch, ed25519, Ed25519Keyring, Ed25519Signer, KeyProtection, OpenOptions, Password,
    Project, SaveOptions, SignatureStatus, Signer, Verifier,
};

use crate::archive;
use crate::fab_text::Fab;
use crate::lang::{fill, Lang, Msg};

pub use eh3d_project::export::PROFILES;

/// The version of `eh3d-project` of the EH3D-COMMON this program is built with: what it writes in the record of a branch it changes, so that the launcher writes the same.
pub const PROJECT_TOOL_VERSION: &str = env!("EH3D_PROJECT_VERSION");

/// Why a step was not done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A sentence of the launcher with its values.
    Said(Fab, Vec<String>),
    /// The folder of the project holds changes that are not in the archive.
    Unsaved(String),
    /// The reason of the library, as it gives it (in English).
    Library(String),
}

impl Refusal {
    /// The reason in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Refusal::Said(word, values) => {
                let values: Vec<&str> = values.iter().map(String::as_str).collect();
                word.say(lang, &values)
            }
            Refusal::Unsaved(file) => fill(Msg::Unsaved.tr(lang), &[file]),
            Refusal::Library(why) => why.clone(),
        }
    }
}

fn library<E: std::fmt::Display>(e: E) -> Refusal {
    Refusal::Library(e.to_string())
}

fn said(word: Fab, value: impl ToString) -> Refusal {
    Refusal::Said(word, vec![value.to_string()])
}

/// Opens a `.eh3d` project.
fn open(file: &Path) -> Result<Project, Refusal> {
    if !archive::is_archive(file) {
        return Err(said(Fab::NotArchive, file.display()));
    }
    Project::open(file, &OpenOptions::default()).map_err(library)
}

/// One branch of manufacture of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchLine {
    /// The name of the branch.
    pub id: String,
    /// The files of the branch, without its `branch.json`.
    pub files: usize,
    pub encrypted: bool,
    /// Whether it holds its record (`<id>.json`).
    pub record: bool,
    /// Whether it holds the inventory of third party components.
    pub inventory: bool,
    /// The lots of `production`.
    pub lots: Vec<String>,
}

impl BranchLine {
    /// The line of the list: the name, the number of files and what else is to be said.
    pub fn text(&self, lang: Lang) -> String {
        let mut line = format!(
            "{:<10} {}",
            self.id,
            Fab::FileCount.say(lang, &[&self.files.to_string()])
        );
        for (there, word) in [
            (self.encrypted, Fab::Encrypted),
            (self.inventory, Fab::WithInventory),
        ] {
            if there {
                line.push_str(", ");
                line.push_str(&word.say(lang, &[]));
            }
        }
        if !self.lots.is_empty() {
            line.push_str(", ");
            line.push_str(&Fab::Lots.say(lang, &[&self.lots.join(" ")]));
        }
        line
    }
}

/// The branches of manufacture that the project holds, in the order of the specification.
pub fn list(file: &Path) -> Result<Vec<BranchLine>, Refusal> {
    let project = open(file)?;
    Ok(BRANCHES
        .iter()
        .filter_map(|id| project.branch(id))
        .map(|b| {
            let lots: BTreeSet<&str> = b
                .files
                .keys()
                .filter_map(|n| n.strip_prefix("lots/")?.split_once('/').map(|(lot, _)| lot))
                .collect();
            BranchLine {
                id: b.id.clone(),
                files: b
                    .files
                    .keys()
                    .filter(|n| n.as_str() != "branch.json")
                    .count(),
                encrypted: b.is_encrypted(),
                record: b.files.contains_key(&format!("{}.json", b.id)),
                inventory: b.files.contains_key(INVENTORY_FILE),
                lots: lots.into_iter().map(str::to_owned).collect(),
            }
        })
        .collect())
}

/// Which profile an export takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileChoice {
    /// One of [`PROFILES`].
    Suite(String),
    /// A profile that a person edited, in a file.
    File(PathBuf),
}

/// What the person asks of one export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub profile: ProfileChoice,
    pub include: BTreeSet<String>,
    pub exclude: BTreeSet<String>,
    /// The sources marked by hand: `code`, `cad`, `origin`.
    pub marked: BTreeSet<String>,
    pub revision: Option<String>,
    pub created: Option<String>,
}

impl Request {
    /// A profile of the suite as it is.
    pub fn of(profile: &str) -> Request {
        Request {
            profile: ProfileChoice::Suite(profile.to_owned()),
            include: BTreeSet::new(),
            exclude: BTreeSet::new(),
            marked: BTreeSet::new(),
            revision: None,
            created: None,
        }
    }

    fn options(&self) -> Result<ExportOptions, Refusal> {
        let profile = match &self.profile {
            ProfileChoice::Suite(name) => {
                Profile::of_suite(name).ok_or_else(|| said(Fab::UnknownProfile, name))?
            }
            ProfileChoice::File(path) => {
                let bytes = appbranch::read_bounded(path, 64 * 1024).map_err(library)?;
                serde_json::from_slice(&bytes).map_err(|e| {
                    Refusal::Said(
                        Fab::NotProfile,
                        vec![path.display().to_string(), e.to_string()],
                    )
                })?
            }
        };
        let mut options = ExportOptions::new(profile);
        options.include = self.include.clone();
        options.exclude = self.exclude.clone();
        options.marked = self.marked.clone();
        options.revision = self.revision.clone();
        options.created = self.created.clone();
        Ok(options)
    }
}

/// A package worked out and not written: what leaves, what stays and what the person has to know.
pub struct Planned {
    project: Project,
    package: Package,
}

impl Planned {
    pub fn report(&self) -> &export::Report {
        self.package.report()
    }

    /// The names of the files that leave.
    pub fn files(&self) -> Vec<String> {
        self.report().files.iter().map(|(n, _)| n.clone()).collect()
    }

    /// Writes the package as a new file signed with `signer`; an existing file is never replaced.
    pub fn write(
        self,
        out: &Path,
        signer: &dyn Signer,
        sign_branches: bool,
    ) -> Result<(), Refusal> {
        if out.exists() {
            return Err(said(Fab::Exists, out.display()));
        }
        self.package
            .write(
                self.project,
                out,
                signer,
                sign_branches,
                &AtomicOptions::default(),
            )
            .map(|_| ())
            .map_err(library)
    }
}

/// Works out the package of `file`; nothing is written. A project whose working folder holds changes that are not saved is refused: the package would not hold them.
pub fn plan(file: &Path, request: &Request) -> Result<Planned, Refusal> {
    let options = request.options()?;
    let mut project = open(file)?;
    if archive::working_list(file).is_file() {
        let state = archive::status(file).map_err(Refusal::Library)?;
        if state.unsaved {
            return Err(Refusal::Unsaved(file.display().to_string()));
        }
    }
    let package = export::plan(&mut project, &options).map_err(library)?;
    Ok(Planned { project, package })
}

/// The key that signs, and whether its file has no password (which the person is told).
pub fn signer(
    key: &Path,
    password: impl FnOnce() -> Result<Password, Refusal>,
) -> Result<(Ed25519Signer, bool), Refusal> {
    match ed25519::key_protection(key).map_err(library)? {
        KeyProtection::Password { .. } => {
            let password = password()?;
            let signer = Ed25519Signer::read_with(key, Some(&password)).map_err(library)?;
            Ok((signer, false))
        }
        _ => Ok((Ed25519Signer::read(key).map_err(library)?, true)),
    }
}

/// Signs the project as a whole. A signature that is there is replaced only with `replace`.
pub fn sign(
    file: &Path,
    replace: bool,
    key: &Path,
    password: impl FnOnce() -> Result<Password, Refusal>,
) -> Result<(String, bool), Refusal> {
    let project = open(file)?;
    // everything is checked before the password is asked for
    if project.record().seal.is_some() {
        return Err(Refusal::Said(Fab::Sealed, Vec::new()));
    }
    if !replace {
        if let Some(old) = project.signature_to_replace(None) {
            return Err(said(Fab::SignedAlready, &old.key_id));
        }
    }
    let (signer, open_key) = signer(key, password)?;
    let options = SaveOptions::default();
    let signed = if replace {
        project.sign_project_replacing(&signer, &options)
    } else {
        project.sign_project(&signer, &options)
    };
    signed.map_err(library)?;
    Ok((signer.key_id().to_string(), open_key))
}

/// The results of a factory, checked against the project of the owner and not imported yet.
pub struct Looked {
    owner: Project,
    /// The signature of the file that came back.
    pub signature: SignatureStatus,
    pub incoming: Incoming,
    /// Whether the signature of the file, or else the one of every lot, verifies against a given public key.
    pub verified: bool,
}

impl Looked {
    /// Whether every lot that came is in the project already.
    pub fn nothing_new(&self) -> bool {
        self.incoming.present.len() == self.incoming.lots.len()
    }

    /// The lots as they would be copied.
    pub fn lots(&self) -> &BTreeMap<String, BTreeMap<String, Vec<u8>>> {
        &self.incoming.lots
    }

    /// What the person reads before agreeing: each line with whether it is a warning.
    pub fn lines(&self, lang: Lang) -> Vec<(String, bool)> {
        let mut out = vec![(
            Fab::SignatureFile.say(lang, &[&self.signature.to_string()]),
            false,
        )];
        for (lot, (failed, all)) in &self.incoming.units {
            out.push((
                Fab::Lot.say(lang, &[lot, &all.to_string(), &failed.to_string()]),
                *failed > 0,
            ));
        }
        for (lot, status) in &self.incoming.signatures {
            out.push((
                Fab::LotSignature.say(lang, &[lot, &status.to_string()]),
                *status == SignatureStatus::Invalid,
            ));
        }
        for (lot, note) in &self.incoming.notes {
            out.push((Fab::LotNote.say(lang, &[lot, &format!("{note:?}")]), false));
        }
        if !self.incoming.notes.is_empty() {
            out.push((Fab::Warning.say(lang, &[manufacture::NOTE_WARNING]), true));
        }
        for lot in &self.incoming.present {
            out.push((Fab::LotPresent.say(lang, &[lot]), false));
        }
        out
    }

    /// Copies the lots into `production` of the project. Returns how many came and whether the project lost its signature. A lot whose signature does not verify imports nothing,
    /// results that no given key stands behind come in only with `accept_unsigned`, and a lot that is there with other content is replaced only with `replace`.
    pub fn apply(self, replace: bool, accept_unsigned: bool) -> Result<(usize, bool), Refusal> {
        if let Some((lot, _)) = self
            .incoming
            .signatures
            .iter()
            .find(|(_, s)| **s == SignatureStatus::Invalid)
        {
            return Err(said(Fab::LotBadSignature, lot));
        }
        if !self.verified && !accept_unsigned {
            return Err(Refusal::Said(Fab::Unverified, Vec::new()));
        }
        if !self.incoming.conflicts.is_empty() && !replace {
            return Err(said(Fab::Conflict, self.incoming.conflicts.join(" ")));
        }
        let signed = self.owner.record().signature.is_some();
        let count = self.incoming.lots.len();
        results::import(
            self.owner,
            &self.incoming,
            replace,
            PROJECT_TOOL_VERSION,
            &SaveOptions::default(),
        )
        .map_err(library)?;
        Ok((count, signed))
    }
}

/// Checks the results in `from` against the project `file`, with the public keys given. Nothing is written.
pub fn look(file: &Path, from: &Path, pubkeys: &[PathBuf]) -> Result<Looked, Refusal> {
    let mut keyring = Ed25519Keyring::new();
    for key in pubkeys {
        keyring.read_file(key).map_err(library)?;
    }
    let verifier: Option<&dyn Verifier> = if keyring.is_empty() {
        None
    } else {
        Some(&keyring)
    };
    let mut owner = open(file)?;
    let mut returned = open(from)?;
    let signature = returned.project_signature(verifier);
    let incoming = results::inspect(&mut owner, &mut returned, verifier).map_err(library)?;
    let valid = |s: &SignatureStatus| matches!(s, SignatureStatus::Valid(_));
    let verified = valid(&signature)
        || (!incoming.lots.is_empty()
            && incoming
                .lots
                .keys()
                .all(|lot| incoming.signatures.get(lot).is_some_and(valid)));
    Ok(Looked {
        verified,
        owner,
        signature,
        incoming,
    })
}
