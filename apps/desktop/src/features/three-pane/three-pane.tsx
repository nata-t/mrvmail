// design-ref: reader-split, app-frame | reader-split__selected__light__01, reader-split__default__light__01; U4 fig:Ml8zBe:1:174 (Page 2: --sidebar column with a 1px --border-subtle edge)
import { useCallback, useLayoutEffect, useRef, type ReactNode } from "react";

import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  type PanelImperativeHandle,
} from "@/shared/design-system";

import { ContentPanes } from "./content-panes";
import { panelsFor } from "./three-pane.logic";
import type { ContentPane, PaneLayout } from "./three-pane.types";
import { usePaneMetrics } from "./use-pane-metrics";
import { usePaneSizes, type PaneSize, type PaneSizes } from "./use-pane-sizes";
import { useSavedResize } from "./use-saved-resize";

export interface ThreePaneProps {
  layout: PaneLayout;
  /** In full view: whether the list or the open message fills the content. */
  focus?: ContentPane | undefined;
  sidebar: ReactNode;
  list: ReactNode;
  reader: ReactNode;
  onBackToList?: (() => void) | undefined;
}

/**
 * The mail layout: sidebar, message list and reader, with draggable dividers.
 * Sizes apply when panels mount, so it waits for the saved ones (`ui.panes`).
 */
export function ThreePane(props: ThreePaneProps) {
  const { sizes, isLoading, resized } = usePaneSizes();
  if (isLoading) {
    return <div className="size-full" />;
  }
  return <PaneGroups {...props} sizes={sizes} resized={resized} />;
}

interface PaneGroupsProps extends ThreePaneProps {
  sizes: PaneSizes;
  resized: (pane: PaneSize, px: number) => void;
}

// ANCHOR: three_pane
/**
 * When the window resizes, the sidebar and the list keep their width and the
 * reader takes the difference, as Thunderbird's `resize-with-window` pane does.
 */
function PaneGroups({
  layout,
  focus,
  sidebar,
  list,
  reader,
  onBackToList,
  sizes,
  resized,
}: PaneGroupsProps) {
  const plan = panelsFor(layout, focus);
  const metrics = usePaneMetrics();
  const saveSidebar = useCallback(
    (px: number) => {
      resized("sidebarWidth", px);
    },
    [resized],
  );
  const sidebarResize = useSavedResize(saveSidebar);
  const listSize = plan.orientation === "horizontal" ? sizes.listWidth : sizes.listHeight;
  const listPanel = useRef<PanelImperativeHandle | null>(null);
  // Child layout effects run before their parent's: the list/reader group
  // sizes the list before the outer group has given the sidebar its width,
  // which clamps a saved list width against a too-small content area. This
  // effect runs after both groups have laid out (and before the first paint),
  // so it puts the saved size back.
  useLayoutEffect(() => {
    if (listSize !== null) listPanel.current?.resize(listSize);
  }, [listSize, plan.orientation]);
  return (
    <ResizablePanelGroup
      id="three-pane"
      orientation="horizontal"
      onLayoutChanged={sidebarResize.onLayoutChanged}
    >
      {plan.sidebar && (
        <>
          <ResizablePanel
            id="sidebar"
            defaultSize={sizes.sidebarWidth ?? metrics.sidebarWidth}
            minSize={metrics.sidebarWidth}
            groupResizeBehavior="preserve-pixel-size"
            onResize={sidebarResize.onResize}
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
          listSize={listSize}
          listPanel={listPanel}
          resized={resized}
          onBackToList={onBackToList}
        />
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
// ANCHOR_END: three_pane
