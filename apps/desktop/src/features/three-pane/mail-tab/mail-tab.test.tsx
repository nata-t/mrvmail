import { act, fireEvent, screen, within } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";

import { CoreRequestError, createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { firstMailTab } from "../three-pane.logic";
import type { MailTabState } from "../three-pane.types";
import { MailTab } from "./mail-tab";

/** A mail tab whose state lives here, as the tab store would keep it. */
function Harness({ onState }: { onState?: ((state: MailTabState) => void) | undefined }) {
  const [state, setState] = useState(firstMailTab);
  return (
    <MailTab
      tabId="tab-1"
      active
      state={state}
      updateState={(patch) => {
        setState((current) => {
          const next = { ...current, ...patch };
          onState?.(next);
          return next;
        });
      }}
    />
  );
}

function renderWorkspace(
  transport = createMockTransport(),
  onState?: (state: MailTabState) => void,
) {
  return renderWithCore(<Harness onState={onState} />, transport);
}

describe("MailTab", () => {
  it("opens on the first account's Inbox", async () => {
    renderWorkspace();
    expect(await screen.findByRole("heading", { name: "Inbox" })).toBeInTheDocument();
    const work = await screen.findByRole("tree", { name: "me@larkspur.example folders" });
    expect(work.querySelector('[aria-selected="true"]')).toHaveTextContent(/^Inbox/);
  });

  it("keeps the picked folder in the tab state, for the tab title", async () => {
    const states: MailTabState[] = [];
    renderWorkspace(createMockTransport(), (state) => states.push(state));
    fireEvent.click(await screen.findByRole("treeitem", { name: /^Archives/ }));
    expect(states.at(-1)).toMatchObject({ folderId: 106, folderName: "Archives", messageId: null });
  });

  it("shows the folder picked in the sidebar", async () => {
    renderWorkspace();
    fireEvent.click(await screen.findByRole("treeitem", { name: /^Archives/ }));
    expect(await screen.findByRole("heading", { name: "Archives" })).toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: /^Archives/ })).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });
});

describe("MailTab folders without local messages", () => {
  it("shows the not-downloaded state for a synced folder with messages on the server", async () => {
    renderWorkspace();
    fireEvent.click(await screen.findByRole("treeitem", { name: /^Caf/ }));
    expect(
      await screen.findByText("Messages for this folder haven't been downloaded yet"),
    ).toBeInTheDocument();
  });
});

describe("MailTab account menu", () => {
  it("shows unsubscribed folders once the menu turns them on", async () => {
    renderWorkspace();
    await screen.findByRole("tree", { name: "me@larkspur.example folders" });
    expect(screen.queryByRole("treeitem", { name: /^Unsubscribed/ })).not.toBeInTheDocument();
    fireEvent.keyDown(screen.getByRole("button", { name: "Options for me@larkspur.example" }), {
      key: "Enter",
    });
    fireEvent.click(
      await screen.findByRole("menuitemcheckbox", { name: "Show unsubscribed folders" }),
    );
    expect(await screen.findByRole("treeitem", { name: /^Unsubscribed/ })).toBeInTheDocument();
  });
});

describe("MailTab selection", () => {
  it("shows the picked message in the reader, and clears it with another folder", async () => {
    renderWorkspace();
    const list = await screen.findByRole("listbox", { name: "Messages" });
    const first = within(list).getAllByRole("option")[0];
    if (!first) throw new Error("no rows");
    fireEvent.click(first);
    expect(first).toHaveAttribute("aria-selected", "true");
    expect(screen.queryByText("No message selected")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("treeitem", { name: /^Archives/ }));
    expect(await screen.findByText("No message selected")).toBeInTheDocument();
  });
});

describe("MailTab while folders load", () => {
  it("shows the error, then the tree after Try again", async () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    const transport = createMockTransport();
    const list = transport.foldersTree.bind(transport);
    vi.spyOn(transport, "foldersTree")
      .mockRejectedValueOnce(
        new CoreRequestError({ kind: "Internal", message: "database is locked" }),
      )
      .mockImplementation(list);
    renderWorkspace(transport);
    expect(await screen.findByRole("alert")).toHaveTextContent("database is locked");
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(
      await screen.findByRole("tree", { name: "me@larkspur.example folders" }),
    ).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("shows folder placeholders until the tree arrives", async () => {
    const transport = createMockTransport();
    const list = transport.foldersTree.bind(transport);
    const waiting: (() => void)[] = [];
    vi.spyOn(transport, "foldersTree").mockImplementation(
      (accountId) =>
        new Promise((resolve) => {
          waiting.push(() => {
            void list(accountId).then(resolve);
          });
        }),
    );
    renderWorkspace(transport);
    expect(await screen.findByRole("status", { name: "Loading folders" })).toBeInTheDocument();
    act(() => {
      for (const arrive of waiting) arrive();
    });
    expect(
      await screen.findByRole("tree", { name: "me@larkspur.example folders" }),
    ).toBeInTheDocument();
    expect(screen.queryByRole("status", { name: "Loading folders" })).not.toBeInTheDocument();
  });
});
