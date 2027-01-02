//! DRAWCraft's environment variables. DRAWCraft is built on VectorCraft and reads the variables
//! VectorCraft documents under its own name first: `DRAWCRAFT_<NAME>`, then `VECTORCRAFT_<NAME>`
//! ([`var_os`]), so a setup made for VectorCraft keeps working.
//!
//! The variables that would make DRAWCraft share VectorCraft's settings folder, single-instance
//! record or control channel when both apps are installed ([`OWN_ONLY`]) are read under DRAWCraft's
//! name alone ([`own_var_os`]); the apps say at start which of VectorCraft's they leave alone
//! ([`ignored_warnings`]).
//!
//! Build scripts can't use this crate: they read both names themselves.

use std::ffi::OsString;

/// DRAWCraft's prefix: `DRAWCRAFT_<NAME>`.
pub const PREFIX: &str = "DRAWCRAFT";
/// VectorCraft's prefix, read after DRAWCraft's for every variable but the [`OWN_ONLY`] ones.
pub const UPSTREAM_PREFIX: &str = "VECTORCRAFT";

/// The variables read under DRAWCraft's name only: the settings folder, a run without preferences
/// and the control channel's port and token. VectorCraft's would point DRAWCraft at VectorCraft's
/// settings, running window or control port.
pub const OWN_ONLY: [&str; 5] = ["CONFIG_DIR", "NO_PREFS", "CONTROL_PORT", "CONTROL_TOKEN", "CONTROL_TOKEN_FILE"];

/// DRAWCraft's name of the variable `suffix`: `DRAWCRAFT_<suffix>`.
pub fn name(suffix: &str) -> String {
    format!("{PREFIX}_{suffix}")
}

/// VectorCraft's name of the variable `suffix`: `VECTORCRAFT_<suffix>`.
pub fn upstream_name(suffix: &str) -> String {
    format!("{UPSTREAM_PREFIX}_{suffix}")
}

/// The value of `DRAWCRAFT_<suffix>` when it is set (empty included), else of `VECTORCRAFT_<suffix>`.
/// Not for the [`OWN_ONLY`] variables.
pub fn var_os(suffix: &str) -> Option<OsString> {
    var_os_in(suffix, |key| std::env::var_os(key))
}

/// [`var_os`] over any variable source, so tests need not touch the process environment.
pub fn var_os_in(suffix: &str, env: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    env(&name(suffix)).or_else(|| env(&upstream_name(suffix)))
}

/// [`var_os`] as text: `None` when the variable found is not valid Unicode.
pub fn var(suffix: &str) -> Option<String> {
    var_os(suffix).and_then(|value| value.into_string().ok())
}

/// The name to show for `suffix` in a message: VectorCraft's when only that one is set, else
/// DRAWCraft's.
pub fn shown_name(suffix: &str) -> String {
    shown_name_in(suffix, |key| std::env::var_os(key))
}

/// [`shown_name`] over any variable source.
pub fn shown_name_in(suffix: &str, env: impl Fn(&str) -> Option<OsString>) -> String {
    let own = name(suffix);
    if env(&own).is_none() && env(&upstream_name(suffix)).is_some() { upstream_name(suffix) } else { own }
}

/// The value of `DRAWCRAFT_<suffix>` alone, for the [`OWN_ONLY`] variables.
pub fn own_var_os(suffix: &str) -> Option<OsString> {
    std::env::var_os(name(suffix))
}

/// The prefix a library that takes one prefix reads the variables `suffixes` under (the title
/// bar's `<PREFIX>_TITLEBAR` and its caption variables): DRAWCraft's when any of them is set under
/// it, else VectorCraft's when any is set under that, else DRAWCraft's.
pub fn prefix_for(suffixes: &[&str]) -> &'static str {
    prefix_for_in(suffixes, |key| std::env::var_os(key))
}

/// [`prefix_for`] over any variable source.
pub fn prefix_for_in(suffixes: &[&str], env: impl Fn(&str) -> Option<OsString>) -> &'static str {
    let any = |prefix: &str| suffixes.iter().any(|suffix| env(&format!("{prefix}_{suffix}")).is_some());
    if !any(PREFIX) && any(UPSTREAM_PREFIX) { UPSTREAM_PREFIX } else { PREFIX }
}

/// One warning for each [`OWN_ONLY`] variable set under VectorCraft's name, which DRAWCraft leaves
/// to VectorCraft. For the log (the desktop app) or standard error (the command line) at start.
pub fn ignored_warnings() -> Vec<String> {
    ignored_warnings_in(|key| std::env::var_os(key))
}

/// [`ignored_warnings`] over any variable source.
pub fn ignored_warnings_in(env: impl Fn(&str) -> Option<OsString>) -> Vec<String> {
    OWN_ONLY
        .iter()
        .filter(|suffix| env(&upstream_name(suffix)).is_some())
        .map(|suffix| format!("{} is set but ignored: it is VectorCraft's, and DRAWCraft reads {} instead", upstream_name(suffix), name(suffix)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(set: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |key| set.iter().find(|(k, _)| *k == key).map(|(_, v)| OsString::from(v))
    }

    #[test]
    fn drawcrafts_name_wins_and_vectorcrafts_fills_in() {
        let both = [("DRAWCRAFT_LOCALE", "de"), ("VECTORCRAFT_LOCALE", "fr")];
        assert_eq!(var_os_in("LOCALE", env(&both)), Some("de".into()));
        assert_eq!(var_os_in("LOCALE", env(&both[1..])), Some("fr".into()));
        assert_eq!(var_os_in("LOCALE", env(&[])), None);
        // An empty value of DRAWCraft's own still overrides VectorCraft's.
        assert_eq!(var_os_in("LOCALE", env(&[("DRAWCRAFT_LOCALE", ""), ("VECTORCRAFT_LOCALE", "fr")])), Some("".into()));
        assert_eq!(shown_name_in("LOCALE", env(&both[1..])), "VECTORCRAFT_LOCALE");
        assert_eq!(shown_name_in("LOCALE", env(&both)), "DRAWCRAFT_LOCALE");
    }

    #[test]
    fn vectorcrafts_settings_and_control_variables_are_only_warned_about() {
        let set = [("VECTORCRAFT_CONFIG_DIR", "/vc"), ("VECTORCRAFT_CONTROL_TOKEN", "t"), ("DRAWCRAFT_NO_PREFS", "1")];
        let warnings = ignored_warnings_in(env(&set));
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].starts_with("VECTORCRAFT_CONFIG_DIR") && warnings[0].contains("DRAWCRAFT_CONFIG_DIR"), "{warnings:?}");
        assert!(ignored_warnings_in(env(&[])).is_empty());
    }

    #[test]
    fn a_library_prefix_follows_the_name_that_is_set() {
        let group = ["TITLEBAR", "CAPTION_STYLE"];
        assert_eq!(prefix_for_in(&group, env(&[])), PREFIX);
        assert_eq!(prefix_for_in(&group, env(&[("VECTORCRAFT_CAPTION_STYLE", "breeze")])), UPSTREAM_PREFIX);
        assert_eq!(prefix_for_in(&group, env(&[("VECTORCRAFT_CAPTION_STYLE", "breeze"), ("DRAWCRAFT_TITLEBAR", "app")])), PREFIX);
    }
}
