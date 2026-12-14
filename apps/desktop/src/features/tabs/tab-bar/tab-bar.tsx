// design-ref: tab-bar | missing-reference: no capture shows a tab strip; tabs from the segmented control (toggle.tsx) on the title-bar strip (--sidebar fill), 4 apart, padding 8 at the sides and 6 above and below; scroll-area.tsx sideways when the tabs overflow
import {
  closestCenter,
  DndContext,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import { restrictToHorizontalAxis, restrictToParentElement } from "@dnd-kit/modifiers";
import {
  horizontalListSortingStrategy,
  SortableContext,
  sortableKeyboardCoordinates,
} from "@dnd-kit/sortable";
import { useRef } from "react";

import { ScrollArea } from "@/shared/design-system";

import { tabRegistry, type TabRegistry } from "../tab-registry";
import { canClose } from "../tabs.logic";
import { useTabsStore } from "../tabs.store";
import { TabItem } from "./tab-item";

export interface TabBarProps {
  /** The tabs to show; the app's store unless a test passes its own. */
  store?: typeof useTabsStore;
  registry?: TabRegistry;
}

// ANCHOR: tab_bar
/**
 * The tab strip. Drag a tab, or press Space and use the arrow keys, to
 * reorder; the dropped tab becomes the active one, as in tabmail-tabs.js.
 */
export function TabBar({ store = useTabsStore, registry = tabRegistry }: TabBarProps) {
  const { tabs, activeId, switchTo, close, move } = store();
  const stripRef = useRef<HTMLDivElement>(null);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 4 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
      keyboardCodes: { start: ["Space"], cancel: ["Escape"], end: ["Space", "Enter"] },
    }),
  );
  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over) return;
    const id = String(active.id);
    move(
      id,
      tabs.findIndex((tab) => tab.id === over.id),
    );
    switchTo(id);
  };
  const focusSibling = (index: number, direction: -1 | 1) => {
    const sibling = tabs[index + direction];
    if (sibling) stripRef.current?.querySelector<HTMLElement>(`#tab-${sibling.id}`)?.focus();
  };
  return (
    <ScrollArea orientation="horizontal" className="w-full">
      <DndContext
        sensors={sensors}
        collisionDetection={closestCenter}
        modifiers={[restrictToHorizontalAxis, restrictToParentElement]}
        onDragEnd={onDragEnd}
      >
        <SortableContext items={tabs.map((tab) => tab.id)} strategy={horizontalListSortingStrategy}>
          <div
            ref={stripRef}
            role="tablist"
            aria-label="Tabs"
            className="flex w-max gap-1 px-2 py-1.5"
          >
            {tabs.map((tab, index) => {
              const def = registry.get(tab.type);
              return (
                <TabItem
                  key={tab.id}
                  id={tab.id}
                  title={def?.title(tab.state) ?? tab.type}
                  icon={def?.icon ?? "file"}
                  active={tab.id === activeId}
                  closable={canClose(registry, tab)}
                  onSelect={() => {
                    switchTo(tab.id);
                  }}
                  onClose={() => {
                    close(tab.id);
                  }}
                  onFocusSibling={(direction) => {
                    focusSibling(index, direction);
                  }}
                />
              );
            })}
          </div>
        </SortableContext>
      </DndContext>
    </ScrollArea>
  );
}
// ANCHOR_END: tab_bar
