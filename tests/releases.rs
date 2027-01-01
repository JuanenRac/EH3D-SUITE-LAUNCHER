// =============================================================================
// EH3D-SUITE-LAUNCHER - tests/releases.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The published versions and the installation from them, against a server of this computer: the network of the world is never used. The records are signed here with a key
//! that exists only for these tests, in the format `ssh-keygen -Y sign -n eh3d-release` writes.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use eh3d_suite_launcher::install;
use eh3d_suite_launcher::releases::{
    self, Channel, Failure, Published, State, APPS, RECORD, RECORD_SIG,
};
use eh3d_suite_launcher::settings::Settings;
use eh3d_suite_launcher::window::{Status, Window};
use ring::signature::{Ed25519KeyPair, KeyPair};
use sha2::{Digest, Sha256, Sha512};

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-launcher");
const REPO: &str = "EH3D-DRILLPRO";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d-releases-test-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn label() -> &'static str {
    releases::platform_label().expect("the tests run where packages are made")
}

fn program() -> String {
    format!("drillpro{}", std::env::consts::EXE_SUFFIX)
}

// ---- the signature

fn base64(data: &[u8]) -> String {
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let mut b = [0u8; 3];
        b[..chunk.len()].copy_from_slice(chunk);
        let n = u32::from_be_bytes([0, b[0], b[1], b[2]]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(SET[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn string(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u32).to_be_bytes());
    out.extend_from_slice(s);
}

fn pair(seed: u8) -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap()
}

fn public_blob(seed: u8) -> Vec<u8> {
    let mut out = Vec::new();
    string(&mut out, b"ssh-ed25519");
    string(&mut out, pair(seed).public_key().as_ref());
    out
}

fn sign(seed: u8, data: &[u8]) -> String {
    let mut message = b"SSHSIG".to_vec();
    string(&mut message, b"eh3d-release");
    string(&mut message, b"");
    string(&mut message, b"sha512");
    string(&mut message, &Sha512::digest(data));
    let mut blob = Vec::new();
    string(&mut blob, b"ssh-ed25519");
    string(&mut blob, pair(seed).sign(&message).as_ref());
    let mut raw = b"SSHSIG".to_vec();
    raw.extend_from_slice(&1u32.to_be_bytes());
    string(&mut raw, &public_blob(seed));
    string(&mut raw, b"eh3d-release");
    string(&mut raw, b"");
    string(&mut raw, b"sha512");
    string(&mut raw, &blob);
    format!(
        "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
        base64(&raw)
    )
}

// ---- the packages

fn zip_package(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let o = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            z.start_file(*name, o).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }
    buf.into_inner()
}

/// A `.tar.gz` whose names are written as they are, so that a test can put a path the library of the archive would refuse to write. `kind` is the type of the last entry.
fn tar_package(entries: &[(&str, &[u8])], kind: Option<tar::EntryType>) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let gz = flate2::write::GzEncoder::new(&mut out, flate2::Compression::fast());
        let mut b = tar::Builder::new(gz);
        for (i, (name, data)) in entries.iter().enumerate() {
            let mut h = tar::Header::new_gnu();
            h.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            if i + 1 == entries.len() {
                if let Some(k) = kind {
                    h.set_entry_type(k);
                    h.set_link_name("drillpro").unwrap();
                }
            }
            h.set_cksum();
            b.append(&h, *data).unwrap();
        }
        b.into_inner().unwrap().finish().unwrap();
    }
    out
}

fn package(version: &str) -> Vec<u8> {
    let stem = format!("drillpro-{version}-{}", label());
    let exe = format!("{stem}/{}", program());
    let readme = format!("{stem}/README.md");
    let entries: [(&str, &[u8]); 2] = [(&exe, b"THE PROGRAM"), (&readme, b"readme")];
    if label().starts_with("windows") {
        zip_package(&entries)
    } else {
        tar_package(&entries, None)
    }
}

