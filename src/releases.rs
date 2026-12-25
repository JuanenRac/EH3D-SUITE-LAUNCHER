// =============================================================================
// EH3D-SUITE-LAUNCHER - src/releases.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The published releases of the programs of the suite: which version each one has and the download of the package of this computer. Nothing is asked of the network unless
//! the person turned the check on (`check_updates = on`); the callers hold that switch.
//!
//! A package is taken only with the signed record of its release (`eh3d-release.json` and `eh3d-release.json.sig`, the same record and the same key that the update of
//! EH3D-BUNGARD-GUI checks, `sshsig`): the record has to name this repository, this version and this package, and the file that arrives has to have the SHA-256 and the size
//! the record gives. Whatever is missing or does not agree is a refusal; there is no setting that relaxes it.

use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::sshsig;

/// The owner of the repositories of the suite.
pub const OWNER: &str = "JuanenRac";
/// The record of a release and its signature.
pub const RECORD: &str = "eh3d-release.json";
pub const RECORD_SIG: &str = "eh3d-release.json.sig";
const MAX_JSON_BYTES: u64 = 4 * 1024 * 1024;
const MAX_RECORD_BYTES: u64 = 256 * 1024;
/// The largest package that is downloaded.
pub const MAX_PACKAGE_BYTES: u64 = 400 * 1024 * 1024;

/// A program of the suite that publishes a package for computers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct App {
    pub repo: &'static str,
    /// The first part of the name of its packages: `<prefix>-<version>-<system>.zip` or `.tar.gz`.
    pub prefix: &'static str,
    /// The program a person starts, without the suffix of the system.
    pub program: &'static str,
}

const fn app(repo: &'static str, prefix: &'static str, program: &'static str) -> App {
    App {
        repo,
        prefix,
        program,
    }
}

/// The programs that can be installed. The names are the ones the release workflow of each repository publishes.
pub const APPS: &[App] = &[
    app("EH3D-AUTOLEVEL", "eh3d-autolevel", "eh3d-autolevel"),
    app("EH3D-BUNGARD-GUI", "bungard-gui", "bungard-gui"),
    app("EH3D-CAM-DEBUGGER", "cam-debugger", "eh3d-camdebug"),
    app("EH3D-DRILLPRO", "drillpro", "drillpro"),
    app("EH3D-GERBERVIEWER", "eh3d-gerberviewer", "eh3d-gerberview"),
    app("EH3D-ISOCAM", "eh3d-isocam", "eh3d-isocam"),
    app("EH3D-PHOENIX-3DP", "phoenix-3dp", "phoenix-3dp"),
    app("EH3D-PHOENIX-CAD", "eh3d-phoenix-cad", "eh3d-phoenix-cad"),
    app("EH3D-PHOENIX-CNC", "phoenix-cnc", "phoenix-cnc"),
    app("EH3D-PHOENIX-LASER", "phoenix-laser", "phoenix-laser"),
    app("EH3D-PHOENIX-PCB", "eh3d-phoenix-pcb", "phoenix"),
    app("EH3D-PHOENIX-PNP", "eh3d-phoenix-pnp", "phoenix-pnp-gui"),
    app("EH3D-ROUTEPRO", "routepro", "routepro"),
    app("EH3D-STENCILCAM", "eh3d-stencilcam", "eh3d-stencilcam"),
    app(
        "EH3D-SUITE-LAUNCHER",
        "eh3d-suite-launcher",
        "eh3d-launcher-gui",
    ),
    app("EH3D-TOOL-MANAGER", "eh3d-tool-manager", "eh3d-tools-gui"),
    app(
        "EH3D-VISION-STUDIO",
        "eh3d-vision-studio",
        "eh3d-vision-gui",
    ),
];

/// The program that can be installed under a repository or program name, without regard to case.
pub fn find_app(name: &str) -> Option<&'static App> {
    APPS.iter().find(|a| {
        a.repo.eq_ignore_ascii_case(name)
            || crate::registry::program_name(a.repo).eq_ignore_ascii_case(name)
    })
}

