mod folder_properties_repo;
mod folders_repo;
mod remote_folders_repo;
mod tree;

pub use folder_properties_repo::{get_folder_property, set_folder_property};
pub use folders_repo::{NewFolder, find_folder, insert_folder, recount_folder, set_folder_counts};
pub use remote_folders_repo::{
    NewRemoteFolder, RemoteFolderPatch, RemoteFolderRow, SUBSCRIBED_PROPERTY, delete_folder,
    insert_remote_folder, list_remote_folders, set_folder_sort_order, update_remote_folder,
};
pub use tree::folder_tree;

#[cfg(test)]
#[path = "folders_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "remote_folders_tests.rs"]
mod remote_folders_tests;