fn hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---- the server and a release

struct Fake {
    port: u16,
    hits: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    fn hits(&self) -> Vec<String> {
        self.hits.lock().unwrap().clone()
    }

    fn channel(&self) -> Channel {
        Channel {
            api_base: format!("http://127.0.0.1:{}", self.port),
            key_b64: base64(&public_blob(1)),
            // a guard against a hang, not something that is checked: a loaded computer may take long to answer on the loopback
            timeout_s: 60,
        }
    }
}

/// Serves the files by their paths; `{PORT}` in an answer is the port of the server. The thread ends with the test process.
fn serve(routes: HashMap<String, Vec<u8>>) -> Fake {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let hits = Arc::new(Mutex::new(Vec::new()));
    let seen = hits.clone();
    std::thread::spawn(move || {
        for c in l.incoming() {
            let Ok(mut c) = c else { continue };
            let mut buf = [0u8; 4096];
            let n = c.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
            seen.lock().unwrap().push(path.clone());
            let (code, body) = match routes.get(&path) {
                Some(b) => {
                    let body = match std::str::from_utf8(b) {
                        Ok(t) => t.replace("{PORT}", &port.to_string()).into_bytes(),
                        Err(_) => b.clone(),
                    };
                    ("200 OK", body)
                }
                None => ("404 Not Found", b"no".to_vec()),
            };
            let head = format!(
                "HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = c.write_all(head.as_bytes());
            let _ = c.write_all(&body);
        }
    });
    Fake { port, hits }
}

/// What a test changes of a good release.
#[derive(Default)]
struct Twist {
    repository: Option<&'static str>,
    record_version: Option<&'static str>,
    key: Option<u8>,
    served: Option<Vec<u8>>,
    size: Option<usize>,
    named: Option<Vec<u8>>,
    extra_name: Option<&'static str>,
    without: Option<&'static str>,
}

fn release(version: &str, twist: Twist) -> HashMap<String, Vec<u8>> {
    let app = releases::find_app(REPO).unwrap();
    let name = releases::package_name(app, version, label());
    let named = twist.named.unwrap_or_else(|| package(version));
    let extra = twist.extra_name.map_or_else(String::new, |n| {
        format!(
            r#",{{"name":"{n}","arch":"any","size":1,"sha256":"{}"}}"#,
            hex(b"x")
        )
    });
    let record = format!(
        r#"{{"format":"eh3d-release","format_version":1,"repository":"{}","version":"{}","files":[{{"name":"{name}","arch":"{}","size":{},"sha256":"{}"}}{extra}]}}"#,
        twist.repository.unwrap_or("JuanenRac/EH3D-DRILLPRO"),
        twist.record_version.unwrap_or(version),
        label(),
        twist.size.unwrap_or(named.len()),
        hex(&named),
    );
    let signature = sign(twist.key.unwrap_or(1), record.as_bytes());
    let assets: Vec<String> = [name.as_str(), RECORD, RECORD_SIG]
        .iter()
        .filter(|n| Some(**n) != twist.without)
        .map(|n| {
            format!(r#"{{"name":"{n}","browser_download_url":"http://127.0.0.1:{{PORT}}/dl/{n}"}}"#)
        })
        .collect();
    let mut routes = HashMap::new();
    routes.insert(
        format!("/repos/JuanenRac/{REPO}/releases/latest"),
        format!(
            r#"{{"tag_name":"v{version}","assets":[{}]}}"#,
            assets.join(",")
        )
        .into_bytes(),
    );
    routes.insert(format!("/dl/{name}"), twist.served.unwrap_or(named));
    routes.insert(format!("/dl/{RECORD}"), record.into_bytes());
    routes.insert(format!("/dl/{RECORD_SIG}"), signature.into_bytes());
    routes
}

fn try_install(fake: &Fake, root: &Path) -> Result<install::Installed, Failure> {
    let channel = fake.channel();
    let published = releases::latest(&channel, REPO)?;
    install::install(
        &channel,
        releases::find_app(REPO).unwrap(),
        &published,
        label(),
        root,
    )
}

/// The files and folders under a folder.
fn everything(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            out.extend(everything(&e.path()));
        } else {
            out.push(e.path());
        }
    }
    out
}

