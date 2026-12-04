// design-ref: contact-card, reader-split, settings-modal | U6 Page 2 right panel (fig:Ml8zBe:1:176: 356 wide, sidebar surface, 1px left border, padding 16 / 24)
import * as React from "react";
import { Dialog as SheetPrimitive } from "radix-ui";

import { cn } from "../cn";
import { Icon } from "../icons/icon";
import { Button } from "./button";
import { backdropClasses } from "./dialog";

const Sheet = SheetPrimitive.Root;
const SheetTrigger = SheetPrimitive.Trigger;
const SheetClose = SheetPrimitive.Close;

// The right panel of Figma Page 2: 356 wide on the sunken (sidebar) surface,
// with a 1px border on its inner edge. Left sheets mirror it.
function SheetContent({
  className,
  children,
  side = "right",
  ...props
}: React.ComponentProps<typeof SheetPrimitive.Content> & { side?: "left" | "right" }) {
  return (
    <SheetPrimitive.Portal>
      <SheetPrimitive.Overlay data-slot="sheet-overlay" className={backdropClasses} />
      <SheetPrimitive.Content
        data-slot="sheet-content"
        data-side={side}
        className={cn(
          "fixed inset-y-0 z-(--z-dialog) flex w-(--side-panel-width) flex-col gap-8 border-border-subtle bg-surface-sunken pt-4 pr-6 pl-4 text-text-primary outline-none duration-(--duration-slow) data-[state=open]:animate-in data-[state=closed]:animate-out",
          side === "right"
            ? "right-0 border-l data-[state=open]:slide-in-from-right data-[state=closed]:slide-out-to-right"
            : "left-0 border-r data-[state=open]:slide-in-from-left data-[state=closed]:slide-out-to-left",
          className,
        )}
        {...props}
      >
        {children}
        <SheetPrimitive.Close asChild>
          <Button
            variant="ghost"
            size="sm"
            iconOnly
            aria-label="Close"
            className="absolute top-3 right-3"
          >
            <Icon name="close" size="sm" />
          </Button>
        </SheetPrimitive.Close>
      </SheetPrimitive.Content>
    </SheetPrimitive.Portal>
  );
}

/** A section title like the panel's "Page overview" and "Comments" (12 / 568, muted). */
function SheetTitle({ className, ...props }: React.ComponentProps<typeof SheetPrimitive.Title>) {
  return (
    <SheetPrimitive.Title
      data-slot="sheet-title"
      className={cn("text-xs font-label-strong text-text-muted", className)}
      {...props}
    />
  );
}

function SheetDescription({
  className,
  ...props
}: React.ComponentProps<typeof SheetPrimitive.Description>) {
  return (
    <SheetPrimitive.Description
      data-slot="sheet-description"
      className={cn("text-sm text-text-secondary", className)}
      {...props}
    />
  );
}

export { Sheet, SheetClose, SheetContent, SheetDescription, SheetTitle, SheetTrigger };
