// design-ref: attachment-chip, dropdown-menu | attachment-chip__embed-cards__light__01 and figma-values § Wikis (embed card: thumbnail on --surface-sunken, footer with icon, medium 14 name, muted 12 size, 1px light border, radius 4; bookmark row: icon, title, muted line); U1 icons by type; dropdown-menu__open__dark__01 for the menu
import { useState } from "react";

import type { AttachmentView } from "@/shared/core-client";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  Icon,
  IconButton,
} from "@/shared/design-system";

import { hasThumbnail, iconFor, sizeLabel } from "./attachment-list.logic";

export interface AttachmentChipProps {
  attachment: AttachmentView;
  /** Where an image's thumbnail loads from. */
  thumbnailUrl: string;
  onOpen: () => void;
  onSaveAs: () => void;
  onSaveAll: () => void;
}

// ANCHOR: attachment_chip
/** One attachment: an embed card for images, a bookmark row for other files. Click opens it. */
export function AttachmentChip(props: AttachmentChipProps) {
  const { attachment, thumbnailUrl, onOpen } = props;
  const [thumbnailFailed, setThumbnailFailed] = useState(false);
  const image = hasThumbnail(attachment) && !thumbnailFailed;
  const size = sizeLabel(attachment);
  return (
    <div className="group relative w-56 overflow-hidden rounded-sm border border-border-subtle bg-surface-base hover:bg-surface-hover">
      <button
        type="button"
        onClick={onOpen}
        title={`Open ${attachment.file_name}`}
        className="flex w-full flex-col text-left outline-none focus-visible:ring-2 focus-visible:ring-focus-ring"
      >
        {image && (
          <span className="flex h-32 w-full items-center justify-center bg-surface-sunken">
            <img
              src={thumbnailUrl}
              alt=""
              loading="lazy"
              className="h-full w-full object-cover"
              onError={() => {
                setThumbnailFailed(true);
              }}
            />
          </span>
        )}
        <span className="flex min-w-0 items-center gap-2 px-3 py-2 pr-9">
          <Icon
            name={iconFor(attachment)}
            size={image ? "sm" : "md"}
            className="shrink-0 text-text-muted"
          />
          <span className="min-w-0">
            <span className="block truncate text-sm font-medium text-text-primary">
              {attachment.file_name}
            </span>
            {size && <span className="block text-xs text-text-muted">{size}</span>}
          </span>
        </span>
      </button>
      <ChipMenu {...props} />
    </div>
  );
}
// ANCHOR_END: attachment_chip

function ChipMenu({ attachment, onOpen, onSaveAs, onSaveAll }: AttachmentChipProps) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton
          icon="more"
          size="xs"
          label={`More actions for ${attachment.file_name}`}
          className="absolute right-1.5 bottom-2 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 aria-expanded:opacity-100"
        />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={onOpen}>Open</DropdownMenuItem>
        <DropdownMenuItem onSelect={onSaveAs}>Save as…</DropdownMenuItem>
        <DropdownMenuItem onSelect={onSaveAll}>Save all</DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
