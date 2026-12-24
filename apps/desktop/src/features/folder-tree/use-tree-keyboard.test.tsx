import { fireEvent, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";

import { FolderFlag, type FolderNodeDto } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { FolderTree } from "./folder-tree";
import { buildNestedTree } from "./folder-tree.logic";
import { accountRoot } from "./use-folder-tree";

function row(id: number, name: string, extra: Partial<FolderNodeDto> = {}): FolderNodeDto {
  const base = { id, parent_id: null, name, remote_path: name, flags: 0, total: 0, unread: 0 };
  return { ...base, subscribed: true, selectable: true, sort_order: id, ...extra };
}

const account = accountRoot(
  { id: 1, kind: "imap", display_name: "Work", email: null },
  buildNestedTree(
    [
      row(1, "Inbox", { flags: FolderFlag.Inbox }),
      row(2, "Projects"),
      row(3, "Launch", { parent_id: 2 }),
      row(4, "Receipts"),
    ],
    1,
  ),
);

function Tree() {
  const [selected, setSelected] = useState<number | null>(1);
  return (
    <FolderTree
      account={account}
      selectedId={selected}
      onSelect={(node) => {
        setSelected(node.id);
      }}
    />
  );
}

const item = (name: string) => screen.getByRole("treeitem", { name: new RegExp(`^${name}`) });
const ready = () => screen.findByRole("treeitem", { name: /^Inbox/ });

describe("folder tree keyboard", () => {
  it("keeps exactly one row in the Tab order: the selected one", async () => {
    renderWithCore(<Tree />);
    await ready();
    const focusable = screen.getAllByRole("treeitem").filter((row) => row.tabIndex === 0);
    expect(focusable).toEqual([item("Inbox")]);
  });

  it("moves focus and selection with the arrow keys", async () => {
    renderWithCore(<Tree />);
    await ready();
    item("Inbox").focus();
    fireEvent.keyDown(item("Inbox"), { key: "ArrowDown" });
    expect(item("Projects")).toHaveFocus();
    expect(item("Projects")).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(item("Projects"), { key: "End" });
    expect(item("Receipts")).toHaveFocus();
    fireEvent.keyDown(item("Receipts"), { key: "Home" });
    expect(item("Inbox")).toHaveFocus();
  });

  it("closes and opens a folder with Left and Right, and enters it", async () => {
    renderWithCore(<Tree />);
    await ready();
    fireEvent.keyDown(item("Projects"), { key: "ArrowLeft" });
    await waitFor(() => {
      expect(screen.queryByRole("treeitem", { name: "Launch" })).not.toBeInTheDocument();
    });
    fireEvent.keyDown(item("Projects"), { key: "ArrowRight" });
    await waitFor(() => {
      expect(item("Projects")).toHaveAttribute("aria-expanded", "true");
    });
    fireEvent.keyDown(item("Projects"), { key: "ArrowRight" });
    expect(item("Launch")).toHaveFocus();
    fireEvent.keyDown(item("Launch"), { key: "ArrowLeft" });
    expect(item("Projects")).toHaveFocus();
  });
});
