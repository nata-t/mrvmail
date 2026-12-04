// design-ref: dialog, settings-modal | command-palette__open__dark__01 (raised panel, radius ≈ 14, 1px edge, 55% backdrop), composer-full window shadow; no dialog capture (missing-reference)
import * as React from "react";
import { Dialog as DialogPrimitive } from "radix-ui";

import { cn } from "../cn";
import { Icon } from "../icons/icon";
import { Button } from "./button";

// ANCHOR: overlay_classes
// Shared by dialog, alert dialog and sheet. The backdrop and panel come from
// the command palette capture: a 55% black backdrop and a raised panel with a
// 14px radius; light themes use the composer window's dialog shadow, dark
// themes a 1px lighter edge (--shadow-dialog).
export const backdropClasses =
  "fixed inset-0 z-(--z-backdrop) bg-surface-backdrop data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0";
export const panelClasses =
  "bg-surface-raised text-text-primary shadow-dialog duration-(--duration-normal) data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0";
// ANCHOR_END: overlay_classes

const Dialog = DialogPrimitive.Root;
const DialogTrigger = DialogPrimitive.Trigger;
const DialogClose = DialogPrimitive.Close;

function DialogContent({
  className,
  children,
  showClose = true,
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Content> & { showClose?: boolean }) {
  return (
    <DialogPrimitive.Portal>
      <DialogPrimitive.Overlay data-slot="dialog-overlay" className={backdropClasses} />
      <DialogPrimitive.Content
        data-slot="dialog-content"
        className={cn(
          panelClasses,
          "fixed top-1/2 left-1/2 z-(--z-dialog) flex w-full max-w-lg -translate-1/2 flex-col gap-4 rounded-lg p-6 outline-none data-[state=open]:zoom-in-95",
          className,
        )}
        {...props}
      >
        {children}
        {showClose && (
          <DialogPrimitive.Close asChild>
            <Button
              variant="ghost"
              size="sm"
              iconOnly
              aria-label="Close"
              className="absolute top-3 right-3"
            >
              <Icon name="close" size="sm" />
            </Button>
          </DialogPrimitive.Close>
        )}
      </DialogPrimitive.Content>
    </DialogPrimitive.Portal>
  );
}

function DialogHeader({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-header"
      className={cn("flex flex-col gap-1.5 pr-8", className)}
      {...props}
    />
  );
}

function DialogFooter({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-footer"
      className={cn("flex flex-row justify-end gap-2 pt-2", className)}
      {...props}
    />
  );
}

function DialogTitle({ className, ...props }: React.ComponentProps<typeof DialogPrimitive.Title>) {
  return (
    <DialogPrimitive.Title
      data-slot="dialog-title"
      className={cn("text-base font-semibold text-text-primary", className)}
      {...props}
    />
  );
}

function DialogDescription({
  className,
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Description>) {
  return (
    <DialogPrimitive.Description
      data-slot="dialog-description"
      className={cn("text-sm text-text-muted", className)}
      {...props}
    />
  );
}

export {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
};
