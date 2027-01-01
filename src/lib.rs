//! Pure logic behind the `dvdrip` binary: config, tool lookup, naming,
//! mkv facts, the process runner and the winget install plan. Everything
//! here is testable without a disc or a drive letter.

#![warn(clippy::all)]

#[macro_use]
extern crate rust_i18n;

// Messages come from locales/<lang>.toml, embedded at compile time. English is the
// fallback for any key a later language file leaves out.
i18n!("locales", fallback = "en");

pub mod cmd_convert;
pub mod cmd_name;
pub mod cmd_rip;
pub mod config;
pub mod episodes;
pub mod install;
pub mod mkv;
pub mod naming;
pub mod proc;
pub mod tools;
