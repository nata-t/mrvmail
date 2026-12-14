import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, FolderFlag, type FolderNode } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { FolderTree } from "./folder-tree";
import { useFolderTree } from "./use-folder-tree";

function folder(id: number, name: string, extra: Partial<FolderNode> = {}): FolderNode {
  const base = { id, account_id: 1, parent_id: 100, name, flags: 0, total_count: 9 };
  return { ...base, unread_count: 0, children: [], ...extra };
}

const account = folder(100, "Work", {
  parent_id: null,
  children: [
    folder(1, "Inbox", { flags: FolderFlag.Inbox, unread_count: 12 }),
    folder(2, "Projects", { children: [folder(3, "Launch")] }),
  ],
});

describe("FolderTree", () => {
  it("shows each folder with its unread count, subfolders indented", () => {
    render(<FolderTree account={account} selectedId={null} onSelect={vi.fn()} />);
    const inbox = screen.getByRole("treeitem", { name: /Inbox/ });
    expect(inbox).toHaveAttribute("aria-level", "1");
    expect(screen.getByLabelText("12 unread")).toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: "Launch" })).toHaveAttribute("aria-level", "2");
  });

  it("marks the selected folder and reports clicks", () => {
    const onSelect = vi.fn();
    render(<FolderTree account={account} selectedId={1} onSelect={onSelect} />);
    expect(screen.getByRole("treeitem", { name: /Inbox/ })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(screen.getByRole("treeitem", { name: /Inbox/ })).toHaveAttribute("tabindex", "0");
    fireEvent.click(screen.getByRole("treeitem", { name: /Projects/ }));
    expect(onSelect).toHaveBeenCalledWith(expect.objectContaining({ name: "Projects" }));
  });

  it("collapses and expands a folder with subfolders", () => {
    render(<FolderTree account={account} selectedId={null} onSelect={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Collapse Projects" }));
    expect(screen.queryByRole("treeitem", { name: "Launch" })).not.toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: /Projects/ })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    fireEvent.click(screen.getByRole("button", { name: "Expand Projects" }));
    expect(screen.getByRole("treeitem", { name: "Launch" })).toBeInTheDocument();
  });
});

function Counts() {
  const { data } = useFolderTree();
  const inbox = data?.[0]?.children[0];
  return <p>{inbox ? `${inbox.name} ${String(inbox.unread_count)}` : "loading"}</p>;
}

describe("useFolderTree", () => {
  it("sorts folders and refetches when FolderCountsChanged arrives", async () => {
    const transport = createMockTransport();
    const list = vi.spyOn(transport, "listFolders");
    renderWithCore(<Counts />, transport);
    expect(await screen.findByText(/^Inbox \d+$/)).toBeInTheDocument();
    transport.emit({ kind: "FolderCountsChanged", folder_ids: [105] });
    await waitFor(() => {
      expect(list).toHaveBeenCalledTimes(2);
    });
  });
});