// ---- the tests

#[test]
fn the_network_is_off_unless_the_file_says_on() {
    assert!(!Settings::default().check_updates);
    assert!(!Settings::parse("").unwrap().check_updates);
    assert!(Settings::parse("check_updates = on").unwrap().check_updates);
    assert!(!Settings::parse("check_updates=off").unwrap().check_updates);
    assert!(Settings::parse("check_updates = maybe")
        .unwrap_err()
        .contains("line 1"));
    assert!(Settings::parse("install_dir = apps")
        .unwrap_err()
        .contains("full path"));
}

#[test]
fn the_command_line_does_not_use_the_network_while_the_switch_is_off() {
    let data = scratch("cli-off");
    let run = |args: &[&str]| {
        Command::new(BIN)
            .args(args)
            .env("EH3D_LAUNCHER_DIR", &data)
            .env("LANG", "en")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .output()
            .unwrap()
    };
    for args in [&["updates"][..], &["install", "drillpro", "--yes"]] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("check_updates = on"));
    }
    assert!(run(&["installed"]).status.success());
    assert!(everything(&data).is_empty(), "nothing was written");
    assert_eq!(run(&["install"]).status.code(), Some(2));
}

#[test]
fn a_program_installed_from_the_releases_is_started_by_launch() {
    let data = scratch("cli-launch");
    let dir = data.join("apps").join("EH3D-SUITE-LAUNCHER").join("9.9.9");
    std::fs::create_dir_all(&dir).unwrap();
    // the program that stands for the installed one is this launcher itself, which ends well when asked for its help
    std::fs::copy(
        BIN,
        dir.join(format!("eh3d-launcher-gui{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap();
    let out = Command::new(BIN)
        .args(["launch", "suite-launcher", "--", "help"])
        .env("EH3D_LAUNCHER_DIR", &data)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("eh3d-launcher"));
}

#[test]
fn a_release_that_agrees_with_its_signed_record_is_installed_in_a_folder_of_its_own() {
    let root = scratch("good");
    let fake = serve(release("0.2.0", Twist::default()));
    let done = try_install(&fake, &root).unwrap();
    assert_eq!(done.version, "0.2.0");
    assert_eq!(done.dir, root.join(REPO).join("0.2.0"));
    assert_eq!(std::fs::read(&done.exe).unwrap(), b"THE PROGRAM");
    assert_eq!(install::installed(&root), vec![done.clone()]);
    assert_eq!(install::newest(&root, "drillpro"), Some(done.clone()));
    assert_eq!(everything(&root).len(), 2, "no staging is left");
    // the same version again is refused and nothing is touched
    std::fs::write(&done.exe, b"CHANGED BY THE PERSON").unwrap();
    assert!(matches!(
        try_install(&fake, &root),
        Err(Failure::Refused(_))
    ));
    assert_eq!(std::fs::read(&done.exe).unwrap(), b"CHANGED BY THE PERSON");
}

#[test]
fn whatever_does_not_agree_with_the_signed_record_installs_nothing() {
    let cases: Vec<(&str, Twist)> = vec![
        (
            "another-key",
            Twist {
                key: Some(2),
                ..Twist::default()
            },
        ),
        (
            "another-program",
            Twist {
                repository: Some("JuanenRac/EH3D-ROUTEPRO"),
                ..Twist::default()
            },
        ),
        (
            "another-version",
            Twist {
                record_version: Some("0.1.0"),
                ..Twist::default()
            },
        ),
        (
            "changed-package",
            Twist {
                served: Some(vec![7; package("0.2.0").len()]),
                ..Twist::default()
            },
        ),
        (
            "longer-package",
            Twist {
                size: Some(3),
                ..Twist::default()
            },
        ),
        (
            "a-path-in-the-record",
            Twist {
                extra_name: Some("../evil"),
                ..Twist::default()
            },
        ),
        (
            "no-record",
            Twist {
                without: Some(RECORD),
                ..Twist::default()
            },
        ),
        (
            "no-signature",
            Twist {
                without: Some(RECORD_SIG),
                ..Twist::default()
            },
        ),
    ];
    for (tag, twist) in cases {
        let root = scratch(tag);
        let fake = serve(release("0.2.0", twist));
        let result = try_install(&fake, &root);
        assert!(
            matches!(result, Err(Failure::Refused(_))),
            "{tag}: {result:?}"
        );
        assert!(everything(&root).is_empty(), "{tag}");
        assert!(!root.join(REPO).join("0.2.0").exists(), "{tag}");
    }
}

#[test]
fn a_signature_of_the_key_of_the_releases_is_what_the_program_asks_for() {
    // the default channel trusts the key of the releases only: a record signed with any other is refused
    let root = scratch("default-key");
    let fake = serve(release("0.2.0", Twist::default()));
    let channel = Channel {
        key_b64: Channel::default().key_b64,
        ..fake.channel()
    };
    let published = releases::latest(&channel, REPO).unwrap();
    let error = install::install(
        &channel,
        releases::find_app(REPO).unwrap(),
        &published,
        label(),
        &root,
    )
    .unwrap_err();
    assert!(error.to_string().contains("key of the releases"), "{error}");
    // the package was not even asked for
    assert!(!fake.hits().iter().any(|h| h.contains("drillpro-0.2.0")));
}

#[test]
fn a_package_that_would_write_outside_its_folder_is_refused_whole() {
    let dir = scratch("paths");
    let stem = "p-1.0.0-x";
    for (k, name) in [
        "p-1.0.0-x/../escape",
        "../escape",
        "/absolute",
        "p-1.0.0-x/a\\..\\..\\escape",
        "p-1.0.0-x/C:escape",
        "other-folder/file",
    ]
    .into_iter()
    .enumerate()
    {
        for zip in [true, false] {
            let bytes = if zip {
                zip_package(&[(name, b"x")])
            } else {
                tar_package(&[(name, b"x")], None)
            };
            let archive = dir.join(format!("a{k}{zip}"));
            std::fs::write(&archive, bytes).unwrap();
            let out = dir.join(format!("out{k}{zip}"));
            let result = install::unpack(&archive, zip, stem, &out);
            assert!(result.is_err(), "{name} zip={zip}");
            assert!(everything(&out).is_empty(), "{name} zip={zip}");
        }
    }
    assert!(!dir.join("escape").exists());
    let link = tar_package(
        &[("p-1.0.0-x/drillpro", b"x"), ("p-1.0.0-x/link", b"")],
        Some(tar::EntryType::Symlink),
    );
    std::fs::write(dir.join("link.tar.gz"), link).unwrap();
    assert!(install::unpack(&dir.join("link.tar.gz"), false, stem, &dir.join("o-link")).is_err());
}

#[test]
fn a_package_without_the_program_is_not_installed() {
    let root = scratch("no-program");
    let stem = format!("drillpro-0.2.0-{}/README.md", label());
    let empty: [(&str, &[u8]); 1] = [(&stem, b"readme")];
    let bytes = if label().starts_with("windows") {
        zip_package(&empty)
    } else {
        tar_package(&empty, None)
    };
    let fake = serve(release(
        "0.2.0",
        Twist {
            named: Some(bytes),
            ..Twist::default()
        },
    ));
    let error = try_install(&fake, &root).unwrap_err();
    assert!(error.to_string().contains("has no drillpro"), "{error}");
    assert!(everything(&root).is_empty());
}

#[test]
fn a_check_says_what_is_new_and_stops_asking_when_the_network_is_down() {
    let fake = serve(release("0.2.0", Twist::default()));
    let rows = releases::check(&fake.channel(), &[REPO, "EH3D-ISOCAM"], |repo| {
        (repo == REPO).then(|| "0.1.9".to_string())
    });
    assert_eq!(rows[0].state, State::Newer);
    assert!(rows[0].installable);
    assert_eq!(rows[1].state, State::Failed);
    let none = releases::judge(REPO, None, Ok(published("0.2.0")), Some(label()));
    assert_eq!((none.state, none.installable), (State::NoPackage, false));
    let same = releases::judge(REPO, Some("0.2.0".into()), Ok(published("0.2.0")), None);
    assert_eq!((same.state, same.installable), (State::Current, false));

    // a port with nothing behind it: one request only
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let down = Channel {
        api_base: format!("http://127.0.0.1:{port}"),
        timeout_s: 2,
        ..Channel::default()
    };
    let rows = releases::check(&down, &[REPO, "EH3D-ISOCAM"], |_| None);
    assert!(rows
        .iter()
        .all(|r| matches!(r.published, Err(Failure::Network(_)))));
}

/// A check that could not ask is not shown as "nothing new".
#[test]
fn a_check_that_could_not_ask_is_a_problem_in_the_window() {
    let mut w = Window::new(scratch("check-failed"));
    let down = Err(Failure::Network("down".into()));
    w.finish_check(vec![releases::judge(REPO, None, down, Some(label()))]);
    assert!(w.status.is_problem(), "{:?}", w.status);
}

/// A key that is misspelt is told with its line; the command still runs.
#[test]
fn a_misspelt_key_of_the_settings_file_is_told() {
    let data = scratch("misspelt");
    std::fs::write(data.join("launcher.cfg"), "# mine\nchek_updates = on\n").unwrap();
    let out = Command::new(BIN)
        .arg("installed")
        .env("EH3D_LAUNCHER_DIR", &data)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("chek_updates") && said.contains('2'),
        "{said}"
    );
}

/// What a cut installation left is removed later; a folder of another name is left alone.
#[test]
fn the_staging_folders_of_a_cut_installation_are_removed() {
    let root = scratch("staging");
    std::fs::create_dir_all(root.join(".staging-1-0").join("unpacked")).unwrap();
    std::fs::create_dir_all(root.join(".staging-mine")).unwrap();
    let hour = std::time::Duration::from_secs(3600);
    assert_eq!(install::clean_staging(&root, hour), 0);
    assert_eq!(install::clean_staging(&root, std::time::Duration::ZERO), 1);
    assert!(!root.join(".staging-1-0").exists());
    assert!(root.join(".staging-mine").exists());
}

/// A long piece of work keeps its lock fresh, and a lock that another run took over is not removed.
#[test]
fn a_lock_is_renewed_and_only_its_owner_removes_it() {
    use eh3d_suite_launcher::project::with_lock;
    let data = scratch("lock");
    let list = data.join("project.eh3dlist");
    let lock = data.join("project.eh3dlist.lock");
    with_lock(&list, || {
        let past = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        let held = std::fs::OpenOptions::new().write(true).open(&lock).unwrap();
        held.set_modified(past).unwrap();
        drop(held);
        std::thread::sleep(std::time::Duration::from_secs(5));
        let age = std::fs::metadata(&lock).unwrap().modified().unwrap();
        assert!(
            age.elapsed().unwrap_or_default().as_secs() < 30,
            "not renewed"
        );
    })
    .unwrap();
    assert!(!lock.exists());
    with_lock(&list, || std::fs::write(&lock, "another run").unwrap()).unwrap();
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "another run");
}