/// Where the releases are asked for and which key signs them. The command line and the window use [`Channel::default`]; the tests put a server of this computer and a key
/// of their own here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    pub api_base: String,
    /// The public key of the releases, in the base64 of an OpenSSH public key.
    pub key_b64: String,
    pub timeout_s: u64,
}

impl Default for Channel {
    fn default() -> Self {
        Channel {
            api_base: "https://api.github.com".to_string(),
            key_b64: sshsig::RELEASE_KEY.to_string(),
            timeout_s: 20,
        }
    }
}

/// Why something could not be had from the releases. The words are the technical detail, in English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The network did not answer: asking for another repository would not do better.
    Network(String),
    Answer(String),
    Refused(String),
    Disk(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Network(s) => write!(f, "network: {s}"),
            Failure::Answer(s) => write!(f, "answer of the server: {s}"),
            Failure::Refused(s) => write!(f, "refused: {s}"),
            Failure::Disk(s) => write!(f, "disk: {s}"),
        }
    }
}

type Done<T> = Result<T, Failure>;

/// The latest release of a repository as the server tells it. Nothing of this is trusted for an installation: that is the work of the signed record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    pub version: String,
    /// The files of the release: name and address.
    pub assets: Vec<(String, String)>,
}

impl Published {
    fn url_of(&self, name: &str) -> Option<&str> {
        self.assets
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, u)| u.as_str())
    }

    /// Whether the release has a package of `app` for the system `label`, with the record and its signature.
    pub fn has_package(&self, app: &App, label: &str) -> bool {
        self.url_of(&package_name(app, &self.version, label))
            .is_some()
            && self.url_of(RECORD).is_some()
            && self.url_of(RECORD_SIG).is_some()
    }
}

/// The word of this system in the names of the packages, `None` when no package is made for it.
pub fn platform_label() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x86_64")
    } else if cfg!(all(target_os = "windows", target_arch = "x86")) {
        Some("windows-x86")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("linux-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-arm64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("macos-x86_64")
    } else {
        None
    }
}

/// The name of the folder inside a package, which is also the name of the package without its extension.
pub fn package_stem(app: &App, version: &str, label: &str) -> String {
    format!("{}-{version}-{label}", app.prefix)
}

/// The name of the package of a program in a version for a system.
pub fn package_name(app: &App, version: &str, label: &str) -> String {
    let ext = if label.starts_with("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    format!("{}.{ext}", package_stem(app, version, label))
}

/// Whether a name is the name of a file and nothing else: no folder, no drive, not `.` nor `..`.
pub fn safe_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| matches!(c, '/' | '\\' | ':') || c.is_control())
}

/// Whether a text is a version: one to four numbers separated by dots. It is used as the name of a folder.
pub fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    (1..=4).contains(&parts.len())
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 9 && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether an address may be used: `https`, or plain `http` only towards this same computer and only when the address of the server is also of this computer (the tests).
pub fn address_allowed(url: &str, api_base: &str) -> bool {
    // the authority ends at the first `/`, `?` or `#`; anything that could hide another host makes the address not local
    fn local(u: &str) -> bool {
        let Some(rest) = u.strip_prefix("http://") else {
            return false;
        };
        if u.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
        {
            return false;
        }
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        let port_ok = port.is_none_or(|p| {
            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok()
        });
        port_ok && matches!(host, "127.0.0.1" | "localhost")
    }
    url.starts_with("https://") || (local(url) && local(api_base))
}

fn get(channel: &Channel, url: &str) -> Done<ureq::Response> {
    if !address_allowed(url, &channel.api_base) {
        return Err(Failure::Refused(format!(
            "the address {url} is not allowed"
        )));
    }
    let t = Duration::from_secs(channel.timeout_s.clamp(1, 600));
    ureq::AgentBuilder::new()
        .timeout_connect(t)
        .timeout_read(t)
        .timeout_write(t)
        .redirects(5)
        .user_agent(&format!(
            "EH3D-SUITE-LAUNCHER/{} (update check)",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .get(url)
        .set(
            "Accept",
            "application/vnd.github+json, application/octet-stream",
        )
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => Failure::Answer(format!("HTTP {code}")),
            other => Failure::Network(other.to_string()),
        })
}

