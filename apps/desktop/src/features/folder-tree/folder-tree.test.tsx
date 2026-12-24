import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, DOVECOT_TREE, GMAIL_TREE } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { FolderTree } from "./folder-tree";
import { buildNestedTree } from "./folder-tree.logic";
import { accountRoot, useAccountFolders, useFolderTree } from "./use-folder-tree";

const work = accountRoot(
  { id: 1, kind: "imap", display_name: "Work", email: null },
  buildNestedTree(DOVECOT_TREE, 1),
);
const personal = accountRoot(
  { id: 2, kind: "imap", display_name: "Personal", email: null },
  buildNestedTree(GMAIL_TREE, 2),
);

describe("FolderTree", () => {
  it("shows each folder with its unread count, subfolders indented", async () => {
    renderWithCore(<FolderTree account={work} selectedId={null} onSelect={vi.fn()} />);
    const inbox = await screen.findByRole("treeitem", { name: /Inbox/ });
    expect(inbox).toHaveAttribute("aria-level", "1");
    expect(screen.getByLabelText("14 unread")).toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: /^Launch/ })).toHaveAttribute("aria-level", "2");
  });

  it("marks the selected folder and reports clicks", async () => {
    const onSelect = vi.fn();
    renderWithCore(<FolderTree account={work} selectedId={105} onSelect={onSelect} />);
    const inbox = await screen.findByRole("treeitem", { name: /Inbox/ });
    expect(inbox).toHaveAttribute("aria-selected", "true");
    expect(inbox).toHaveAttribute("tabindex", "0");
    fireEvent.click(screen.getByRole("treeitem", { name: /Projects/ }));
    expect(onSelect).toHaveBeenCalledWith(expect.objectContaining({ name: "Projects" }));
  });

  it("folds and unfolds a folder, and remembers it", async () => {
    const transport = createMockTransport();
    renderWithCore(<FolderTree account={work} selectedId={null} onSelect={vi.fn()} />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "Collapse Projects" }));
    await waitFor(() => {
      expect(screen.queryByRole("treeitem", { name: /^Launch/ })).not.toBeInTheDocument();
    });
    expect(screen.getByRole("treeitem", { name: /Projects/ })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    expect(await transport.settingsGet("app", "ui.folder_tree.collapsed")).toEqual({
      collapsed: [101],
    });
    fireEvent.click(screen.getByRole("button", { name: "Expand Projects" }));
    expect(await screen.findByRole("treeitem", { name: /^Launch/ })).toBeInTheDocument();
  });

  it("shows an unselectable level muted and never selects it", async () => {
    const onSelect = vi.fn();
    renderWithCore(<FolderTree account={personal} selectedId={null} onSelect={onSelect} />);
    const gmail = await screen.findByRole("treeitem", { name: /\[Gmail\]/ });
    expect(gmail).toHaveAttribute("aria-disabled", "true");
    expect(gmail).not.toHaveAttribute("aria-selected");
    fireEvent.click(gmail);
    expect(onSelect).not.toHaveBeenCalled();
    await waitFor(() => {
      expect(screen.queryByRole("treeitem", { name: /^Spam/ })).not.toBeInTheDocument();
    });
    fireEvent.click(gmail);
    expect(await screen.findByRole("treeitem", { name: /^Spam/ })).toBeInTheDocument();
  });
});

function Counts() {
  const { data } = useAccountFolders(1);
  const inbox = data?.[0];
  return <p>{inbox ? `${inbox.name} ${String(inbox.unread_count)}` : "loading"}</p>;
}

function Roots() {
  const { data } = useFolderTree();
  return (
    <p>
      {data
        ? data.map((root) => `${root.name}:${String(root.children.length)}`).join(" ")
        : "loading"}
    </p>
  );
}

describe("useAccountFolders and useFolderTree", () => {
  it("refetches an account's tree on FolderTreeChanged and counts on FolderCountsChanged", async () => {
    const transport = createMockTransport();
    const rows = vi.spyOn(transport, "foldersTree");
    renderWithCore(<Counts />, transport);
    expect(await screen.findByText("Inbox 14")).toBeInTheDocument();
    transport.emit({ kind: "FolderTreeChanged", account: 1 });
    await waitFor(() => {
      expect(rows).toHaveBeenCalledTimes(2);
    });
    transport.emit({ kind: "FolderTreeChanged", account: 2 });
    transport.emit({ kind: "FolderCountsChanged", folder_ids: [105] });
    await waitFor(() => {
      expect(rows).toHaveBeenCalledTimes(3);
    });
  });

  it("builds one root per account", async () => {
    renderWithCore(<Roots />);
    expect(await screen.findByText(/larkspur.example:8 .*meadow.example:4/)).toBeInTheDocument();
  });
});
