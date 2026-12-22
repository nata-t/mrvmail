// design-ref: toast, loading-state, error-state, sync-status | inbox-list__default__dark__01 (toast pill), inbox-list__snippets__light__01 (sidebar notice card, neutral pills)
import {
  Alert,
  AlertClose,
  AlertDescription,
  AlertTitle,
  Badge,
  Button,
  Icon,
  Progress,
  showUndoToast,
  Skeleton,
  toast,
} from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "./preview-grid";

function ToastRow() {
  return (
    <PreviewRow label="toast">
      <Button variant="secondary" onClick={() => toast("Download complete")}>
        Show toast
      </Button>
      <Button
        variant="secondary"
        onClick={() => showUndoToast("Conversation archived", () => toast("Moved back to Inbox"))}
      >
        Show undo toast
      </Button>
      <Button variant="secondary" onClick={() => toast.error("Couldn't reach the server")}>
        Show error toast
      </Button>
    </PreviewRow>
  );
}

function AlertRow() {
  return (
    <PreviewRow label="alert">
      <Alert className="w-60">
        <AlertTitle>Storage almost full</AlertTitle>
        <AlertDescription>You've used most of your mailbox quota.</AlertDescription>
        <Button variant="link" size="xs" className="col-start-1 mt-2 justify-self-start px-0">
          Manage storage
        </Button>
        <AlertClose />
      </Alert>
      <Alert variant="danger" className="w-72">
        <Icon name="error" size="sm" />
        <AlertTitle>Sync failed</AlertTitle>
        <AlertDescription>The server rejected the password for this account.</AlertDescription>
      </Alert>
    </PreviewRow>
  );
}

export function FeedbackEntry() {
  return (
    <PreviewEntry title="Feedback">
      <ToastRow />
      <AlertRow />
      <PreviewRow label="badge">
        <Badge>Receipts</Badge>
        <Badge variant="count">99+</Badge>
        <Badge variant="accent">3</Badge>
        <Badge variant="danger">Not encrypted</Badge>
      </PreviewRow>
      <PreviewRow label="progress">
        <Progress value={40} aria-label="Syncing" className="w-60" />
      </PreviewRow>
      <PreviewRow label="skeleton">
        <span className="flex w-72 flex-col gap-2">
          <Skeleton className="h-4 w-2/3" />
          <Skeleton className="h-4 w-full" />
        </span>
      </PreviewRow>
    </PreviewEntry>
  );
}
