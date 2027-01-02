//! Windows only: embed the app icon and version info (VERSIONINFO) into `drawcraft.exe`. Everywhere,
//! fix the build's channel and the version it reports.
//!
//! `DRAWCRAFT_BUILD_CHANNEL=nightly-v1` makes a Nightly build and needs an exact feed identity in
//! `DRAWCRAFT_VERSION` (the shared nightly workflow's name) or `DRAWCRAFT_OVERRIDE_VERSION` (what
//! this app's own packaging passes to cargo): `X.Y.Z-nightly.YYYYMMDD.<run>.<attempt>.g<sha12>`. Unset,
//! empty or `stable` means the stable build; anything else is an error.
//!
//! On non-Windows targets the resource half does nothing. A missing resource compiler is a warning, so
//! a cross-compile from macOS or Linux still links, unless `DRAWCRAFT_REQUIRE_WINRES=1` turns it into
//! an error (for release and nightly builds).
//!
//! Each `DRAWCRAFT_` variable is also read under VectorCraft's `VECTORCRAFT_` name when DRAWCraft's
//! is unset ([`build_var`]), as the app reads its own variables (`vectorcraft_doc::app_env`).

#[path = "src/build_channel.rs"]
mod build_channel;

/// The Windows copyright line: the same maker and credit as the About box (`i18n::CREDITS` in ui-egui).
const COPYRIGHT: &str = concat!(
    "Copyright (c) 2026 Design Engineering Ventures {D.E.V.}, founded by SkryxDev and WithShalom Studios. ",
    "Built on VectorCraft by the ArtCraft team. MIT OR Apache-2.0."
);

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(vectorcraft_nightly_v1)");
    for suffix in ["BUILD_CHANNEL", "VERSION", "OVERRIDE_VERSION"] {
        rerun_if_changed(suffix);
    }
    let (channel_var, channel) = build_var("BUILD_CHANNEL");
    let nightly = match channel.as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=vectorcraft_nightly_v1");
            true
        }
        // An empty value (an unset CI input) means the default stable build.
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        Ok(other) => return Err(format!("unsupported {channel_var} {other:?} (expected stable or nightly-v1)")),
        Err(std::env::VarError::NotUnicode(_)) => return Err(format!("{channel_var} is not valid Unicode")),
    };
    // The stable build reports its package version, as it always has.
    let built_version = if nightly {
        match feed_identity() {
            Some(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                return Err(
                    "nightly-v1 requires an explicit DRAWCRAFT_VERSION feed identity (X.Y.Z-nightly.YYYYMMDD.<run>.<attempt>.g<sha12>)".to_string()
                );
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=VECTORCRAFT_BUILT_VERSION={built_version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    println!("cargo:rerun-if-changed=../../assets/app-icon/vectorcraft.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/vectorcraft-nightly.ico");
    rerun_if_changed("REQUIRE_WINRES");
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "DRAWCraft Nightly" } else { "DRAWCraft" })
        .set("FileDescription", if nightly { "DRAWCraft Nightly vector illustration editor" } else { "DRAWCraft vector illustration editor" })
        .set("CompanyName", "Design Engineering Ventures")
        .set("LegalCopyright", COPYRIGHT)
        .set("OriginalFilename", "drawcraft.exe")
        .set("InternalName", "drawcraft");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if build_var("REQUIRE_WINRES").1 != Err(std::env::VarError::NotPresent) {
            return Err(format!("embedding Windows resources failed: {e}"));
        }
        println!("cargo:warning=drawcraft.exe built without icon/version resources: {e}");
    }
    Ok(())
}

/// The feed identity from `DRAWCRAFT_VERSION`, else `DRAWCRAFT_OVERRIDE_VERSION` (each else its
/// `VECTORCRAFT_` name): the shared nightly workflow sets the first, this app's own packaging
/// scripts the second.
fn feed_identity() -> Option<String> {
    ["VERSION", "OVERRIDE_VERSION"].into_iter().filter_map(|suffix| build_var(suffix).1.ok().filter(|value| !value.is_empty())).next()
}

/// The build variable `suffix`: its name and value, `DRAWCRAFT_<suffix>` when that is set, else
/// VectorCraft's `VECTORCRAFT_<suffix>`.
fn build_var(suffix: &str) -> (String, Result<String, std::env::VarError>) {
    let own = format!("DRAWCRAFT_{suffix}");
    let name = if std::env::var_os(&own).is_some() { own } else { format!("VECTORCRAFT_{suffix}") };
    let value = std::env::var(&name);
    (name, value)
}

/// Run this script again when either name of the build variable `suffix` changes.
fn rerun_if_changed(suffix: &str) {
    println!("cargo:rerun-if-env-changed=DRAWCRAFT_{suffix}");
    println!("cargo:rerun-if-env-changed=VECTORCRAFT_{suffix}");
}