/// A published version older than the installed one is recognised before it is installed.
#[test]
fn going_back_to_an_older_published_version_is_recognised() {
    let root = scratch("older");
    let app = releases::find_app(REPO).unwrap();
    let dir = install::version_dir(&root, app, "0.2.0");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(program()), b"x").unwrap();
    assert_eq!(
        install::later_installed(&root, app, "0.1.0").as_deref(),
        Some("0.2.0")
    );
    assert_eq!(install::later_installed(&root, app, "0.2.0"), None);
    assert_eq!(install::later_installed(&root, app, "0.3.0"), None);
}

/// An updater that never ends is stopped at the limit.
#[test]
fn an_updater_that_does_not_end_is_stopped() {
    let data = scratch("hung-updater");
    let program = data.join(if cfg!(windows) {
        "hung.cmd"
    } else {
        "hung.sh"
    });
    let script = if cfg!(windows) {
        "@ping -n 30 127.0.0.1 >NUL\r\n"
    } else {
        "#!/bin/sh\nexec sleep 30\n"
    };
    std::fs::write(&program, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let started = std::time::Instant::now();
    let limit = std::time::Duration::from_secs(1);
    let why = eh3d_suite_launcher::updater::run_within(&program, REPO, limit).unwrap_err();
    assert!(why.contains("was stopped"), "{why}");
    assert!(started.elapsed().as_secs() < 20);
}

fn published(version: &str) -> Published {
    Published {
        version: version.to_string(),
        assets: Vec::new(),
    }
}

#[test]
fn an_answer_that_is_not_a_release_and_a_name_with_a_path_are_left_out() {
    for text in [
        "no",
        "{}",
        r#"{"tag_name":"../1"}"#,
        r#"{"tag_name":"v1.0.0","draft":true}"#,
        r#"{"tag_name":"v1.0.0","prerelease":true}"#,
    ] {
        assert!(releases::parse_latest(text).is_err(), "{text}");
    }
    let got = releases::parse_latest(
        r#"{"tag_name":"v1.0.0","assets":[{"name":"../x","browser_download_url":"https://a"},{"name":"a\\b","browser_download_url":"https://a"},{"name":"ok","browser_download_url":"https://a"}]}"#,
    )
    .unwrap();
    assert_eq!(got.assets.len(), 1);
    assert!(!releases::address_allowed(
        "http://example.com/a",
        "http://127.0.0.1:1"
    ));
    assert!(!releases::address_allowed(
        "http://127.0.0.1:1@example.com/a",
        "http://127.0.0.1:1"
    ));
    assert!(!releases::address_allowed(
        "http://127.0.0.1:1/a",
        "https://api.github.com"
    ));
    for app in APPS {
        assert!(releases::safe_file_name(&releases::package_name(
            app,
            "1.0.0",
            "linux-x86_64"
        )));
    }
}

#[test]
fn the_window_installs_only_after_the_person_says_yes() {
    let data = scratch("window");
    let mut w = Window::new(data.clone());
    // off: nothing is asked
    assert!(!w.store.online);
    assert!(w.begin_check().is_none());
    assert!(matches!(w.status, Status::UpdatesOff(_)) && w.status.is_problem());

    let fake = serve(release("0.2.0", Twist::default()));
    w.store.online = true;
    w.store.channel = fake.channel();
    let job = w.begin_check().unwrap();
    assert!(w.begin_check().is_none(), "one check at a time");
    let rows = releases::check(&job.channel, &[REPO], |_| None);
    w.finish_check(rows);
    assert!(w.store.rows[0].installable);

    let hits = fake.hits().len();
    assert!(w.ask_install(0));
    w.cancel_install();
    assert!(w.confirm_install().is_none(), "no question is pending");
    assert!(w.ask_install(0));
    assert_eq!(fake.hits().len(), hits, "asking downloads nothing");
    assert!(everything(&data).is_empty());

    let job = w.confirm_install().unwrap();
    w.finish_install(eh3d_suite_launcher::store::run_install(&job));
    assert!(
        matches!(w.status, Status::Installed { .. }),
        "{:?}",
        w.status
    );
    assert_eq!(w.store.installed.len(), 1);
    assert_eq!(w.store.rows[0].state, State::Current);
    assert!(!w.ask_install(0));

    let launch = w.begin_launch_installed(0).unwrap();
    assert_eq!(launch.name, REPO);
    assert!(launch.bin.ends_with(program()));
    assert!(w.begin_launch_installed(0).is_none(), "it is running");
}

/// A version of DrillPro in the install folder of the launcher, without a release behind it.
fn put_installed(data: &Path, version: &str) -> PathBuf {
    let dir = data.join("apps").join(REPO).join(version);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(program()), version).unwrap();
    dir
}

