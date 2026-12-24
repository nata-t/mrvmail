// design-ref: inbox-list, list-header | inbox-list__default__light__01 (the top bar over the rows, on --background); list-header.tsx, message-list.tsx
import { useState } from "react";

import type { FolderNode, MessageRow, ViewOptions } from "@/shared/core-client";

import { ListHeader } from "./list-header/list-header";
import { MessageList } from "./message-list";
import type { MessageOpener } from "./message-rows";
import { defaultViewOptions } from "./message-list.queries";

export interface MessagePaneProps {
  folder: FolderNode | null;
  selectedId: number | null;
  onSelect: (message: MessageRow) => void;
  onOpen?: MessageOpener | undefined;
  /** Whether the pane's tab is the visible one. */
  active?: boolean | undefined;
}

/**
 * The list pane for a folder: its header and its messages. The sort and
 * threading choice stays when you change folders.
 */
export function MessagePane({ folder, selectedId, onSelect, onOpen, active }: MessagePaneProps) {
  const [options, setOptions] = useState<ViewOptions>(defaultViewOptions);
  if (!folder) {
    return null;
  }
  return (
    <div className="flex h-full flex-col">
      <ListHeader
        title={folder.name}
        count={folder.total_count}
        options={options}
        onOptionsChange={setOptions}
      />
      <div className="min-h-0 flex-1">
        <MessageList
          spec={{ kind: "Folder", value: folder.id }}
          options={options}
          selectedId={selectedId}
          onSelect={onSelect}
          onOpen={onOpen}
          active={active}
          remoteTotal={folder.total_count}
        />
      </div>
    </div>
  );
}
