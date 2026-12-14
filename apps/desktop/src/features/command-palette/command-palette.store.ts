import { create } from "zustand";

interface PaletteState {
  open: boolean;
  /** What had focus when the palette opened: focus goes back there. */
  returnFocusTo: HTMLElement | null;
  setOpen: (open: boolean) => void;
}

/** Whether the command palette is open. */
export const usePaletteStore = create<PaletteState>()((set) => ({
  open: false,
  returnFocusTo: null,
  setOpen: (open) => {
    if (!open) {
      set({ open });
      return;
    }
    const focused = document.activeElement;
    set({ open, returnFocusTo: focused instanceof HTMLElement ? focused : null });
  },
}));