fn command(data: &Path, args: &[&str]) -> std::process::Output {
    Command::new(BIN)
        .args(args)
        .env("EH3D_LAUNCHER_DIR", data)
        .env("LANG", "en")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .output()
        .unwrap()
}

#[test]
fn a_version_is_retired_to_the_trash_folder_only_with_yes_and_is_never_deleted() {
    let data = scratch("retire");
    let dir = put_installed(&data, "1.0.0");
    let trash = data.join("apps").join(install::TRASH_FOLDER).join(REPO);
    let asked = command(&data, &["retire", "drillpro", "1.0.0"]);
    assert_eq!(asked.status.code(), Some(1));
    assert!(
        dir.is_dir() && !trash.exists(),
        "nothing moves without --yes"
    );
    let done = command(&data, &["retire", "drillpro", "1.0.0", "--yes"]);
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    assert!(!dir.exists());
    assert_eq!(
        std::fs::read_to_string(trash.join("1.0.0").join(program())).unwrap(),
        "1.0.0"
    );
    assert!(install::installed(&data.join("apps")).is_empty());
    // it is no longer installed, and a second one of the same version does not take the place of the first
    let again = command(&data, &["retire", "drillpro", "1.0.0", "--yes"]);
    assert_eq!(again.status.code(), Some(1));
    put_installed(&data, "1.0.0");
    assert!(command(&data, &["retire", "drillpro", "1.0.0", "--yes"])
        .status
        .success());
    assert!(trash.join("1.0.0").is_dir() && trash.join("1.0.0-2").is_dir());
    let log = command(&data, &["installs"]);
    let text = String::from_utf8_lossy(&log.stdout);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(text.contains("retired") && text.contains(REPO), "{text}");
}

