//! Pure logic behind the `dvdrip` binary: config, tool lookup, naming,
//! mkv facts, the process runner and the winget install plan. Everything
//! here is testable without a disc or a drive letter.

#![warn(clippy::all)]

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
