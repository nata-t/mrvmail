import { create } from "zustand";

interface ImportDialogState {
  open: boolean;
  setOpen: (open: boolean) => void;
}

/** Whether the import dialog is open. Closing it doesn't stop an import. */
export const useImportDialogStore = create<ImportDialogState>()((set) => ({
  open: false,
  setOpen: (open) => {
    set({ open });
  },
}));
