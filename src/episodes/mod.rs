//! Episode classification: a pure port of `Scripts/NameEpisodes.ps1`.
//!
//! [`facts`] does the arithmetic on one title, [`rules`] classifies a season's
//! titles as episodes, Play Alls, duplicates or unplaced, and [`plan`] numbers
//! them and works out where each one goes. Nothing here touches the disk.

pub mod facts;
pub mod plan;
pub mod rules;
