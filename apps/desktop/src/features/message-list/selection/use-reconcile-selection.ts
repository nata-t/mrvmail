import { useEffect, useRef } from "react";

import type { MessageRow } from "@/shared/core-client";

import { rowContent } from "../row/row-props.logic";
import type { IndexedRow } from "../use-message-window";
import { reconcileSelection, type Selection } from "./reconcile.logic";

export interface ReconcileInputs {
  loaded: readonly IndexedRow[];
  total: number;
  selectedId: number | null;
  /** The latest live change whose rows have landed (`useLiveWindow`), or null. */
  landed: number | null;
  onSelect: (message: MessageRow) => void;
}

function messageWithId(loaded: readonly IndexedRow[], id: number): MessageRow | undefined {
  return loaded.map(({ row }) => rowContent(row)?.message).find((m) => m?.id === id);
}

// ANCHOR: use_reconcile_selection
/**
 * Once a live change has landed, applies `reconcileSelection`: a selected
 * message that left the view hands the selection to the row at its old index
 * (10.6.3). Only live changes do this; collapsing a thread doesn't.
 */
export function useReconcileSelection(inputs: ReconcileInputs) {
  const { loaded, total, selectedId, landed, onSelect } = inputs;
  const last = useRef<Selection>({ id: null, index: null });
  const handled = useRef<number | null>(null);
  useEffect(() => {
    if (landed !== null && landed !== handled.current) {
      handled.current = landed;
      const next = reconcileSelection(last.current, { rows: loaded, total });
      const moved = next.id !== null && next.id !== last.current.id;
      last.current = next;
      const message = moved && next.id !== null ? messageWithId(loaded, next.id) : undefined;
      if (message) onSelect(message);
      return;
    }
    // Between changes, remember where the selected message is.
    const at = loaded.find(({ row }) => rowContent(row)?.message.id === selectedId);
    if (at) last.current = { id: selectedId, index: at.index };
    else if (last.current.id !== selectedId) last.current = { id: selectedId, index: null };
  }, [landed, loaded, total, selectedId, onSelect]);
}
// ANCHOR_END: use_reconcile_selection
