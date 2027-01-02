//! `cargo xtask family`: checks that this repository's `packaging/dev-family.json` says the same as
//! the copy in every sibling repository (ported from DraftCraft's `xtask/src/family.rs`). Each DEV
//! app keeps a copy of the table so its own guard runs offline; this is what keeps the copies from
//! drifting (a row added to one and forgotten in another would let two apps share an identity
//! without any guard noticing).
//!
//! `cargo xtask family` fetches the siblings' copies listed under `copies` with `gh api` (their
//! default branch). `cargo xtask family --against FILE...` compares with local files instead, for
//! branches that are not merged yet. The `self` entry and the prose of `about` differ per
//! repository and are ignored; the `apps`, `retired`, `copies`, `devApps` and `otherApps` entries
//! must be equal.

use std::path::Path;

use serde_json::Value;

const FILE: &str = "packaging/dev-family.json";
const COMPARED: [&str; 5] = ["apps", "retired", "copies", "devApps", "otherApps"];

pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    let mine = read(&root.join(FILE))?;
    let me = mine["self"].as_str().ok_or("dev-family.json has no `self`")?.to_string();
    let mut others: Vec<(String, Value)> = Vec::new();
    if args.first() == Some(&"--against") {
        if args.len() < 2 {
            return Err("--against needs at least one file".into());
        }
        for path in &args[1..] {
            others.push(((*path).to_string(), read(Path::new(path))?));
        }
    } else if let Some(unknown) = args.first() {
        return Err(format!("unknown argument `{unknown}`; use `family` or `family --against FILE...`"));
    } else {
        let copies = mine["copies"].as_object().ok_or("dev-family.json has no `copies`")?;
        for (app, repo) in copies {
            if *app == me {
                continue;
            }
            let repo = repo.as_str().ok_or_else(|| format!("copies.{app} is not a repository name"))?;
            match fetch(repo)? {
                Some(value) => others.push((format!("{repo} ({app})"), value)),
                None => println!("{repo}: no {FILE} on its default branch yet, skipped"),
            }
        }
    }
    let mut failed = false;
    for (name, other) in &others {
        let differences = differences(&mine, other);
        if differences.is_empty() {
            println!("{name}: same table");
        } else {
            failed = true;
            println!("{name}: differs from this repository's {FILE}:");
            for d in differences {
                println!("  {d}");
            }
        }
    }
    if failed {
        return Err(format!(
            "the copies of {FILE} disagree: make them equal in the same change (the checklist is docs/app-identity.md in DraftCraft-DEV/DraftCraft)"
        ));
    }
    Ok(())
}

fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The sibling's file from its default branch, or `None` when it has none yet.
fn fetch(repo: &str) -> Result<Option<Value>, String> {
    let out = std::process::Command::new("gh")
        .args(["api", "-H", "Accept: application/vnd.github.raw+json", &format!("repos/{repo}/contents/{FILE}")])
        .output()
        .map_err(|e| format!("could not run `gh` to read {repo}: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        if why.contains("404") || why.contains("Not Found") {
            return Ok(None);
        }
        return Err(format!("reading {repo}: {}", why.trim()));
    }
    serde_json::from_slice(&out.stdout).map(Some).map_err(|e| format!("{repo}: {FILE} is not JSON: {e}"))
}

