// design-ref: settings-row, keyboard-shortcuts-sheet | the shortcut list (shortcut-list.tsx) under a 14px text-secondary note, in the settings document column (U5 fig:Ml8zBe:1:174)
import { ShortcutList } from "@/features/shortcuts-sheet";

// ANCHOR: shortcuts_page
/** Every command with its keys, read-only: changing keys comes with the keymap editor. */
export function ShortcutsPage() {
  return (
    <div className="flex flex-col gap-6">
      <p className="text-sm text-text-secondary">
        Keys work anywhere except while you type in a text field. Press ? to see this list from
        anywhere.
      </p>
      <ShortcutList />
    </div>
  );
}
// ANCHOR_END: shortcuts_page
