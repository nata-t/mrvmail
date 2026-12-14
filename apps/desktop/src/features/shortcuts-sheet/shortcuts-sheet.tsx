// design-ref: keyboard-shortcuts-sheet, dialog | missing-reference: the shortcut list (shortcut-list.tsx) in the design system's dialog at the palette's width (--command-palette-width), scrolling within --command-list-max-height
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/shared/design-system";

import { ShortcutList } from "./shortcut-list/shortcut-list";
import { useShortcutsSheetStore } from "./shortcuts-sheet.store";

/** `?`: every keyboard shortcut, grouped. */
export function ShortcutsSheet() {
  const { open, setOpen } = useShortcutsSheetStore();
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-w-(--command-palette-width)">
        <div className="flex flex-col gap-1">
          <DialogTitle>Keyboard shortcuts</DialogTitle>
          <DialogDescription>
            Keys work anywhere except while you type in a text field.
          </DialogDescription>
        </div>
        <div className="max-h-(--command-list-max-height) overflow-y-auto">
          <ShortcutList />
        </div>
      </DialogContent>
    </Dialog>
  );
}
