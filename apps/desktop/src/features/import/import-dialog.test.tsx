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
  type MockTransport,
} from "@/shared/core-client";
import { ThemeProvider, Toaster } from "@/shared/design-system";
import { createCommandRegistry } from "@/shared/keyboard";
import { renderWithCore } from "@/test/render-with-core";

import { ImportDialog } from "./import-dialog";
import { registerImportCommands } from "./import.commands";
import { IMPORT_JOB } from "./import.queries";
import { useImportDialogStore } from "./import.store";

function folders(total: number): FolderNode[] {
  const inbox = { id: 1, account_id: 1, parent_id: null, name: "INBOX", flags: 0 };
  return [{ ...inbox, total_count: total, unread_count: 0, children: [] }];
}

/** The dialog, open, over a mock transport whose folders hold 10 messages, then 2,510. */
function openDialog(transport: MockTransport = createMockTransport()) {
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
  act(() => {
    useImportDialogStore.getState().setOpen(true);
  });
  return transport;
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