#[test]
fn only_a_version_inside_the_install_folder_is_retired() {
    let data = scratch("retire-outside");
    let dir = put_installed(&data, "1.0.0");
    let root = data.join("apps");
    let good = install::installed(&root).remove(0);
    for (repo, version) in [
        (REPO, ".."),
        ("..", "1.0.0"),
        (REPO, "2.0.0"),
        ("OTHER", "1.0.0"),
    ] {
        let mut bad = good.clone();
        bad.repo = repo.to_string();
        bad.version = version.to_string();
        assert!(install::retire(&root, &bad).is_err(), "{repo} {version}");
    }
    assert!(install::retire(Path::new("apps"), &good).is_err());
    assert!(dir.is_dir());
}

#[test]
fn the_window_retires_only_after_the_person_says_yes() {
    let data = scratch("retire-window");
    let dir = put_installed(&data, "1.0.0");
    let mut w = Window::new(data.clone());
    assert!(w.ask_retire(0));
    w.cancel_retire();
    assert!(!w.confirm_retire(), "no question is pending");
    assert!(dir.is_dir());
    assert!(w.ask_retire(0));
    assert!(w.confirm_retire(), "{:?}", w.status);
    assert!(matches!(w.status, Status::Retired { .. }), "{:?}", w.status);
    assert!(!dir.exists() && w.store.installed.is_empty());
    let log = std::fs::read_to_string(data.join("installs.txt")).unwrap();
    assert!(log.contains("\tretired\t"), "{log}");
}

