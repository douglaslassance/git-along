//! Git Along keeps your team in sync on what's being worked on across Git clones.
//!
//! This crate exposes the Git Along library surface used by the `git-along` binary
//! and by integration tests. The CLI lives in [`cli`], typed errors in [`error`],
//! and per-command implementations in [`commands`].

pub mod cli;
pub mod commands;
pub mod commit;
pub mod config;
pub mod error;
pub mod hooks;
pub mod migrate;
pub mod operations;
pub mod repository;
pub mod spread;
pub mod store;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod testing;

pub use commit::{Branches, Commit};
pub use config::Config;
pub use repository::{Context, Repository};
pub use spread::CommitSpread;
pub use store::Store;

pub use error::{Error, Result};

/// The release tag this build came from, or the last tag and how far past it: `1.1.0` or `1.1.0+3.gabc1234`.
pub const VERSION: &str = env!("GIT_ALONG_VERSION");
