//! The scenarios the benches time: the open-view ones on the prepared
//! corpus, and B10's new-mail latency on the local Dovecot.

mod latency_sink;
pub mod new_mail_latency;

use std::path::{Path, PathBuf};

use anyhow::Context;
use mrv_core::{Core, CoreConfig};
use mrv_types::{FolderId, FolderNode, ViewHandle, ViewOptions, ViewSpec, ViewWindow};

/// The prepared data folder: a core with the corpus imported (`just bench-prepare`).
pub const DATA_ENV: &str = "MRV_BENCH_DATA";
/// Rows the list asks for first (`PAGE_SIZE` in the app).
pub const FIRST_WINDOW: u32 = 100;

/// `MRV_BENCH_DATA`, which must hold an imported corpus.
///
/// # Errors
///
/// If the variable is unset or the folder has no database.
pub fn bench_data() -> anyhow::Result<PathBuf> {
    let dir = std::env::var_os(DATA_ENV)
        .map(PathBuf::from)
        .with_context(|| format!("{DATA_ENV} is unset; run `just bench-prepare` first"))?;
    anyhow::ensure!(
        dir.join(mrv_core::DATABASE_FILE).is_file(),
        "{} has no database; run `just bench-prepare` first",
        dir.display()
    );
    Ok(dir)
}

/// The core on `data`, as the app opens it.
///
/// # Errors
///
/// If the database can't be opened.
pub fn open_core(data: &Path) -> anyhow::Result<Core> {
    Ok(Core::open(CoreConfig::new(data.to_owned()))?)
}

fn flatten(nodes: &[FolderNode], out: &mut Vec<(FolderId, u32)>) {
    for node in nodes {
        out.push((node.id, node.total_count));
        flatten(&node.children, out);
    }
}

/// The folder with the most messages: the corpus's Inbox.
///
/// # Errors
///
/// If the folders can't be read or there are none.
pub async fn largest_folder(core: &Core) -> anyhow::Result<FolderId> {
    let mut folders = Vec::new();
    flatten(&core.mailbox().list_folders().await?, &mut folders);
    folders
        .into_iter()
        .filter(|(id, _)| id.0 > 0)
        .max_by_key(|(_, total)| *total)
        .map(|(id, _)| id)
        .context("no folders; is the corpus imported?")
}

/// An open view and the rows it showed first.
pub struct BenchView {
    pub handle: ViewHandle,
    pub first: ViewWindow,
}

// ANCHOR: open_first_window
/// B3: open a folder's view and fetch its first window, as the list does
/// when a folder is picked.
///
/// # Errors
///
/// If the view can't be opened or read.
pub async fn open_first_window(
    core: &Core,
    folder: FolderId,
    options: ViewOptions,
) -> anyhow::Result<BenchView> {
    let views = core.mailbox().views();
    let handle = views.open_view(ViewSpec::Folder(folder), options).await?;
    let first = views.view_window(handle, 0, FIRST_WINDOW).await?;
    Ok(BenchView { handle, first })
}
// ANCHOR_END: open_first_window

// ANCHOR: switch_options
/// B5: change an open view's sort or threading and fetch its first window.
///
/// # Errors
///
/// If the view is gone or can't be read.
pub async fn switch_options(
    core: &Core,
    handle: ViewHandle,
    options: ViewOptions,
) -> anyhow::Result<ViewWindow> {
    let views = core.mailbox().views();
    views.update_view(handle, options).await?;
    Ok(views.view_window(handle, 0, FIRST_WINDOW).await?)
}
// ANCHOR_END: switch_options
