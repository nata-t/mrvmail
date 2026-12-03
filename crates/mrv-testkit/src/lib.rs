//! Test support for mrvmail. Later phases add fixtures and fake servers here.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod data_dir;

pub use data_dir::TempDataDir;