#[test]
fn the_command_line_updates_only_with_an_updater_and_yes() {
    let data = scratch("update-cli");
    let none = command(&data, &["update", "drillpro", "--yes"]);
    assert_eq!(none.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&none.stderr).contains("updater = "));
    // the launcher stands for the updater: it does not know `--cli`, so it answers with its error and a code that is not 0
    std::fs::write(data.join("launcher.cfg"), format!("updater = {BIN}\n")).unwrap();
    let asked = command(&data, &["update", "drillpro"]);
    assert_eq!(asked.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&asked.stdout).contains("--cli update EH3D-DRILLPRO"));
    let ran = command(&data, &["update", "drillpro", "--yes"]);
    assert_eq!(ran.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&ran.stdout).contains("--cli"));
}

#[test]
fn every_program_that_can_be_installed_is_one_that_is_checked_and_launched() {
    for app in APPS {
        assert!(
            eh3d_suite_launcher::registry::KNOWN_PROGRAMS.contains(&app.repo),
            "{} is missing from the known programs",
            app.repo
        );
    }
}

/// Installs the version that `fake` publishes through the window, as a person does.
fn install_through_the_window(w: &mut Window, fake: &Fake, have: Option<&str>) {
    w.store.channel = fake.channel();
    let job = w.begin_check().unwrap();
    let rows = releases::check(&job.channel, &[REPO], |_| have.map(str::to_string));
    w.finish_check(rows);
    assert!(w.ask_install(0));
    let job = w.confirm_install().unwrap();
    w.finish_install(eh3d_suite_launcher::store::run_install(&job));
    assert!(
        matches!(w.status, Status::Installed { .. }),
        "{:?}",
        w.status
    );
}

