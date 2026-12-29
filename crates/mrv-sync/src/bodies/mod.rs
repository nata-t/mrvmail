//! Message bodies after the headers: fetched when a message is opened
//! (9.7) and, for messages too large to keep whole, the parts the reader
//! asks for (9.7.4). The prefetch job (9.8) uses the same service.
mod body_service;
mod in_flight;
mod part_cache;
mod partial;

pub use body_service::{BodyPriority, BodyService, FULL_FETCH_MAX_KB, FULL_FETCH_MAX_KB_DEFAULT};
pub use part_cache::PartCache;
pub use partial::attachments_from_structure;

#[cfg(test)]
#[path = "body_service_tests.rs"]
mod body_service_tests;
