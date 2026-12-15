//! Test support for mrvmail: temporary data folders and the benchmark corpus.
//! Later phases add fake servers here.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod corpus;
mod data_dir;

pub use data_dir::TempDataDir;
