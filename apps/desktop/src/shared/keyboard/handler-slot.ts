import { useEffect } from "react";

// ANCHOR: handler_slot
/**
 * A place for one live handler. A command's definition is registered at
 * startup, but some commands act on React state (the visible list's
 * selection, the theme): the component that owns it provides the handler
 * while it is mounted and active, and the command calls whatever is there.
 */
export interface HandlerSlot<T> {
  get: () => T | null;
  /** Provides `value` while `enabled` and mounted; the newest provider wins. */
  useProvide: (value: T, enabled?: boolean) => void;
}

export function createHandlerSlot<T>(): HandlerSlot<T> {
  let current: T | null = null;
  return {
    get: () => current,
    useProvide: (value, enabled = true) => {
      useEffect(() => {
        if (!enabled) return undefined;
        current = value;
        return () => {
          if (current === value) current = null;
        };
      }, [value, enabled]);
    },
  };
}
// ANCHOR_END: handler_slot