fn read_text(channel: &Channel, url: &str, max: u64) -> Done<String> {
    let mut buf = Vec::new();
    get(channel, url)?
        .into_reader()
        .take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| Failure::Network(e.to_string()))?;
    if buf.len() as u64 > max {
        return Err(Failure::Answer("the answer is too long".into()));
    }
    String::from_utf8(buf).map_err(|_| Failure::Answer("the answer is not text".into()))
}

/// Reads the answer of the server about the latest release. A draft or a pre-release is not a release to install.
pub fn parse_latest(text: &str) -> Done<Published> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| Failure::Answer(format!("not JSON: {e}")))?;
    let flag = |k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    if flag("draft") || flag("prerelease") {
        return Err(Failure::Answer(
            "the latest release is a draft or a pre-release".into(),
        ));
    }
    let tag = v.get("tag_name").and_then(|x| x.as_str()).unwrap_or("");
    let version = tag.strip_prefix('v').unwrap_or(tag);
    if !is_version(version) {
        return Err(Failure::Answer("the tag is not a version".into()));
    }
    let assets = v
        .get("assets")
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|a| {
                    let name = a.get("name")?.as_str()?;
                    let url = a.get("browser_download_url")?.as_str()?;
                    safe_file_name(name).then(|| (name.to_string(), url.to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Published {
        version: version.to_string(),
        assets,
    })
}

/// Asks for the latest release of a repository of the suite.
pub fn latest(channel: &Channel, repo: &str) -> Done<Published> {
    let url = format!("{}/repos/{OWNER}/{repo}/releases/latest", channel.api_base);
    parse_latest(&read_text(channel, &url, MAX_JSON_BYTES)?)
}

/// What the signed record says about the package of this computer, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Lower-case hexadecimal.
    pub sha256: String,
}

/// Reads a record whose signature has already been checked: it has to be of this repository and version, every file it names has to be a plain file name, and it has to name
/// the package `name` once, for the system `label`. Gives its size and SHA-256.
pub fn read_record(
    record: &str,
    repo: &str,
    version: &str,
    name: &str,
    label: &str,
) -> Result<(u64, String), String> {
    let bad = || format!("{RECORD} is not a record of a release");
    let v: serde_json::Value = serde_json::from_str(record).map_err(|_| bad())?;
    let s = |x: &serde_json::Value, k: &str| x.get(k).and_then(|y| y.as_str()).map(String::from);
    if s(&v, "format").as_deref() != Some("eh3d-release")
        || v.get("format_version").and_then(|x| x.as_u64()) != Some(1)
    {
        return Err(bad());
    }
    if s(&v, "repository") != Some(format!("{OWNER}/{repo}")) {
        return Err(format!("{RECORD} is the record of another program"));
    }
    if s(&v, "version").as_deref() != Some(version) {
        return Err(format!(
            "{RECORD} is not the record of the version {version}"
        ));
    }
    let files = v.get("files").and_then(|x| x.as_array()).ok_or_else(bad)?;
    if files
        .iter()
        .any(|f| !s(f, "name").is_some_and(|n| safe_file_name(&n)))
    {
        return Err(format!("{RECORD} names a file that is not a plain name"));
    }
    let mut named = files
        .iter()
        .filter(|f| s(f, "name").as_deref() == Some(name));
    let (Some(file), None) = (named.next(), named.next()) else {
        return Err(format!("{RECORD} does not name {name} once"));
    };
    if !matches!(s(file, "arch").as_deref(), Some(a) if a == label || a == "any") {
        return Err(format!("{RECORD} says {name} is built for another system"));
    }
    let size = file
        .get("size")
        .and_then(|x| x.as_u64())
        .filter(|n| *n > 0 && *n <= MAX_PACKAGE_BYTES)
        .ok_or_else(|| format!("{RECORD} gives no usable size for {name}"))?;
    let sha256 = s(file, "sha256")
        .filter(|h| h.len() == 64 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .ok_or_else(|| format!("{RECORD} gives no SHA-256 for {name}"))?;
    Ok((size, sha256))
}

/// The package of `app` for the system `label` in a release, as its record signed by the key of the releases describes it. The signature is checked before the record is
/// read; a release without the record or its signature is refused.
pub fn signed_package(
    channel: &Channel,
    app: &App,
    release: &Published,
    label: &str,
) -> Done<Package> {
    if !is_version(&release.version) {
        return Err(Failure::Refused("the version is not a version".into()));
    }
    let name = package_name(app, &release.version, label);
    let (Some(record_url), Some(sig_url)) = (release.url_of(RECORD), release.url_of(RECORD_SIG))
    else {
        return Err(Failure::Refused(format!(
            "the release {} has no {RECORD} with its {RECORD_SIG}",
            release.version
        )));
    };
    let Some(url) = release.url_of(&name) else {
        return Err(Failure::Refused(format!(
            "the release {} has no {name}",
            release.version
        )));
    };
    let record = read_text(channel, record_url, MAX_RECORD_BYTES)?;
    let signature = read_text(channel, sig_url, sshsig::MAX_SIGNATURE_BYTES)?;
    sshsig::verify_with(&signature, &channel.key_b64, &mut record.as_bytes())
        .map_err(|e| Failure::Refused(format!("{RECORD}: {e}")))?;
    let (size, sha256) =
        read_record(&record, app.repo, &release.version, &name, label).map_err(Failure::Refused)?;
    Ok(Package {
        url: url.to_string(),
        name,
        size,
        sha256,
    })
}

/// Downloads a package to the new file `dest` and checks its size and SHA-256 against the record. A file that does not agree is removed.
pub fn download(channel: &Channel, package: &Package, dest: &Path) -> Done<()> {
    let disk = |e: std::io::Error| Failure::Disk(format!("{}: {e}", dest.display()));
    let mut reader = get(channel, &package.url)?.into_reader();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest)
        .map_err(disk)?;
    let result = (|| {
        let mut hash = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut got = 0u64;
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| Failure::Network(e.to_string()))?;
            if n == 0 {
                break;
            }
            got += n as u64;
            if got > package.size {
                return Err(Failure::Refused(format!(
                    "{} is longer than {RECORD} says",
                    package.name
                )));
            }
            hash.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(disk)?;
        }
        file.flush().map_err(disk)?;
        let sha256: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if got != package.size || sha256 != package.sha256 {
            return Err(Failure::Refused(format!(
                "{} is not the file that {RECORD} names",
                package.name
            )));
        }
        Ok(())
    })();
    drop(file);
    if result.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    result
}

