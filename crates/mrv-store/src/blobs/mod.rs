//! The content-addressed blob store: raw messages, compressed, named by their
//! blake3 hash (decision 0003, 06-data-model "Blob store").

mod blob_hash;
mod blob_store;
mod blob_writer;
mod layout;

pub use blob_hash::{BadBlobHash, BlobHash};
pub use blob_store::BlobStore;
pub use blob_writer::BlobWriter;
pub use layout::{path_for, tmp_dir};
