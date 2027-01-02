//! Checks on the native package definitions that need no packaging tools, so they run on every
//! platform with the workspace tests (the Windows Installer checks themselves need Windows:
//! `packaging/windows/check-install-policy.ps1`). Ported from DraftCraft's `xtask/src/packaging.rs`:
//! `packaging/dev-family.json` lists the identity of every app that may be installed beside
//! DRAWCraft (VectorCraft above all, which DRAWCraft is built on), and these tests hold DRAWCraft's
//! packaging to its own row (docs/app-identity.md in DraftCraft has the checklist).

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use serde_json::Value;

    fn read(path: &str) -> String {
        std::fs::read_to_string(crate::root().join(path)).unwrap()
    }

    /// The value of `attr="…"` in the first element of `xml` that starts with `element`.
    fn attr<'a>(xml: &'a str, element: &str, attr: &str) -> &'a str {
        let start = xml.find(element).unwrap_or_else(|| panic!("no {element}"));
        let tag = &xml[start..start + xml[start..].find('>').unwrap()];
        let at = tag.find(&format!(" {attr}=\"")).unwrap_or_else(|| panic!("{element} has no {attr}")) + attr.len() + 3;
        &tag[at..at + tag[at..].find('"').unwrap()]
    }

    /// `packaging/dev-family.json`: the identity each app has on a computer, and which apps are DEV apps.
    fn family() -> Value {
        serde_json::from_str(&read("packaging/dev-family.json")).unwrap()
    }

    /// The kinds of identity every app's row lists (an empty list when it has none).
    const KINDS: [&str; 14] = [
        "windowsUpgradeCodes",
        "windowsComponentGuids",
        "windowsClassIds",
        "windowsRegistryKeys",
        "windowsProgIds",
        "windowsExe",
        "macBundleIds",
        "linuxAppIds",
        "linuxPackages",
        "settingsFolders",
        "controlTokenPrefixes",
        "urlSchemes",
        "defaultPorts",
        "mcpServerNames",
    ];

    /// Values an app has set aside and does not use yet (DRAWCraft's ProgIDs for the next upstream
    /// merge). A row may list them; no other app may take them.
    const RESERVED: [&str; 2] = ["reservedWindowsGuids", "reservedWindowsProgIds"];

    /// The identity kinds whose values are specific enough to look for in another app's files
    /// (a bare name such as `vectorcraft` also occurs in prose, crate names and comments; those
    /// kinds are only compared across apps).
    const STRICT: [&str; 10] = [
        "windowsUpgradeCodes",
        "windowsComponentGuids",
        "windowsClassIds",
        "windowsRegistryKeys",
        "windowsProgIds",
        "macBundleIds",
        "linuxAppIds",
        "controlTokenPrefixes",
        "reservedWindowsGuids",
        "reservedWindowsProgIds",
    ];

    /// Kinds whose values are one set across kinds: a GUID or a ProgID is taken whatever it
    /// identifies, so a reserved GUID may not be another app's component GUID either.
    fn namespace(kind: &str) -> &str {
        match kind {
            "windowsUpgradeCodes" | "windowsComponentGuids" | "windowsClassIds" | "reservedWindowsGuids" => "GUID",
            "windowsProgIds" | "reservedWindowsProgIds" => "ProgID",
            other => other,
        }
    }

    /// Another app's document type that DRAWCraft's packaging names on purpose: the macOS bundle
    /// imports VectorCraft's UTI and opens those files as an alternate, never as their owner
    /// (`packaging/macos/Info.plist.in` and the Quick Look plists).
    const OTHER_APPS_TYPES: [&str; 1] = ["ai.storyteller.vectorcraft.document"];

    /// The Rust files that hold DRAWCraft's identity, searched with the packaging.
    const IDENTITY_SOURCES: [&str; 7] = [
        // The app, window and nightly ids and the craft settings id.
        "crates/ui-egui/src/os_window.rs",
        "crates/ui-egui/src/settings.rs",
        // The updater's app: id, repository and bundle id.
        "crates/ui-egui/src/lib.rs",
        // The ArtCraft Launcher id, the agents folder and the app the CLI starts.
        "crates/mcp/src/agents.rs",
        // The settings folder and the portable marker.
        "apps/vectorcraft/src/profile.rs",
        // The thumbnail handler's class id and extensions.
        "apps/vectorcraft-thumbnail-handler/src/lib.rs",
        // The plug-in grant key's keychain item.
        "crates/engine/src/store/grant_keys.rs",
    ];

    /// The values of `kind` in `app`: an empty list for a [`RESERVED`] kind the row leaves out.
    fn values(app: &Value, kind: &str) -> Vec<String> {
        match app.get(kind) {
            None if RESERVED.contains(&kind) => Vec::new(),
            list => list
                .and_then(Value::as_array)
                .unwrap_or_else(|| panic!("{kind} is not a list"))
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
        }
    }

    /// The text of every file that carries DRAWCraft's identity, with JSON's doubled backslashes
    /// undone, so a registry key reads the same in the manifest as in the `.wxs`.
    fn identity_files() -> Vec<(String, String)> {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else {
                    out.push(p);
                }
            }
        }
        let root = crate::root();
        let mut paths = Vec::new();
        walk(&root.join("packaging"), &mut paths);
        paths.extend(IDENTITY_SOURCES.iter().map(|p| root.join(p)));
        paths
            .into_iter()
            .filter(|p| p.file_name().is_none_or(|n| n != "dev-family.json") && p.extension().is_none_or(|e| e != "md"))
            .filter_map(|p| {
                let text = std::fs::read_to_string(&p).ok()?;
                let name = p.strip_prefix(&root).unwrap().display().to_string().replace('\\', "/");
                Some((name, text.replace("\\\\", "\\")))
            })
            .collect()
    }

    /// Every app is listed once as a DEV app or as another community's, every row lists the same
    /// kinds, and only DEV apps have a copy of this table.
    #[test]
    fn every_app_is_either_a_dev_app_or_another_apps() {
        let family = family();
        let apps = family["apps"].as_object().unwrap();
        let dev: Vec<&str> = family["devApps"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let other = family["otherApps"].as_object().unwrap();
        for (name, row) in apps {
            let is_dev = dev.contains(&name.as_str());
            let is_other = other.contains_key(name);
            assert!(is_dev != is_other, "`{name}` must be in exactly one of devApps and otherApps");
            // Every kind, as an empty list when the app has none, and no other key but the reserved ones.
            let kinds: BTreeSet<&str> = row.as_object().unwrap().keys().map(String::as_str).filter(|kind| !RESERVED.contains(kind)).collect();
            assert_eq!(kinds, BTreeSet::from(KINDS), "`{name}` must list exactly the identity kinds");
        }
        for name in dev.iter().copied().chain(other.keys().map(String::as_str)) {
            assert!(apps.contains_key(name), "`{name}` is in devApps or otherApps but has no row in apps");
        }
        for name in family["copies"].as_object().unwrap().keys() {
            assert!(dev.contains(&name.as_str()), "`{name}` has a copy of this table but is not a DEV app");
        }
        assert_eq!(family["self"], "drawcraft");
        assert!(dev.contains(&"drawcraft"), "DRAWCraft is a DEV app");
        assert!(other.contains_key("vectorcraft"), "VectorCraft, which DRAWCraft is built on, belongs to another community");
    }

    /// The first time two apps shared an installer identity, each removed the other (DraftCraft
    /// #35). No identity value may belong to two apps, whatever the kind: upgrade code, component
    /// GUID, class id, registry key, ProgID, bundle id, Linux id, package, settings folder, token,
    /// URL scheme, default port, MCP server name, or a value set aside for later. GUIDs are one set
    /// whatever they identify, and so are ProgIDs.
    #[test]
    fn no_two_family_apps_share_an_identity() {
        let family = family();
        let apps = family["apps"].as_object().unwrap();
        assert!(apps.len() >= 6, "DraftCraft, SteelCraft, DRAWCraft, CADCraft, SolidCraft and VectorCraft are all listed");
        let mut seen: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
        for (name, app) in apps {
            for (kind, list) in app.as_object().unwrap() {
                let own: BTreeSet<String> = list.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_ascii_lowercase()).collect();
                for value in own {
                    let key = (namespace(kind).to_string(), value.clone());
                    if let Some((other, other_kind)) = seen.insert(key, (name.clone(), kind.clone())) {
                        panic!("`{value}` is {other}'s {other_kind} and {name}'s {kind}: two apps would replace or block each other");
                    }
                }
            }
        }
        // A retired value is matched only by its version range, never claimed as an identity: it
        // is another app's upgrade code, and the app it was retired from no longer lists it.
        for retired in family["retired"].as_array().unwrap() {
            let code = retired["windowsUpgradeCode"].as_str().unwrap().to_ascii_uppercase();
            let app = retired["app"].as_str().unwrap();
            let owners: Vec<&String> = apps.iter().filter(|(_, row)| values(row, "windowsUpgradeCodes").contains(&code)).map(|(n, _)| n).collect();
            assert_eq!(owners.len(), 1, "the retired code {code} is exactly one app's");
            assert_ne!(owners[0], app, "{app} no longer claims the retired code {code}");
        }
    }

    /// The table cannot drift from the packaging: every value DRAWCraft declares is used by its
    /// files, a value it set aside is not used yet, the installer declares no other component
    /// GUID, and no other app's value appears.
    #[test]
    fn drawcraft_packaging_uses_its_own_identity_and_no_other_apps() {
        let family = family();
        let me = family["self"].as_str().unwrap();
        assert_eq!(me, "drawcraft");
        let files = identity_files();
        assert!(files.len() > 5, "the packaging files were found");
        for source in IDENTITY_SOURCES {
            assert!(files.iter().any(|(name, _)| name == source), "{source} was read");
        }
        let everything: String = files.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
        let everything_lower = everything.to_ascii_lowercase();
        let apps = family["apps"].as_object().unwrap();

        // Everything DRAWCraft declares is in use, case aside. The MCP server names are the ones
        // the setup instructions register (docs/mcp.md), not a packaging file's.
        let mcp = read("docs/mcp.md");
        for kind in KINDS {
            for value in values(&apps[me], kind) {
                match kind {
                    "urlSchemes" => {}
                    "mcpServerNames" => {
                        assert!(mcp.contains(&format!("claude mcp add {value} ")), "docs/mcp.md registers no `{value}` server")
                    }
                    _ => assert!(
                        everything_lower.contains(&value.to_ascii_lowercase()),
                        "{kind} `{value}` is declared in dev-family.json but no packaging file uses it"
                    ),
                }
            }
        }
        // The docs register no server under another app's name.
        for (name, other) in apps.iter().filter(|(name, _)| name.as_str() != me) {
            for value in values(other, "mcpServerNames") {
                assert!(!mcp.contains(&format!("claude mcp add {value} ")), "docs/mcp.md registers {name}'s MCP server name `{value}`");
                assert!(!mcp.contains(&format!("\"{value}\": {{")), "docs/mcp.md configures {name}'s MCP server name `{value}`");
            }
        }

        // What DRAWCraft set aside is not used yet: move a value to windowsComponentGuids or
        // windowsProgIds when the installer starts using it.
        for guid in values(&apps[me], "reservedWindowsGuids") {
            assert!(!everything_lower.contains(&guid.to_ascii_lowercase()), "the reserved GUID {guid} is used: move it to its kind");
        }
        let windows: String = files.iter().filter(|(name, _)| name.starts_with("packaging/windows/")).map(|(_, t)| t.as_str()).collect();
        for prog_id in values(&apps[me], "reservedWindowsProgIds") {
            assert!(!windows.contains(&prog_id), "the reserved ProgID {prog_id} is used: move it to windowsProgIds");
        }

        // The installer's component GUIDs are exactly the declared ones.
        let wxs = read("packaging/windows/drawcraft.wxs").to_ascii_uppercase();
        let mut in_wxs: Vec<String> = wxs.match_indices(" GUID=\"").map(|(i, _)| wxs[i + 7..i + 7 + 36].to_string()).collect();
        in_wxs.sort();
        let mut declared: Vec<String> = values(&apps[me], "windowsComponentGuids").iter().map(|g| g.to_ascii_uppercase()).collect();
        declared.sort();
        assert_eq!(in_wxs, declared, "every component GUID in drawcraft.wxs is declared in dev-family.json, and the other way round");

        // No other app's identity appears anywhere in DRAWCraft's packaging or identity sources,
        // except another app's document type that DRAWCraft opens as an alternate.
        for (name, other) in apps {
            if name == me {
                continue;
            }
            for kind in STRICT {
                for value in values(other, kind) {
                    let needle = value.to_ascii_lowercase();
                    for (file, text) in &files {
                        for line in text.lines() {
                            let line_lower = OTHER_APPS_TYPES.iter().fold(line.to_ascii_lowercase(), |l, t| l.replace(t, ""));
                            assert!(!line_lower.contains(&needle), "{file} uses {name}'s {kind} `{value}`: {line}");
                        }
                    }
                }
            }
        }
    }

    /// The identity the Windows installer registers is DRAWCraft's own, so it installs, upgrades and
    /// uninstalls beside VectorCraft in either order: its own upgrade code (the one the policy
    /// checker expects), no Upgrade row for another app's code, its own thumbnail handler class for
    /// `.drawcraft` alone, and its own folder in the DEV suite folder.
    #[test]
    fn the_windows_installer_has_its_own_identity_and_leaves_vectorcraft_alone() {
        let family = family();
        let mine = &family["apps"]["drawcraft"];
        let wxs = read("packaging/windows/drawcraft.wxs");
        let policy: Value = serde_json::from_str(&read("packaging/windows/install-policy.json")).unwrap();
        let code = attr(&wxs, "<Package ", "UpgradeCode");
        assert_eq!(policy["upgradeCode"], code);
        assert_eq!(values(mine, "windowsUpgradeCodes"), [code]);
        // No DRAWCraft release ever shipped with another app's code, so none is replaced by range.
        assert!(!wxs.contains("<Upgrade "), "drawcraft.wxs replaces another app's installs");
        // Its class ids are the declared ones, and the handler registers for .drawcraft only: an
        // extension's ShellEx key holds one handler, so taking .vectorcraft or .vctemplate would
        // take VectorCraft's thumbnails and delete them on uninstall.
        let class_ids: BTreeSet<&str> = wxs.match_indices("CLSID\\{").map(|(i, _)| &wxs[i + 7..i + 7 + 36]).collect();
        let declared: Vec<String> = values(mine, "windowsClassIds");
        assert_eq!(class_ids.into_iter().collect::<Vec<_>>(), declared, "drawcraft.wxs registers the declared class ids");
        let extensions: Vec<&str> = wxs.match_indices("\\ShellEx\\").map(|(i, _)| wxs[..i].rsplit("Software\\Classes\\").next().unwrap()).collect();
        assert_eq!(extensions, [".drawcraft"], "the thumbnail handler's extensions");
        // Its folder: DEV\DRAWCraft, never VectorCraft's ArtCraft\VectorCraft.
        assert_eq!(attr(&wxs, "<Directory Id=\"CraftSuiteFolder\"", "Name"), "DEV");
        assert_eq!(attr(&wxs, "<Directory Id=\"INSTALLFOLDER\"", "Name"), "DRAWCraft");
        let wxi = read("packaging/windows/install-policy.wxi");
        for folder in ["Programs\\DEV\\DRAWCraft\\", "\\DEV\\DRAWCraft\\"] {
            assert!(wxi.contains(folder), "install-policy.wxi's default folders are under {folder}");
        }
        assert!(!wxi.contains("ArtCraft") && !wxs.contains("ArtCraft"), "nothing installs in the ArtCraft suite folder");
    }
}