/// Lists of strings compare as sets: the order of values in a row means nothing.
fn normalize(value: &Value) -> Value {
    match value {
        Value::Array(items) if items.iter().all(Value::is_string) => {
            let mut strings: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
            strings.sort_unstable();
            Value::Array(strings.into_iter().map(|s| Value::String(s.to_string())).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(map.iter().map(|(k, v)| (k.clone(), normalize(v))).collect()),
        other => other.clone(),
    }
}

/// What differs between two copies, one line each; empty when they agree.
fn differences(a: &Value, b: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for key in COMPARED {
        let (x, y) = (normalize(&a[key]), normalize(&b[key]));
        if x == y {
            continue;
        }
        match (x.as_object(), y.as_object()) {
            (Some(x), Some(y)) => {
                for name in x.keys().chain(y.keys()).collect::<std::collections::BTreeSet<_>>() {
                    match (x.get(name), y.get(name)) {
                        (Some(_), None) => out.push(format!("{key}.{name} is only in this repository")),
                        (None, Some(_)) => out.push(format!("{key}.{name} is only in the other copy")),
                        (Some(p), Some(q)) if p != q => match (p.as_object(), q.as_object()) {
                            (Some(p), Some(q)) => {
                                for kind in p.keys().chain(q.keys()).collect::<std::collections::BTreeSet<_>>() {
                                    if p.get(kind) != q.get(kind) {
                                        out.push(format!("{key}.{name}.{kind}: {} here, {} there", show(p.get(kind)), show(q.get(kind))));
                                    }
                                }
                            }
                            _ => out.push(format!("{key}.{name} differs")),
                        },
                        _ => {}
                    }
                }
            }
            _ => out.push(format!("{key} differs")),
        }
    }
    out
}

fn show(value: Option<&Value>) -> String {
    value.map_or_else(|| "nothing".to_string(), Value::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn table() -> Value {
        json!({
            "self": "drawcraft",
            "about": "one",
            "apps": {"drawcraft": {"linuxPackages": ["drawcraft"], "windowsUpgradeCodes": ["A", "B"]}, "draftcraft": {"linuxPackages": ["draftcraft"]}},
            "retired": [{"app": "draftcraft", "windowsUpgradeCode": "C"}],
            "copies": {"drawcraft": "DraftCraft-DEV/DRAWCraft", "draftcraft": "DraftCraft-DEV/DraftCraft"}
        })
    }

    #[test]
    fn the_same_table_agrees_whatever_its_self_prose_and_order() {
        let mut other = table();
        other["self"] = json!("draftcraft");
        other["about"] = json!("another sentence");
        other["apps"]["drawcraft"]["windowsUpgradeCodes"] = json!(["B", "A"]);
        assert!(differences(&table(), &other).is_empty());
    }

    #[test]
    fn a_row_added_to_one_copy_only_is_reported() {
        let mut other = table();
        other["apps"]["vectorcraft"] = json!({"linuxPackages": ["vectorcraft"]});
        assert_eq!(differences(&table(), &other), ["apps.vectorcraft is only in the other copy"]);
        assert_eq!(differences(&other, &table()), ["apps.vectorcraft is only in this repository"]);
    }

    #[test]
    fn a_changed_value_names_the_app_and_kind() {
        let mut other = table();
        other["apps"]["draftcraft"]["linuxPackages"] = json!(["draft"]);
        assert_eq!(differences(&table(), &other), [r#"apps.draftcraft.linuxPackages: ["draftcraft"] here, ["draft"] there"#]);
    }

    #[test]
    fn a_kind_added_to_one_copy_only_is_reported() {
        let mut other = table();
        other["apps"]["draftcraft"]["windowsClassIds"] = json!([]);
        assert_eq!(differences(&table(), &other), ["apps.draftcraft.windowsClassIds: nothing here, [] there"]);
    }

    #[test]
    fn retired_codes_and_the_repository_list_are_compared_too() {
        let mut other = table();
        other["retired"] = json!([]);
        other["copies"]["draftcraft"] = json!("somewhere/else");
        assert_eq!(differences(&table(), &other).len(), 2);
    }

    /// This repository's table agrees with a copy of it that only another repository's `self` and
    /// prose set apart, and it lists itself among the copies.
    #[test]
    fn this_repositorys_table_agrees_with_a_siblings_rendering_of_it() {
        let mine = read(&crate::root().join(FILE)).unwrap();
        let mut sibling = mine.clone();
        sibling["self"] = json!("draftcraft");
        sibling["about"] = json!("the same table, described in another repository");
        assert!(differences(&mine, &sibling).is_empty());
        assert_eq!(mine["self"], "drawcraft");
        let copies = mine["copies"].as_object().unwrap();
        assert_eq!(copies.get("drawcraft"), Some(&json!("DraftCraft-DEV/DRAWCraft")), "this repository lists itself under `copies`");
    }

    #[test]
    fn unknown_arguments_and_an_empty_against_are_refused() {
        assert!(run(&crate::root(), &["--against"]).is_err_and(|e| e.contains("at least one file")));
        assert!(run(&crate::root(), &["--nope"]).is_err_and(|e| e.contains("unknown argument `--nope`")));
    }
}
