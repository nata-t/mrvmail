import type { ReactNode } from "react";
import type { z } from "zod";

import type { IconName } from "@/shared/design-system";

/** What a tab type's `render` gets. */
export interface TabRenderProps<S> {
  tabId: string;
  state: S;
  /** Whether this tab is the one showing. Inactive tabs stay mounted. */
  active: boolean;
  updateState: (patch: Partial<S>) => void;
}

// ANCHOR: tab_type_definition
/**
 * One kind of tab, as Thunderbird's tab modes are described above
 * `MozTabmail` in `tabmail.js`.
 */
export interface TabTypeDefinition<S> {
  type: string;
  /** The type a new window starts with (`isDefault`); exactly one should have it. */
  isDefault?: boolean;
  /** At most this many open at once; opening another switches to the first. */
  maxTabs?: number;
  canClose: (state: S) => boolean;
  title: (state: S) => string;
  icon: IconName;
  render: (props: TabRenderProps<S>) => ReactNode;
  /** What to save for the session, or null for "don't save this tab". */
  persist: (state: S) => S | null;
  /** Reads saved state back; null when it doesn't fit, so the tab is skipped. */
  restore: (raw: unknown) => S | null;
}
// ANCHOR_END: tab_type_definition

/** A definition whose state type has been forgotten, as the registry keeps them. */
export type AnyTabType = TabTypeDefinition<unknown>;

/** A `restore` that accepts exactly what `schema` accepts. */
export function restoreWith<S>(schema: z.ZodType<S>): (raw: unknown) => S | null {
  return (raw) => {
    const parsed = schema.safeParse(raw);
    return parsed.success ? parsed.data : null;
  };
}

export interface TabRegistry {
  /** Adds a type. A second registration of the same type is ignored. */
  register: <S>(def: TabTypeDefinition<S>) => void;
  get: (type: string) => AnyTabType | undefined;
  all: () => AnyTabType[];
  defaultType: () => AnyTabType | undefined;
}

// ANCHOR: create_tab_registry
export function createTabRegistry(): TabRegistry {
  const types = new Map<string, AnyTabType>();
  return {
    register: (def) => {
      if (types.has(def.type)) return; // first registration wins, as in registerTabType
      // State only ever flows from this type's own restore() to its own
      // methods, so forgetting S here is safe.
      types.set(def.type, def as unknown as AnyTabType);
    },
    get: (type) => types.get(type),
    all: () => [...types.values()],
    defaultType: () => [...types.values()].find((def) => def.isDefault === true),
  };
}
// ANCHOR_END: create_tab_registry

/** The app's registry; `app/tab-types.ts` fills it at startup. */
export const tabRegistry = createTabRegistry();

export function registerTabType<S>(def: TabTypeDefinition<S>): void {
  tabRegistry.register(def);
}
