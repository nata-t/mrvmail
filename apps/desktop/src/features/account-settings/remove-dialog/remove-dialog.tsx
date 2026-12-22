// design-ref: dialog, toast, settings-row | alert-dialog.tsx panel (2.4.3: raised surface, radius 14, 448 wide, title, muted description, footer buttons right, danger confirm); checkbox.tsx (Figma Page 1 checkbox) with its label; sonner.tsx toast "Account removed"; settings-row.tsx row holding the trigger
import { useMutation } from "@tanstack/react-query";
import { useId, useState } from "react";

import { SettingsRow } from "@/features/settings";
import { toCoreError, useTransport, type AccountDetails } from "@/shared/core-client";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogTrigger,
  Button,
  Checkbox,
  Label,
  toast,
} from "@/shared/design-system";

export interface RemoveDialogProps {
  account: AccountDetails;
  /** After the core removed it: the page goes back to the list. */
  onRemoved: () => void;
}

// ANCHOR: remove_dialog
/**
 * "Remove account" (`removeAccount.xhtml`): asks first, offers to remove
 * the saved password too (checked; the core keeps it when another account
 * still signs in with it), then says "Account removed".
 */
export function RemoveDialog({ account, onRemoved }: RemoveDialogProps) {
  const transport = useTransport();
  const checkboxId = useId();
  const [open, setOpen] = useState(false);
  const [removePassword, setRemovePassword] = useState(true);
  const name = account.email ?? account.display_name;
  const remove = useMutation({
    mutationFn: () => transport.accountRemove(account.id, { remove_credentials: removePassword }),
    onSuccess: () => {
      setOpen(false);
      toast("Account removed");
      onRemoved();
    },
  });
  return (
    <AlertDialog open={open} onOpenChange={setOpen}>
      <SettingsRow
        label="Remove account"
        description="Deletes the account and its downloaded mail from this computer. Mail on the server stays."
        control={() => (
          <AlertDialogTrigger asChild>
            <Button variant="secondary" size="sm">
              Remove account…
            </Button>
          </AlertDialogTrigger>
        )}
      />
      <AlertDialogContent>
        <AlertDialogTitle>{`Remove ${name}?`}</AlertDialogTitle>
        <AlertDialogDescription>
          Its folders, messages and settings are deleted from this computer. The mail on the server
          isn't touched, so you can add the account again later.
        </AlertDialogDescription>
        <div className="flex items-center gap-2">
          <Checkbox
            id={checkboxId}
            checked={removePassword}
            onCheckedChange={(checked) => {
              setRemovePassword(checked === true);
            }}
          />
          <Label htmlFor={checkboxId}>Also remove the saved password</Label>
        </div>
        {remove.isError && (
          <p role="alert" className="text-sm text-danger">
            {`Couldn't remove the account: ${toCoreError(remove.error).message}`}
          </p>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={remove.isPending}>Cancel</AlertDialogCancel>
          <Button
            variant="danger"
            disabled={remove.isPending}
            onClick={() => {
              remove.mutate();
            }}
          >
            Remove account
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
// ANCHOR_END: remove_dialog
