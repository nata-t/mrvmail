import { describe, expect, it } from "vitest";

import { DOVECOT_TREE, FolderFlag, GMAIL_TREE, type FolderNodeDto } from "@/shared/core-client";

import {
  buildNestedTree,
  findFolder,
  firstInbox,
  flattenVisible,
  sortFolders,
} from "./folder-tree.logic";
import type { FolderTreeNode } from "./folder-tree.types";
import { accountRoot } from "./use-folder-tree";

function row(
  id: number,
  name: string,
  flags = 0,
  extra: Partial<FolderNodeDto> = {},
): FolderNodeDto {
  const base = { id, parent_id: null, name, remote_path: name, flags, total: 0, unread: 0 };
  return { ...base, subscribed: true, selectable: true, sort_order: null, ...extra };
}

function folder(id: number, name: string, flags = 0): FolderTreeNode {
  const base = { id, account_id: 1, parent_id: null, name, flags, total_count: 0 };
  const more = { unread_count: 0, selectable: true, subscribed: true, remote_path: name };
  return { ...base, ...more, sort_order: null, children: [] };
}

const names = (nodes: readonly FolderTreeNode[]) => nodes.map((node) => node.name);

describe("buildNestedTree", () => {
  it("nests rows under their parent in the server's order", () => {
    const tree = buildNestedTree(DOVECOT_TREE, 1);
    expect(names(tree)).toEqual([
      "Inbox",
      "Drafts",
      "Sent",
      "Archives",
      "Junk",
      "Trash",
      "Café",
      "Projects",
    ]);
    const projects = tree.find((node) => node.name === "Projects");
    expect(names(projects?.children ?? [])).toEqual(["Launch"]);
    expect(projects?.children[0]?.account_id).toBe(1);
  });

  it("hides unsubscribed folders unless asked, keeping unselectable levels", () => {
    expect(names(buildNestedTree(DOVECOT_TREE, 1))).not.toContain("Unsubscribed");
    const all = buildNestedTree(DOVECOT_TREE, 1, { showUnsubscribed: true });
    expect(names(all)).toContain("Unsubscribed");
    const gmail = buildNestedTree(GMAIL_TREE, 2);
    const level = gmail.find((node) => node.name === "[Gmail]");
    expect(level?.selectable).toBe(false);
    expect(names(level?.children ?? [])).toEqual([
      "All Mail",
      "Drafts",
      "Sent Mail",
      "Spam",
      "Trash",
    ]);
  });

  it("puts a folder whose parent is hidden at the top", () => {
    const rows = [
      row(1, "Inbox", FolderFlag.Inbox),
      row(2, "Old", 0, { subscribed: false }),
      row(3, "Deep", 0, { parent_id: 2 }),
    ];
    expect(names(buildNestedTree(rows, 1))).toEqual(["Inbox", "Deep"]);
  });

  // TB/mailnews/db/panorama/test/xpcshell/test_sort.js: without a stored
  // order, special folders first, then names ignoring case and accents.
  it("falls back to roles then names when rows carry no sort order", () => {
    const rows = [
      row(1, "Zulu"),
      row(2, "Trash", FolderFlag.Trash),
      row(3, "ëcho"),
      row(4, "Inbox", FolderFlag.Inbox),
      row(5, "golf"),
      row(6, "Sent", FolderFlag.SentMail),
    ];
    expect(names(buildNestedTree(rows, 1))).toEqual([
      "Inbox",
      "Sent",
      "Trash",
      "ëcho",
      "golf",
      "Zulu",
    ]);
  });
});

describe("sortFolders and flattenVisible", () => {
  const tree = buildNestedTree(
    [
      row(1, "Inbox", FolderFlag.Inbox),
      row(2, "Projects"),
      row(3, "Launch", 0, { parent_id: 2 }),
      row(4, "Press", 0, { parent_id: 3 }),
    ],
    1,
  );

  it("sorts every level", () => {
    const shuffled = [folder(2, "Zeta"), folder(1, "Alpha")];
    expect(names(sortFolders(shuffled))).toEqual(["Alpha", "Zeta"]);
  });

  it("lists open folders' children below them and hides folded ones", () => {
    const open = flattenVisible(tree, new Set());
    expect(open.map((r) => [r.node.name, r.depth, r.expanded])).toEqual([
      ["Inbox", 0, false],
      ["Projects", 0, true],
      ["Launch", 1, true],
      ["Press", 2, false],
    ]);
    const folded = flattenVisible(tree, new Set([2]));
    expect(folded.map((r) => r.node.name)).toEqual(["Inbox", "Projects"]);
    expect(folded[1]).toMatchObject({ hasChildren: true, expanded: false });
  });
});

describe("findFolder and firstInbox", () => {
  const roots = [
    accountRoot(
      { id: 1, kind: "imap", display_name: "Work", email: null },
      buildNestedTree(DOVECOT_TREE, 1),
    ),
    accountRoot(
      { id: 2, kind: "imap", display_name: "Personal", email: null },
      buildNestedTree(GMAIL_TREE, 2),
    ),
  ];

  it("finds a folder at any depth", () => {
    expect(findFolder(roots, 102)?.name).toBe("Launch");
    expect(findFolder(roots, 999)).toBeNull();
    expect(findFolder(roots, null)).toBeNull();
  });

  it("starts on the first account's Inbox", () => {
    expect(firstInbox(roots)?.id).toBe(105);
    expect(firstInbox([])).toBeNull();
  });
});