#[test]
fn the_window_says_when_the_record_of_installations_cannot_be_written() {
    let data = scratch("no-record");
    // a folder where the file of the record should be
    std::fs::create_dir_all(data.join("installs.txt")).unwrap();
    let mut w = Window::new(data);
    w.store.online = true;
    install_through_the_window(&mut w, &serve(release("0.1.0", Twist::default())), None);
    assert!(
        w.details.iter().any(|d| d.contains("installs.txt")),
        "{:?}",
        w.details
    );
}

#[test]
fn a_settings_file_that_the_new_version_has_with_other_contents_is_told() {
    let data = scratch("changed-settings");
    let (old, new) = (data.join("old"), data.join("new"));
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&new).unwrap();
    for (name, before, after) in [
        ("machine.cfg", "speed = 10", "speed = 20"),
        ("same.ini", "a = 1", "a = 1"),
        ("README.txt", "old", "new"),
    ] {
        std::fs::write(old.join(name), before).unwrap();
        std::fs::write(new.join(name), after).unwrap();
    }
    assert_eq!(
        eh3d_suite_launcher::install::left_behind(&old, &new),
        ["machine.cfg"]
    );
}

#[test]
fn a_new_version_says_which_files_of_the_old_folder_it_does_not_have() {
    let data = scratch("left-behind");
    let mut w = Window::new(data.clone());
    w.store.online = true;
    install_through_the_window(&mut w, &serve(release("0.1.0", Twist::default())), None);
    assert!(w.details.is_empty(), "{:?}", w.details);
    let old = data.join("apps").join(REPO).join("0.1.0");
    std::fs::write(old.join("machine.cfg"), "speed = 10").unwrap();
    install_through_the_window(
        &mut w,
        &serve(release("0.2.0", Twist::default())),
        Some("0.1.0"),
    );
    assert!(
        w.details.iter().any(|d| d.contains("machine.cfg")),
        "{:?}",
        w.details
    );
    assert!(old.join("machine.cfg").is_file(), "nothing is moved");
}
