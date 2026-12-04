// design-ref: dialog, tooltip, contact-card, settings-modal | command-palette__open__dark__01 (panel), U6 Page 2 right panel (sheet, contact card)
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogTrigger,
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
  HoverCard,
  HoverCardContent,
  HoverCardTrigger,
  Icon,
  Input,
  Label,
  Popover,
  PopoverContent,
  PopoverTrigger,
  Sheet,
  SheetContent,
  SheetDescription,
  SheetTitle,
  SheetTrigger,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "./preview-grid";

/** Dialogs and panels: each opens from its trigger and closes with Escape. */
function ModalRow() {
  return (
    <PreviewRow label="modal">
      <Dialog>
        <DialogTrigger asChild>
          <Button variant="secondary">Open dialog</Button>
        </DialogTrigger>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Rename folder</DialogTitle>
            <DialogDescription>The new name shows in the sidebar.</DialogDescription>
          </DialogHeader>
          <Label htmlFor="preview-folder-name">Name</Label>
          <Input id="preview-folder-name" defaultValue="Receipts" />
          <DialogFooter>
            <Button>Save</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <AlertDialog>
        <AlertDialogTrigger asChild>
          <Button variant="secondary">Open alert</Button>
        </AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogTitle>Empty the trash?</AlertDialogTitle>
          <AlertDialogDescription>12 messages will be deleted for good.</AlertDialogDescription>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction variant="danger">Empty trash</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      <Sheet>
        <SheetTrigger asChild>
          <Button variant="secondary">Open side panel</Button>
        </SheetTrigger>
        <SheetContent>
          <SheetTitle>Contact</SheetTitle>
          <SheetDescription>Recent messages and shared files.</SheetDescription>
        </SheetContent>
      </Sheet>
    </PreviewRow>
  );
}

/** Floating panels anchored to a trigger. */
function FloatingRow() {
  return (
    <PreviewRow label="floating">
      <Popover>
        <PopoverTrigger asChild>
          <Button variant="secondary">Open popover</Button>
        </PopoverTrigger>
        <PopoverContent>Snooze until tomorrow morning.</PopoverContent>
      </Popover>
      <HoverCard openDelay={200}>
        <HoverCardTrigger asChild>
          <Button variant="link">Ada Park</Button>
        </HoverCardTrigger>
        <HoverCardContent className="flex items-center gap-3">
          <Icon name="user" size="lg" />
          <span className="flex flex-col">
            <span className="font-medium text-text-primary">Ada Park</span>
            <span className="text-text-muted">ada@example.com</span>
          </span>
        </HoverCardContent>
      </HoverCard>
      <Tooltip>
        <TooltipTrigger asChild>
          <Button variant="ghost" iconOnly aria-label="Archive">
            <Icon name="archive" size="md" />
          </Button>
        </TooltipTrigger>
        <TooltipContent shortcut="E">Archive</TooltipContent>
      </Tooltip>
    </PreviewRow>
  );
}

export function OverlayEntry() {
  return (
    <PreviewEntry title="Overlays">
      <ModalRow />
      <FloatingRow />
    </PreviewEntry>
  );
}
