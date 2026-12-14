import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";

import { FolderFlag, type FolderNode } from "@/shared/core-client";

import { FolderTree } from "./folder-tree";

function folder(id: number, name: string, extra: Partial<FolderNode> = {}): FolderNode {
  const base = { id, account_id: 1, parent_id: 100, name, flags: 0, total_count: 0 };
  return { ...base, unread_count: 0, children: [], ...extra };
}

const account = folder(100, "Work", {
  children: [
    folder(1, "Inbox", { flags: FolderFlag.Inbox }),
    folder(2, "Projects", { children: [folder(3, "Launch")] }),
    folder(4, "Receipts"),
  ],
});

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

describe("folder tree keyboard", () => {
  it("keeps exactly one row in the Tab order: the selected one", () => {
    render(<Tree />);
    const focusable = screen.getAllByRole("treeitem").filter((row) => row.tabIndex === 0);
    expect(focusable).toEqual([item("Inbox")]);
  });

  it("moves focus and selection with the arrow keys", () => {
    render(<Tree />);
    item("Inbox").focus();
    fireEvent.keyDown(item("Inbox"), { key: "ArrowDown" });
    expect(item("Projects")).toHaveFocus();
    expect(item("Projects")).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(item("Projects"), { key: "End" });
    expect(item("Receipts")).toHaveFocus();
    fireEvent.keyDown(item("Receipts"), { key: "Home" });
    expect(item("Inbox")).toHaveFocus();
  });

  it("closes and opens a folder with Left and Right, and enters it", () => {
    render(<Tree />);
    fireEvent.keyDown(item("Projects"), { key: "ArrowLeft" });
    expect(screen.queryByRole("treeitem", { name: "Launch" })).not.toBeInTheDocument();
    fireEvent.keyDown(item("Projects"), { key: "ArrowRight" });
    expect(item("Projects")).toHaveAttribute("aria-expanded", "true");
    fireEvent.keyDown(item("Projects"), { key: "ArrowRight" });
    expect(item("Launch")).toHaveFocus();
    fireEvent.keyDown(item("Launch"), { key: "ArrowLeft" });
    expect(item("Projects")).toHaveFocus();
  });
});
