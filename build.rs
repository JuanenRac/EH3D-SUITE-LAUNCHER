// =============================================================================
// EH3D-SUITE-LAUNCHER - build.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Puts the icon and the version information of the program into the Windows executable.
//! On every other target nothing happens, and a missing icon or resource compiler only gives a warning.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=images/brand/icon.ico");
    project_tool_version();
    #[cfg(windows)]
    embed();
}

/// The version of `eh3d-project` of the EH3D-COMMON beside this repository (`fabrication::PROJECT_TOOL_VERSION`).
fn project_tool_version() {
    let manifest = "../EH3D-COMMON/crates/project/Cargo.toml";
    println!("cargo:rerun-if-changed={manifest}");
    let text = std::fs::read_to_string(manifest)
        .expect("EH3D-COMMON has to be beside this repository (crates/project/Cargo.toml)");
    let version = text
        .lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("the manifest of eh3d-project states its version");
    println!("cargo:rustc-env=EH3D_PROJECT_VERSION={version}");
}

#[cfg(windows)]
fn embed() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = "images/brand/icon.ico";
    if !std::path::Path::new(icon).is_file() {
        println!("cargo:warning=icon {icon} not found, the executable gets no icon");
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon)
        .set("ProductName", "EH3D-SUITE-LAUNCHER")
        .set("FileDescription", "Hub of the EH3D Fabrication Suite")
        .set("CompanyName", "JuanenRac (Electro Hobby 3D)")
        .set(
            "LegalCopyright",
            "Copyright (C) JuanenRac (Electro Hobby 3D)",
        );
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed the icon and version information: {e}");
    }
}
