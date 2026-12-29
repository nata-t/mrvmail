//! The attachment rows of a message whose body is stored only in part:
//! they come from `BODYSTRUCTURE`, by the same rules the Phase 5 parser
//! applies to a stored message, so the list is complete even when the
//! bytes aren't.
use mrv_mime::{CidRefs, PartId, attachment_list};
use mrv_store::NewAttachment;
use mrv_types::BodyPart;

use crate::folder_sync::part_node;

/// The attachment rows for `structure`, as `attachment_list` would list
/// them from the full message.
#[must_use]
pub fn attachments_from_structure(structure: &BodyPart) -> Vec<NewAttachment> {
    let tree = part_node(structure, PartId::root());
    attachment_list(&tree, &CidRefs::default())
        .into_iter()
        .map(|info| NewAttachment {
            part_id: info.part_id.to_string(),
            filename: Some(info.file_name),
            mime_type: info.content_type,
            size: Some(info.size),
            content_id: info.content_id,
            is_inline: info.is_inline,
        })
        .collect()
}
