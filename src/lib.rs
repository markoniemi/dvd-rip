//! Pure logic behind the `dvdrip` binary: config, tool lookup, naming,
//! mkv facts, the process runner and the winget install plan. Everything
//! here is testable without a disc or a drive letter.

pub mod config;
pub mod install;
pub mod mkv;
pub mod naming;
pub mod proc;
pub mod tools;