/// How a program stands against what is published.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    NotInstalled,
    /// A later version than the one here is published.
    Newer,
    Current,
    /// The release has no signed package for this system (source only, or other systems).
    NoPackage,
    Failed,
}

/// One program in the answer of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub repo: String,
    /// The version that is on this computer, installed or built.
    pub installed: Option<String>,
    pub published: Result<Published, Failure>,
    pub state: State,
    /// Whether the release has a signed package for this computer that is not already here.
    pub installable: bool,
}

/// Compares what was asked with what is here.
pub fn judge(
    repo: &str,
    installed: Option<String>,
    published: Result<Published, Failure>,
    label: Option<&str>,
) -> Row {
    let (state, installable) = match &published {
        Err(_) => (State::Failed, false),
        Ok(release) => {
            let package = match (find_app(repo), label) {
                (Some(a), Some(l)) => release.has_package(a, l),
                _ => false,
            };
            match &installed {
                Some(here) if crate::registry::is_newer(&release.version, here) => {
                    (State::Newer, package)
                }
                Some(_) => (State::Current, false),
                None if package => (State::NotInstalled, true),
                None => (State::NoPackage, false),
            }
        }
    };
    Row {
        repo: repo.to_string(),
        installed,
        published,
        state,
        installable,
    }
}

/// Asks for the latest release of each repository. When the network does not answer the rest are not asked and have the same failure.
pub fn check(
    channel: &Channel,
    repos: &[&str],
    installed: impl Fn(&str) -> Option<String>,
) -> Vec<Row> {
    let mut down: Option<Failure> = None;
    repos
        .iter()
        .map(|repo| {
            let published = match &down {
                Some(f) => Err(f.clone()),
                None => latest(channel, repo),
            };
            if let Err(f @ Failure::Network(_)) = &published {
                down = Some(f.clone());
            }
            judge(repo, installed(repo), published, platform_label())
        })
        .collect()
}
