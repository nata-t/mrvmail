// design-ref: app-frame | each tab fills the tab host below the title-bar strip (app-shell.tsx); no chrome of its own
import { useEffect, useRef, type FocusEvent } from "react";

import { tabRegistry, type TabRegistry } from "../tab-registry";
import { useTabsStore } from "../tabs.store";

export interface TabHostProps {
  store?: typeof useTabsStore;
  registry?: TabRegistry;
}

// ANCHOR: tab_host
/**
 * Every open tab, rendered once and kept mounted; only the active one shows,
 * as Thunderbird keeps a panel per tab. Switching back to a tab puts focus
 * back where it was (`rememberLastActiveElement`).
 */
export function TabHost({ store = useTabsStore, registry = tabRegistry }: TabHostProps) {
  const { tabs, activeId, updateTabState } = store();
  const lastFocused = useRef(new Map<string, HTMLElement>());
  useEffect(() => {
    if (activeId === null) return;
    const element = lastFocused.current.get(activeId);
    if (element?.isConnected) element.focus();
  }, [activeId]);
  return (
    <>
      {tabs.map((tab) => {
        const def = registry.get(tab.type);
        const active = tab.id === activeId;
        return (
          <div
            key={tab.id}
            id={`tab-panel-${tab.id}`}
            role="tabpanel"
            aria-labelledby={`tab-${tab.id}`}
            hidden={!active}
            className="absolute inset-0"
            onFocus={(event: FocusEvent<HTMLDivElement>) => {
              if (event.target instanceof HTMLElement)
                lastFocused.current.set(tab.id, event.target);
            }}
          >
            {def?.render({
              tabId: tab.id,
              state: tab.state,
              active,
              updateState: (patch) => {
                updateTabState(tab.id, patch);
              },
            })}
          </div>
        );
      })}
    </>
  );
}
// ANCHOR_END: tab_host
