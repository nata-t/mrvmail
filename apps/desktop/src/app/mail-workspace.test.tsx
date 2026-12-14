import { act, fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { CoreRequestError, createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { MailWorkspace } from "./mail-workspace";

function renderWorkspace() {
  return renderWithCore(
    <MailWorkspace list={(folder) => <h1>{folder?.name ?? "no folder"}</h1>} reader={null} />,
  );
}

describe("MailWorkspace", () => {
  it("opens on the first account's Inbox", async () => {
    renderWorkspace();
    expect(await screen.findByRole("heading", { name: "Inbox" })).toBeInTheDocument();
    const work = await screen.findByRole("tree", { name: "Work folders" });
    expect(work.querySelector('[aria-selected="true"]')).toHaveTextContent(/^Inbox/);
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

describe("MailWorkspace while folders load", () => {
  it("shows the error, then the tree after Try again", async () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    const transport = createMockTransport();
    const list = transport.listFolders.bind(transport);
    vi.spyOn(transport, "listFolders")
      .mockRejectedValueOnce(
        new CoreRequestError({ kind: "Internal", message: "database is locked" }),
      )
      .mockImplementation(list);
    renderWithCore(<MailWorkspace list={() => null} reader={null} />, transport);
    expect(await screen.findByRole("alert")).toHaveTextContent("database is locked");
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(await screen.findByRole("tree", { name: "Work folders" })).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("shows folder placeholders until the tree arrives", async () => {
    const transport = createMockTransport();
    const list = transport.listFolders.bind(transport);
    let arrive = () => undefined as unknown;
    vi.spyOn(transport, "listFolders").mockImplementation(
      () =>
        new Promise((resolve) => {
          arrive = () => {
            void list().then(resolve);
          };
        }),
    );
    renderWithCore(<MailWorkspace list={() => null} reader={null} />, transport);
    expect(await screen.findByRole("status", { name: "Loading folders" })).toBeInTheDocument();
    act(() => {
      arrive();
    });
    expect(await screen.findByRole("tree", { name: "Work folders" })).toBeInTheDocument();
    expect(screen.queryByRole("status", { name: "Loading folders" })).not.toBeInTheDocument();
  });
});
