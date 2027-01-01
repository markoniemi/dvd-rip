//! The message catalogue against the code that prints from it. Every `t!` key used by
//! `cmd_rip.rs` and `cmd_convert.rs` must exist in `locales/en.toml`, every key in the
//! file must be used, and each `%{name}` in a message must be passed by the call site.

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const COMMANDS: [&str; 2] = ["src/cmd_rip.rs", "src/cmd_convert.rs"];

fn repo_file(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The catalogue, flattened: `[convert]` with `done = ...` becomes `convert.done`.
fn catalogue() -> BTreeMap<String, String> {
    let table: toml::Table = toml::from_str(&repo_file("locales/en.toml")).unwrap();
    let mut out = BTreeMap::new();
    flatten("", &table, &mut out);
    out
}

fn flatten(prefix: &str, table: &toml::Table, out: &mut BTreeMap<String, String>) {
    for (name, value) in table {
        let key = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        match value {
            toml::Value::Table(inner) => flatten(&key, inner, out),
            toml::Value::String(text) => {
                out.insert(key, text.clone());
            }
            other => panic!("{key} is not a message: {other:?}"),
        }
    }
}

/// Each `t!("key", ...)` call in the command sources, with the text of its argument
/// list, so the placeholders can be checked against what is passed.
fn calls() -> Vec<(String, String)> {
    // `\b` keeps `format!("...")` from matching as a `t!` call. Group 1 is the '('.
    let opener = Regex::new(r#"\bt!(\(\s*"([^"]+)")"#).unwrap();
    let mut out = Vec::new();
    for rel in COMMANDS {
        let src = repo_file(rel);
        for caps in opener.captures_iter(&src) {
            let open = caps.get(1).unwrap().start();
            out.push((caps[2].to_string(), argument_text(&src[open..])));
        }
    }
    out
}

/// The text between a '(' and its matching ')'. Input starts at the '('.
fn argument_text(from_open: &str) -> String {
    let mut depth = 0usize;
    for (i, c) in from_open.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return from_open[1..i].to_string();
        }
    }
    panic!("unclosed t! call: {from_open}");
}

fn placeholders(text: &str) -> BTreeSet<String> {
    let re = Regex::new(r"%\{(\w+)\}").unwrap();
    re.captures_iter(text).map(|c| c[1].to_string()).collect()
}

fn passed_arguments(args: &str) -> BTreeSet<String> {
    let re = Regex::new(r"\b(\w+)\s*=").unwrap();
    re.captures_iter(args).map(|c| c[1].to_string()).collect()
}

#[test]
fn every_key_used_exists_in_the_catalogue() {
    let file = catalogue();
    let missing: Vec<String> = calls()
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| !file.contains_key(key))
        .collect();
    assert!(
        missing.is_empty(),
        "keys missing from locales/en.toml: {missing:?}"
    );
}

#[test]
fn every_key_in_the_catalogue_is_used() {
    let used: BTreeSet<String> = calls().into_iter().map(|(key, _)| key).collect();
    let unused: Vec<String> = catalogue()
        .into_keys()
        .filter(|k| !used.contains(k))
        .collect();
    assert!(unused.is_empty(), "keys no command uses: {unused:?}");
}

#[test]
fn each_placeholder_is_passed_by_the_call_that_uses_it() {
    let file = catalogue();
    for (key, args) in calls() {
        let text = &file[&key];
        assert_eq!(
            placeholders(text),
            passed_arguments(&args),
            "placeholders in {key} do not match the arguments passed"
        );
    }
}
