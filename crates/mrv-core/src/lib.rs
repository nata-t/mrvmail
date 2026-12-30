//! The mrv-core facade. It knows nothing about Tauri: the desktop app, the
//! `mrv` CLI and tests all drive mail through [`Core`].
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod account_setup;
mod attachments;
mod config;
mod connectivity;
mod content;
mod core;
mod error;
mod events;
mod folders;
mod info;
mod jobs;
mod logging;
mod notify;
mod remote;
mod settings;
mod sleep;
mod sync_events;
mod sync_service;
mod sync_status;
mod thread;

pub use crate::core::{Core, DATABASE_FILE};
pub use account_setup::AppAccountSetup;
pub use attachments::AttachmentOpen;
pub use config::{Browser, CoreConfig, DATA_DIR_ENV};
pub use connectivity::forward_connectivity;
pub use content::{
    BASE_HEADERS, Content, ContentResponse, ContentRoute, FRAME_HEIGHT_REPORTER, FRAME_SCRIPT,
    PART_CSP, Theme, body_document, content_disposition, csp_for, part_url, reader_style,
    reporter_hash,
};
pub use error::CoreError;
pub use events::{CoreEvent, EventBus};
pub use info::CoreInfo;
pub use logging::{LogGuard, init_logging};
pub use mrv_store::SettingScope;
pub use notify::{
    BURST, JUNK_SCORE, NewMailNotice, NoticeBursts, NoticeMessage, NoticeOptions, NoticeSource,
    NotifyBatch, NotifyFolder, NotifyInput, NotifyMessage, build_notice, cut_preview,
    notifiable_messages,
};
pub use settings::{MAX_SETTING_BYTES, SettingKey, SettingsService};
pub use sleep::forward_wakes;
pub use sync_service::SyncService;
