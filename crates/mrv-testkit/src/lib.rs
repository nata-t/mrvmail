//! Test support for mrvmail: temporary data folders, the benchmark corpus
//! and an HTTP probe. Later phases add fake mail servers here.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod corpus;
mod data_dir;
mod http_probe;

pub use data_dir::TempDataDir;
pub use http_probe::{COUNT_PATH, HttpProbe};
