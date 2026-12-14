import { create } from "zustand";

interface SheetState {
  open: boolean;
  setOpen: (open: boolean) => void;
}

/** Whether the shortcut sheet is open. */
export const useShortcutsSheetStore = create<SheetState>()((set) => ({
  open: false,
  setOpen: (open) => {
    set({ open });
  },
}));
