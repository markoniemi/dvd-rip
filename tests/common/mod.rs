//! Helpers shared by the integration tests. Each test file uses only some of
//! these, so dead-code warnings are allowed here.
#![allow(dead_code)]

use dvdrip::config::Config;
use dvdrip::tools::Tools;
use std::path::{Path, PathBuf};

pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

pub fn media_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("media")
}

/// Tools resolved on this machine, with the default config.
pub fn tools() -> Tools {
    Tools::resolve(&Config::default())
}

/// The path of a tool that must be installed; the test fails with a pointer to
/// `dvdrip doctor` when it is not.
pub fn tool_path(tools: &Tools, name: &str) -> PathBuf {
    tools
        .get(name)
        .unwrap_or_else(|| panic!("{name} not found; run `dvdrip doctor`"))
        .to_path_buf()
}
