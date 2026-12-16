import { QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { folderKeys } from "@/features/folder-tree";
import {
  CoreEventBridge,
  createMockTransport,
  createQueryClient,
  TransportProvider,
  type FolderNode,
  type JobSummary,
  type MockTransport,
} from "@/shared/core-client";
import { ThemeProvider, Toaster } from "@/shared/design-system";
import { createCommandRegistry } from "@/shared/keyboard";
import { renderWithCore } from "@/test/render-with-core";

import { ImportDialog } from "./import-dialog";
import { registerImportCommands } from "./import.commands";
import { IMPORT_JOB } from "./import.queries";
import { useImportDialogStore } from "./import.store";
import { RESUMING_MESSAGE } from "./use-resumed-import";

function folders(total: number): FolderNode[] {
  const inbox = { id: 1, account_id: 1, parent_id: null, name: "INBOX", flags: 0 };
  return [{ ...inbox, total_count: total, unread_count: 0, children: [] }];
}

/** The dialog, closed, over a mock transport whose folders hold 10 messages, then 2,510. */
function renderDialog(transport: MockTransport = createMockTransport()) {
  vi.spyOn(transport, "listFolders")
    .mockResolvedValueOnce(folders(10))
    .mockResolvedValue(folders(2_510));
  renderWithCore(
    <ThemeProvider>
      <ImportDialog />
      <Toaster />
    </ThemeProvider>,
    transport,
  );
  return transport;
}

function setOpen(open: boolean) {
  act(() => {
    useImportDialogStore.getState().setOpen(open);
  });
}

function openDialog(transport?: MockTransport) {
  const opened = renderDialog(transport);
  setOpen(true);
  return opened;
}

/** Picks the mbox card, the file through the dialog, then starts. */
async function startMboxImport() {
  fireEvent.click(screen.getByRole("radio", { name: "Mbox file" }));
  fireEvent.click(screen.getByRole("button", { name: "Choose…" }));
  await waitFor(() => {
    expect(screen.getByLabelText("File")).toHaveValue("/home/me/Archive");
  });
  fireEvent.click(screen.getByRole("button", { name: "Start import" }));
  await screen.findByRole("progressbar", { name: "Import progress" });
}

function finished(ok: boolean, error: string | null) {
  return { kind: "JobFinished", job_id: 1, job_kind: IMPORT_JOB, ok, error } as const;
}

afterEach(() => {
  act(() => {
    useImportDialogStore.getState().setOpen(false);
  });
});

describe("ImportDialog", () => {
  it("imports, shows progress from events, then toasts the count", async () => {
    const transport = openDialog();
    await startMboxImport();
    expect(transport.jobs.started).toEqual([{ kind: "Mbox", path: "/home/me/Archive" }]);

    act(() => {
      transport.emit({
        kind: "JobProgress",
        job_id: 1,
        job_kind: IMPORT_JOB,
        done: 512,
        total: 2048,
      });
    });
    expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "25");
    expect(screen.getByText("512 B of 2.0 KB")).toBeInTheDocument();

    act(() => {
      transport.emit(finished(true, null));
    });
    expect(
      await screen.findByText("Imported 2,500 messages into Local Folders"),
    ).toBeInTheDocument();
    expect(useImportDialogStore.getState().open).toBe(false);
  });

  it("stops on Cancel and keeps what was imported", async () => {
    const transport = openDialog();
    await startMboxImport();
    fireEvent.click(screen.getByRole("button", { name: "Stop import" }));
    expect(transport.jobs.cancelled).toEqual([1]);
    act(() => {
      transport.emit(finished(false, "cancelled"));
    });
    expect(await screen.findByText("Import cancelled. Kept 2,500 messages.")).toBeInTheDocument();
  });

  it("shows a failure, stops the retries, and lets the user try again", async () => {
    const transport = openDialog();
    await startMboxImport();
    act(() => {
      transport.emit(finished(false, "No such file or directory (os error 2)"));
    });
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("No such file or directory (os error 2)");
    expect(transport.jobs.cancelled).toEqual([1]);
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(screen.getByRole("button", { name: "Start import" })).toBeInTheDocument();
  });

  it("ignores events for other jobs", async () => {
    const transport = openDialog();
    await startMboxImport();
    act(() => {
      transport.emit({ ...finished(true, null), job_id: 7 });
    });
    expect(screen.getByRole("progressbar")).toBeInTheDocument();
  });

  it("can't start without a path", () => {
    openDialog(createMockTransport({ pickedPath: null }));
    fireEvent.click(screen.getByRole("button", { name: "Choose…" }));
    expect(screen.getByRole("button", { name: "Start import" })).toBeDisabled();
  });
});

// ANCHOR: resumed_import_test
describe("an import resumed at start-up", () => {
  const resumed: JobSummary = {
    id: 1,
    kind: IMPORT_JOB,
    state: "Running",
    progress_done: 1024,
    progress_total: 2048,
    last_error: null,
  };

  it("is announced, followed in the dialog, and toasted when it ends", async () => {
    const transport = createMockTransport();
    vi.spyOn(transport, "listJobs").mockResolvedValue([resumed]);
    renderDialog(transport);
    expect(await screen.findByText(RESUMING_MESSAGE)).toBeInTheDocument();
    setOpen(true);
    const bar = await screen.findByRole("progressbar", { name: "Import progress" });
    expect(bar).toHaveAttribute("aria-valuenow", "50");
    act(() => {
      transport.emit(finished(true, null));
    });
    expect(
      await screen.findByText("Imported 2,500 messages into Local Folders"),
    ).toBeInTheDocument();
  });

  it("toasts a failure, since the dialog is closed", async () => {
    const transport = createMockTransport();
    vi.spyOn(transport, "listJobs").mockResolvedValue([resumed]);
    renderDialog(transport);
    await screen.findByText(RESUMING_MESSAGE);
    setOpen(true);
    await screen.findByRole("progressbar", { name: "Import progress" });
    setOpen(false);
    act(() => {
      transport.emit(finished(false, "Disk full"));
    });
    expect(await screen.findByText("The import stopped: Disk full")).toBeInTheDocument();
  });
});
// ANCHOR_END: resumed_import_test

describe("import commands and queries", () => {
  it("opens the dialog from the palette command", () => {
    const commands = createCommandRegistry();
    registerImportCommands(commands);
    expect(commands.run("import.open", { contexts: [] })).toBe(true);
    expect(useImportDialogStore.getState().open).toBe(true);
  });

  it("refetches the folder tree when an import ends", () => {
    const transport = createMockTransport();
    const queryClient = createQueryClient();
    queryClient.setQueryData(folderKeys.tree(), []);
    render(
      <TransportProvider transport={transport}>
        <QueryClientProvider client={queryClient}>
          <CoreEventBridge />
        </QueryClientProvider>
      </TransportProvider>,
    );
    act(() => {
      transport.emit(finished(false, "cancelled"));
    });
    expect(queryClient.getQueryState(folderKeys.tree())?.isInvalidated).toBe(true);
  });
});
