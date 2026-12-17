// design-ref: reader-split | app-frame__notion-page-2__light__01 and contact-card__side-panel__light__01 (U6: Page 2's right sidebar on the sidebar surface behind a 1px line, 356 wide, a muted 12px section title; the page header keeps its actions top right, here floating so hiding one never moves the message); ResizableHandle as in the list | reader split
import { useCallback, type ReactNode } from "react";

import type { MessageRow } from "@/shared/core-client";
import {
  IconButton,
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  useSavedResize,
} from "@/shared/design-system";

import { useMessageDetail } from "../use-message-detail";
import { readerPanelToggle } from "./reader-panel.commands";
import { readerPanels, type ReaderPanel } from "./reader-panels";
import { usePanelSetting } from "./use-panel-setting";

/** The reader keeps at least this much beside an open panel. */
const READER_MIN_WIDTH = 360;
const PANEL_MIN_WIDTH = 240;

export interface ReaderSidePanelProps {
  message: MessageRow;
  children: ReactNode;
}

// ANCHOR: reader_side_panel
/** The reader with its panel toolbar, and the open panel beside it, resizable. */
export function ReaderSidePanel({ message, children }: ReaderSidePanelProps) {
  const [setting, save] = usePanelSetting();
  const panels = readerPanels();
  const open = panels.find((panel) => panel.id === setting.open);
  const resize = useSavedResize((width) => {
    save({ ...setting, width: Math.round(width) });
  });
  const toggle = useCallback(
    (id: string) => {
      save({ ...setting, open: setting.open === id ? null : id });
    },
    [save, setting],
  );
  readerPanelToggle.useProvide(toggle);
  // The open panel closes with its own X, so only the others keep a button.
  const closed = panels.filter((panel) => panel.id !== open?.id);
  const main = (
    <div className="relative h-full min-w-0">
      {closed.length > 0 && <PanelToolbar panels={closed} onToggle={toggle} />}
      {children}
    </div>
  );
  if (!open) return main;
  return (
    <ResizablePanelGroup
      id="reader-side"
      orientation="horizontal"
      onLayoutChanged={resize.onLayoutChanged}
    >
      <ResizablePanel id="reader-main" minSize={READER_MIN_WIDTH}>
        {main}
      </ResizablePanel>
      <ResizableHandle aria-label="Resize the side panel" />
      <ResizablePanel
        id="reader-panel"
        defaultSize={setting.width}
        minSize={PANEL_MIN_WIDTH}
        groupResizeBehavior="preserve-pixel-size"
        onResize={resize.onResize}
      >
        <OpenPanel
          panel={open}
          message={message}
          onClose={() => {
            toggle(open.id);
          }}
        />
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
// ANCHOR_END: reader_side_panel

/** The closed panels' buttons, floating in the reader's top right corner. */
function PanelToolbar({
  panels,
  onToggle,
}: {
  panels: ReaderPanel[];
  onToggle: (id: string) => void;
}) {
  return (
    <div
      role="toolbar"
      aria-label="Reader panels"
      className="absolute top-2 right-3 z-10 flex gap-1"
    >
      {panels.map((panel) => (
        <IconButton
          key={panel.id}
          icon={panel.icon}
          label={panel.title}
          size="sm"
          {...(panel.id === "details" ? { commandId: "reader.toggleDetails" } : {})}
          onClick={() => {
            onToggle(panel.id);
          }}
        />
      ))}
    </div>
  );
}

function OpenPanel({
  panel,
  message,
  onClose,
}: {
  panel: ReaderPanel;
  message: MessageRow;
  onClose: () => void;
}) {
  const detail = useMessageDetail(message.id);
  return (
    <aside aria-label={panel.title} className="flex h-full flex-col bg-sidebar">
      <header className="flex items-center justify-between px-4 pt-4 pb-2">
        <h2 className="text-xs font-medium text-text-muted">{panel.title}</h2>
        <IconButton icon="close" label={`Close ${panel.title}`} size="xs" onClick={onClose} />
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-4 pb-4">
        {panel.render({ message, detail: detail.data })}
      </div>
    </aside>
  );
}
