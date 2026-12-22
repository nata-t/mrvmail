// design-ref: dialog, account-connect | dialog panel (2.4.3: raised surface, radius 14, title, muted description, footer buttons right); fingerprint in the mono type on the sunken fill (U5 code block); U1 lock
import type { CertificateFailure } from "../account-setup.types";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Icon,
} from "@/shared/design-system";

export interface CertDialogProps {
  /** The refused certificate; only Untrusted and Expired ones reach this dialog. */
  failure: CertificateFailure;
  onTrust: () => void;
  onCancel: () => void;
}

const ISSUE_TEXT: Record<CertificateFailure["issue"], string> = {
  untrusted: "is signed by an authority this computer doesn't know, or by itself.",
  expired: "has expired.",
  hostMismatch: "is for a different server.",
};

// ANCHOR: cert_dialog
/**
 * Asks before trusting a refused certificate (`_processResult`'s override,
 * decision 0025): the host, why it was refused and its SHA-256 fingerprint
 * to compare with the one the server's owner gives you.
 */
export function CertDialog({ failure, onTrust, onCancel }: CertDialogProps) {
  const server = `${failure.host}:${String(failure.port)}`;
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Trust this server's certificate?</DialogTitle>
          <DialogDescription>
            The certificate of {server} {ISSUE_TEXT[failure.issue]}
          </DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-1.5">
          <span className="flex items-center gap-2 text-xs text-text-muted">
            <Icon name="lock" size="sm" />
            SHA-256 fingerprint
          </span>
          <code className="rounded-sm bg-surface-sunken p-3 font-mono text-xs break-all text-text-primary">
            {failure.sha256}
          </code>
        </div>
        <p className="text-sm text-text-muted">
          Compare it with the fingerprint your server's owner gives you. mrvmail will accept this
          certificate for this account only, and warn you again if it changes.
        </p>
        <DialogFooter>
          <Button variant="secondary" onClick={onCancel}>
            Cancel
          </Button>
          <Button onClick={onTrust}>Trust this certificate</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
// ANCHOR_END: cert_dialog
