// design-ref: toast | inbox-list__default__dark__01 "Download for macOS" pill (scale ≈ 1.09: ≈ 153 × 25, fully round, #000 on dark, 12px medium light text, padding ≈ 14, ≈ 22 from the right and 24 from the bottom); inbox-list__snippets__light__01 (same pill, ≈ #191919 on light)
import { Toaster as Sonner, toast, type ToasterProps } from "sonner";

import { Icon } from "../icons/icon";
import { useTheme } from "../theme/use-theme";

// ANCHOR: toast_classes
// sonner draws nothing of its own (unstyled); every part is a token class.
// The pill grows to two lines when a toast has a description.
const toastClasses = {
  toast:
    "flex min-h-6 w-fit max-w-(--side-panel-width) items-center gap-2 rounded-full bg-surface-inverse px-3.5 py-1 text-xs font-medium text-text-on-inverse dark:shadow-popover has-[[data-description]]:rounded-md has-[[data-description]]:py-2",
  title: "leading-none",
  description: "mt-1 font-regular text-text-faint",
  icon: "flex items-center",
  actionButton:
    "ml-1 cursor-default font-label-strong text-text-on-inverse underline underline-offset-2 hover:no-underline",
  cancelButton: "ml-1 text-text-faint",
};
// ANCHOR_END: toast_classes

/** Mount once; toasts appear at the bottom right, like the captured pill. */
function Toaster(props: ToasterProps) {
  const { resolvedTheme } = useTheme();
  return (
    <Sonner
      theme={resolvedTheme}
      position="bottom-right"
      offset="var(--space-6)"
      gap={8}
      icons={{
        success: <Icon name="check" size="xs" />,
        info: <Icon name="info" size="xs" />,
        warning: <Icon name="warning" size="xs" />,
        error: <Icon name="error" size="xs" />,
        loading: <Icon name="refresh" size="xs" className="animate-spin" />,
      }}
      toastOptions={{ unstyled: true, classNames: toastClasses }}
      style={{ zIndex: "var(--z-toast)" }}
      {...props}
    />
  );
}

// ANCHOR: undo_toast
/** A toast with an Undo action, for archive, delete and move (Phase 11). */
function showUndoToast(message: string, onUndo: () => void) {
  return toast(message, { action: { label: "Undo", onClick: onUndo } });
}
// ANCHOR_END: undo_toast

export { showUndoToast, toast, Toaster };
