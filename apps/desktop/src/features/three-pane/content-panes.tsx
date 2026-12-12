// design-ref: reader-split | reader-split__selected__light__01 (list | reader: 1px --border-subtle line, the reader shades ≈ 8px of the list; list 550 and reader 805 at a 1600 window); U4 fig:Ml8zBe:1:174 (Page 2 top bar: back arrow 20px, padding 16)
import { useCallback, type ReactNode, type RefObject } from "react";

import {
  cn,
  IconButton,
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  type PanelImperativeHandle,
} from "@/shared/design-system";

import type { PaneMetrics } from "./pane-metrics.logic";
import type { ContentPane, PanePlan } from "./three-pane.types";
import type { PaneSize } from "./use-pane-sizes";
import { useSavedResize } from "./use-saved-resize";

/** reader-split__selected__light__01: list 550 and reader 805 at a 1600 window. */
const LIST_SHARE = "40%";
const READER_SHARE = "60%";

export interface ContentPanesProps {
  plan: PanePlan;
  metrics: PaneMetrics;
  panes: Record<ContentPane, ReactNode>;
  /** The saved list size for this orientation, in pixels. */
  listSize: number | null;
  listPanel: RefObject<PanelImperativeHandle | null>;
  resized: (pane: PaneSize, px: number) => void;
  onBackToList?: (() => void) | undefined;
}

/** The list and the reader: side by side, stacked, or one of them alone. */
export function ContentPanes({
  plan,
  metrics,
  panes,
  listSize,
  listPanel,
  resized,
  onBackToList,
}: ContentPanesProps) {
  const sideBySide = plan.orientation === "horizontal";
  const saveList = useCallback(
    (px: number) => {
      resized(sideBySide ? "listWidth" : "listHeight", px);
    },
    [resized, sideBySide],
  );
  const listResize = useSavedResize(saveList);
  if (plan.panes.length === 1) {
    return plan.panes[0] === "reader" ? (
      <ReaderOnly onBackToList={onBackToList}>{panes.reader}</ReaderOnly>
    ) : (
      <div className="h-full">{panes.list}</div>
    );
  }
  return (
    <ResizablePanelGroup
      key={plan.orientation}
      id={`content-${plan.orientation}`}
      orientation={plan.orientation}
      onLayoutChanged={listResize.onLayoutChanged}
    >
      <ResizablePanel
        id="list"
        defaultSize={listSize ?? LIST_SHARE}
        minSize={sideBySide ? metrics.listMinWidth : metrics.paneMinHeight}
        groupResizeBehavior="preserve-pixel-size"
        onResize={listResize.onResize}
        panelRef={listPanel}
        className={cn(
          "relative h-full",
          sideBySide &&
            "after:pointer-events-none after:absolute after:inset-0 after:shadow-pane-edge",
        )}
      >
        {panes.list}
      </ResizablePanel>
      <ResizableHandle aria-label="Resize the message list" />
      <ResizablePanel
        id="reader"
        defaultSize={READER_SHARE}
        minSize={sideBySide ? metrics.readerMinWidth : metrics.paneMinHeight}
        className="h-full"
      >
        {panes.reader}
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}

function ReaderOnly({
  children,
  onBackToList,
}: {
  children: ReactNode;
  onBackToList?: (() => void) | undefined;
}) {
  return (
    <div className="flex h-full flex-col">
      <div className="flex shrink-0 items-center p-4">
        <IconButton icon="arrow-left" label="Back to list" onClick={onBackToList} />
      </div>
      <div className="min-h-0 flex-1">{children}</div>
    </div>
  );
}
