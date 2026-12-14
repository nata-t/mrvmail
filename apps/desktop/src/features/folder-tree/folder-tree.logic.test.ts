import { describe, expect, it } from "vitest";

import { FolderFlag, type FolderNode } from "@/shared/core-client";

import {
  findFolder,
  firstInbox,
  flattenVisible,
  parentIds,
  sortAccountFolders,
  sortFolders,
} from "./folder-tree.logic";

function folder(id: number, name: string, flags = 0, children: FolderNode[] = []): FolderNode {
  return {
    id,
    account_id: 1,
    parent_id: 16,
    name,
    flags,
    total_count: 0,
    unread_count: 0,
    children,
  };
}

const names = (nodes: FolderNode[]) => nodes.map((node) => node.name);

describe("sortFolders", () => {
  // TB/mailnews/db/panorama/test/xpcshell/test_sort.js, testSpecialFolders (first step).
  it("puts special folders first in Thunderbird's order, then the rest by name", () => {
    const children = [
      folder(21, "X-Ray"),
      folder(23, "Yankee"),
      folder(25, "Zulu"),
      folder(24, "Sent", FolderFlag.SentMail),
      folder(26, "Drafts", FolderFlag.Drafts),
      folder(18, "Trash", FolderFlag.Trash),
      folder(17, "Archives", FolderFlag.Archive),
      folder(20, "Inbox", FolderFlag.Inbox),
      folder(27, "Templates", FolderFlag.Templates),
      folder(28, "Virtual", FolderFlag.Virtual),
      folder(19, "Unsent Messages", FolderFlag.Queue),
      folder(22, "Junk", FolderFlag.Junk),
    ];
    expect(names(sortFolders(children))).toEqual([
      "Inbox",
      "Drafts",
      "Templates",
      "Sent",
      "Archives",
      "Junk",
      "Trash",
      "Virtual",
      "Unsent Messages",
      "X-Ray",
      "Yankee",
      "Zulu",
    ]);
  });

  // test_sort.js, testNullOrdinals: names ignore case and accents.
  it("sorts plain folders by name, ignoring case and accents", () => {
    const children = [
      folder(1, "Hotel"),
      folder(2, "golf"),
      folder(3, "Foxtrot"),
      folder(4, "ëcho"),
    ];
    expect(names(sortFolders(children))).toEqual(["ëcho", "Foxtrot", "golf", "Hotel"]);
  });

  it("sorts every level", () => {
    const tree = [folder(1, "Projects", 0, [folder(3, "Zeta"), folder(2, "Alpha")])];
    expect(names(sortFolders(tree)[0]?.children ?? [])).toEqual(["Alpha", "Zeta"]);
  });
});

describe("flattenVisible", () => {
  const tree = [
    folder(1, "Inbox", FolderFlag.Inbox),
    folder(2, "Projects", 0, [folder(3, "Launch", 0, [folder(4, "Press")])]),
  ];

  it("lists open folders' children below them, one level deeper", () => {
    const rows = flattenVisible(tree, new Set(parentIds(tree)));
    expect(rows.map((row) => [row.node.name, row.depth, row.expanded])).toEqual([
      ["Inbox", 0, false],
      ["Projects", 0, true],
      ["Launch", 1, true],
      ["Press", 2, false],
    ]);
  });

  it("hides a closed folder's children", () => {
    const rows = flattenVisible(tree, new Set([3]));
    expect(rows.map((row) => row.node.name)).toEqual(["Inbox", "Projects"]);
    expect(rows[1]).toMatchObject({ hasChildren: true, expanded: false });
  });
});

describe("sortAccountFolders", () => {
  it("keeps the accounts in order and sorts inside each", () => {
    const roots = [
      folder(200, "Work", 0, [
        folder(2, "Sent", FolderFlag.SentMail),
        folder(1, "Inbox", FolderFlag.Inbox),
      ]),
      folder(100, "Personal"),
    ];
    const sorted = sortAccountFolders(roots);
    expect(names(sorted)).toEqual(["Work", "Personal"]);
    expect(names(sorted[0]?.children ?? [])).toEqual(["Inbox", "Sent"]);
  });
});

describe("findFolder and firstInbox", () => {
  const roots = [
    folder(100, "Work", 0, [
      folder(2, "Sent", FolderFlag.SentMail),
      folder(1, "Inbox", FolderFlag.Inbox, [folder(5, "Deep")]),
    ]),
    folder(200, "Personal", 0, [folder(3, "Inbox", FolderFlag.Inbox)]),
  ];

  it("finds a folder at any depth", () => {
    expect(findFolder(roots, 5)?.name).toBe("Deep");
    expect(findFolder(roots, 99)).toBeNull();
    expect(findFolder(roots, null)).toBeNull();
  });

  it("starts on the first account's Inbox", () => {
    expect(firstInbox(roots)?.id).toBe(1);
    expect(firstInbox([])).toBeNull();
  });
});
