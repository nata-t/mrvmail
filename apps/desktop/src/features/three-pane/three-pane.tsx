// design-ref: reader-split, app-frame | reader-split__selected__light__01 (list | reader: 1px --border-subtle line, the reader shades ≈ 8px of the list), reader-split__default__light__01; U4 fig:Ml8zBe:1:174 (Page 2: --sidebar column with a 1px edge; top bar back arrow 20px, padding 16)
import type { ReactNode } from "react";

import {
  cn,
  IconButton,
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "@/shared/design-system";

import type { PaneMetrics } from "./pane-metrics.logic";
import { panelsFor } from "./three-pane.logic";
import type { ContentPane, PaneLayout, PanePlan } from "./three-pane.types";
import { usePaneMetrics } from "./use-pane-metrics";

/** reader-split__selected__light__01: list 550 and reader 805 at a 1600 window. */
const LIST_SHARE = "40%";
const READER_SHARE = "60%";

export interface ThreePaneProps {
  layout: PaneLayout;
  /** In full view: whether the list or the open message fills the content. */
  focus?: ContentPane | undefined;
  sidebar: ReactNode;
  list: ReactNode;
  reader: ReactNode;
  onBackToList?: (() => void) | undefined;
}

// ANCHOR: three_pane
/**
 * The mail layout: sidebar, message list and reader, with draggable dividers.
 * When the window resizes, the sidebar and the list keep their width and the
 * reader takes the difference, as Thunderbird's `resize-with-window` pane does.
 */
export function ThreePane({ layout, focus, sidebar, list, reader, onBackToList }: ThreePaneProps) {
  const plan = panelsFor(layout, focus);
  const metrics = usePaneMetrics();
  return (
    <ResizablePanelGroup id="three-pane" orientation="horizontal">
      {plan.sidebar && (
        <>
          <ResizablePanel
            id="sidebar"
            defaultSize={metrics.sidebarWidth}
            minSize={metrics.sidebarWidth}
            groupResizeBehavior="preserve-pixel-size"
            className="h-full bg-sidebar text-sidebar-foreground"
          >
            {sidebar}
          </ResizablePanel>
          <ResizableHandle aria-label="Resize the sidebar" />
        </>
      )}
      <ResizablePanel id="content" className="h-full">
        <ContentPanes
          plan={plan}
          metrics={metrics}
          panes={{ list, reader }}
          onBackToList={onBackToList}
        />
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
// ANCHOR_END: three_pane

interface ContentPanesProps {
  plan: PanePlan;
  metrics: PaneMetrics;
  panes: Record<ContentPane, ReactNode>;
  onBackToList?: (() => void) | undefined;
}

function ContentPanes({ plan, metrics, panes, onBackToList }: ContentPanesProps) {
  const [only] = plan.panes;
  if (plan.panes.length === 1) {
    return only === "reader" ? (
      <ReaderOnly onBackToList={onBackToList}>{panes.reader}</ReaderOnly>
    ) : (
      <div className="h-full">{panes.list}</div>
    );
  }
  const sideBySide = plan.orientation === "horizontal";
  return (
    <ResizablePanelGroup
      key={plan.orientation}
      id={`content-${plan.orientation}`}
      orientation={plan.orientation}
    >
      <ResizablePanel
        id="list"
        defaultSize={LIST_SHARE}
        minSize={sideBySide ? metrics.listMinWidth : metrics.paneMinHeight}
        groupResizeBehavior="preserve-pixel-size"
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
