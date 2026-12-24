import { describe, expect, it, vi } from "vitest";

import type { FolderNode, SetupStage, ViewOptions, ViewRow } from "./bindings";
import { CoreRequestError } from "./core-error";
import { DEMO_MESSAGE_COUNT } from "./demo/demo-mail.fixtures";
import { MOCK_CERT_SHA256 } from "./mock-account-setup.fixtures";
import { createMockTransport, type MockTransport } from "./mock-transport";

const newestFirst: ViewOptions = { sort: "Date", descending: true, grouping: "Unthreaded" };

function flatten(nodes: FolderNode[]): FolderNode[] {
  return nodes.flatMap((node) => [node, ...flatten(node.children)]);
}

function dateOf(row: ViewRow): number {
  return row.kind === "Message" ? row.date : row.kind === "Thread" ? row.newest.date : 0;
}

async function inboxOf(transport: MockTransport, account: string): Promise<FolderNode> {
  const roots = await transport.listFolders();
  const inbox = roots.find((r) => r.name === account)?.children.find((f) => f.name === "Inbox");
  if (!inbox) throw new Error(`no ${account} inbox`);
  return inbox;
}

/** The stage kinds a transport reports, in order, for every setup. */
function recordStages(transport: MockTransport): SetupStage["kind"][] {
  const kinds: SetupStage["kind"][] = [];
  transport.onEvent((event) => {
    if (event.kind === "AccountSetupProgress") kinds.push(event.stage.kind);
  });
  return kinds;
}

async function lookUp(transport: MockTransport, email: string, until: SetupStage["kind"]) {
  const stages = recordStages(transport);
  const id = await transport.accountSetupStart(email, "Bo");
  await vi.waitFor(() => {
    expect(stages.at(-1)).toBe(until);
  });
  return { id, stages };
}

/** One suite every transport must pass. Phase 4 runs it against the real core too. */
function transportContract(name: string, make: () => MockTransport) {
  describe(`${name}: settings`, () => {
    it("reads a missing setting as null", async () => {
      expect(await make().settingsGet("app", "ui.tabs")).toBeNull();
    });

    it("round-trips a value per scope", async () => {
      const transport = make();
      await transport.settingsSet("app", "ui.panes", { vertical: [20, 30, 50] });
      await transport.settingsSet("account:1", "ui.panes", [1]);
      expect(await transport.settingsGet("app", "ui.panes")).toEqual({ vertical: [20, 30, 50] });
      expect(await transport.settingsGet("account:1", "ui.panes")).toEqual([1]);
      expect(await transport.settingsGet("account:2", "ui.panes")).toBeNull();
    });

    it("emits SettingChanged after a write, until unsubscribed", async () => {
      const transport = make();
      const listener = vi.fn();
      const stop = transport.onEvent(listener);
      await transport.settingsSet("app", "ui.theme", { theme: "dark" });
      expect(listener).toHaveBeenCalledWith({
        kind: "SettingChanged",
        scope: "app",
        key: "ui.theme",
      });
      stop();
      await transport.settingsSet("app", "ui.theme", { theme: "light" });
      expect(listener).toHaveBeenCalledTimes(1);
    });

    it("rejects bad keys and oversize values as InvalidInput", async () => {
      const transport = make();
      const invalid = { error: { kind: "InvalidInput" } };
      await expect(transport.settingsGet("app", "UI/tabs")).rejects.toMatchObject(invalid);
      await expect(
        transport.settingsSet("app", "ui.tabs", "x".repeat(300_000)),
      ).rejects.toBeInstanceOf(CoreRequestError);
      expect(await transport.settingsGet("app", "ui.tabs")).toBeNull();
    });
  });

  describe(`${name}: folders and views`, () => {
    it("lists one root per account with every folder and message below", async () => {
      const roots = await make().listFolders();
      expect(roots.map((r) => r.name)).toEqual(["Work", "Personal"]);
      const folders = flatten(roots).filter((node) => node.parent_id !== null);
      expect(folders).toHaveLength(14);
      expect(folders.reduce((sum, f) => sum + f.total_count, 0)).toBe(DEMO_MESSAGE_COUNT);
    });

    it("opens a folder view whose count matches the folder, newest first", async () => {
      const transport = make();
      const inbox = await inboxOf(transport, "Work");
      const handle = await transport.openView({ kind: "Folder", value: inbox.id }, newestFirst);
      expect(await transport.viewCount(handle)).toBe(inbox.total_count);
      const window = await transport.viewWindow(handle, 0, 50);
      expect(window).toMatchObject({ offset: 0, total: inbox.total_count });
      expect(window.rows).toHaveLength(50);
      const dates = window.rows.map(dateOf);
      expect(dates).toEqual([...dates].sort((a, b) => b - a));
    });

    it("collapses threads in a threaded view", async () => {
      const transport = make();
      const spec = { kind: "Folder", value: (await inboxOf(transport, "Work")).id } as const;
      const flat = await transport.viewCount(await transport.openView(spec, newestFirst));
      const threaded = await transport.openView(spec, { ...newestFirst, grouping: "Threaded" });
      const { rows } = await transport.viewWindow(threaded, 0, flat);
      expect(rows.length).toBeLessThan(flat);
      const counted = rows.reduce(
        (sum, row) => sum + (row.kind === "Thread" ? row.message_count : 0),
        0,
      );
      expect(counted).toBe(flat);
    });

    it("updates sort and grouping in place", async () => {
      const transport = make();
      const spec = { kind: "Folder", value: (await inboxOf(transport, "Work")).id } as const;
      const handle = await transport.openView(spec, newestFirst);
      const flat = await transport.viewCount(handle);
      const oldestFirst = { ...newestFirst, descending: false };
      expect(await transport.updateView(handle, oldestFirst)).toBe(flat);
      const dates = (await transport.viewWindow(handle, 0, 20)).rows.map(dateOf);
      expect(dates).toEqual([...dates].sort((a, b) => a - b));
      const threads = await transport.updateView(handle, { ...newestFirst, grouping: "Threaded" });
      expect(threads).toBeLessThan(flat);
    });

    it("opens one thread oldest first, then all of them", async () => {
      const transport = make();
      const spec = { kind: "Folder", value: (await inboxOf(transport, "Work")).id } as const;
      const handle = await transport.openView(spec, { ...newestFirst, grouping: "Threaded" });
      const closed = await transport.viewCount(handle);
      const { rows } = await transport.viewWindow(handle, 0, closed);
      const big = rows.find((r) => r.kind === "Thread" && r.message_count > 1);
      if (big?.kind !== "Thread") throw new Error("no multi-message thread in the demo inbox");
      const opened = await transport.setThreadExpanded(handle, big.thread_id, true);
      expect(opened).toBe(closed + big.message_count);
      const at = rows.indexOf(big);
      const window = await transport.viewWindow(handle, at, big.message_count + 1);
      expect(window.rows[0]).toMatchObject({ kind: "Thread", expanded: true });
      const dates = window.rows.slice(1).map(dateOf);
      expect(dates).toEqual([...dates].sort((a, b) => a - b));
      const everything = await transport.setAllThreadsExpanded(handle, true);
      expect(everything).toBe(
        closed + (await transport.viewCount(await transport.openView(spec, newestFirst))),
      );
      expect(await transport.setAllThreadsExpanded(handle, false)).toBe(closed);
    });

    it("lists one account's folders as rows that nest and refresh on request", async () => {
      const transport = make();
      const rows = await transport.foldersTree(2);
      const gmail = rows.find((row) => row.name === "[Gmail]");
      expect(gmail?.selectable).toBe(false);
      expect(rows.filter((row) => row.parent_id === gmail?.id).length).toBeGreaterThan(2);
      const events: string[] = [];
      transport.onEvent((event) => events.push(event.kind));
      await transport.syncRefreshFolders(2);
      expect(events).toEqual(["AccountStatusChanged", "AccountStatusChanged", "FolderTreeChanged"]);
    });

    it("rejects a closed view as InvalidInput", async () => {
      const transport = make();
      const handle = await transport.openView({ kind: "Unread" }, newestFirst);
      await transport.closeView(handle);
      await expect(transport.viewCount(handle)).rejects.toMatchObject({
        error: { kind: "InvalidInput" },
      });
    });
  });

  describe(`${name}: accounts`, () => {
    it("lists each account with its kind and address, in sidebar order", async () => {
      const accounts = await make().accountsList();
      expect(accounts.map((a) => [a.kind, a.email])).toEqual([
        ["imap", "me@larkspur.example"],
        ["imap", "me@meadow.example"],
      ]);
    });
  });

  describe(`${name}: account setup`, () => {
    it("finds a config, verifies it and saves the account", async () => {
      const transport = make();
      const { id, stages } = await lookUp(transport, "found@mrv.test", "found");
      const config = await transport.accountSetupConfig(id);
      expect(config?.incoming).toMatchObject({ host: "mail.mrv.test", security: "tls" });
      expect(config?.identity).toEqual({ real_name: "Bo", email: "found@mrv.test" });
      await expect(transport.accountSetupVerify(id, null, "secret")).resolves.toEqual(config);
      const changed = vi.fn();
      transport.onEvent(changed);
      const account = await transport.accountSetupFinish(id);
      expect(stages).toEqual(["lookingUp", "found", "verifying", "verified"]);
      expect(changed).toHaveBeenCalledWith({ kind: "AccountsChanged" });
      expect((await transport.accountsList()).at(-1)).toMatchObject({ id: account });
    });

    it("guesses, then reports notFound with no config", async () => {
      const transport = make();
      const { id, stages } = await lookUp(transport, "nobody@example.invalid", "notFound");
      expect(stages).toContain("guessing");
      expect(await transport.accountSetupConfig(id)).toBeNull();
    });

    it("re-tests typed hosts with port 0 as detect", async () => {
      const transport = make();
      const { id } = await lookUp(transport, "nobody@example.invalid", "notFound");
      const found = (await lookUp(transport, "found@mrv.test", "found")).id;
      const typed = await transport.accountSetupConfig(found);
      if (!typed) throw new Error("no config");
      const partial = { ...typed, identity: { real_name: "Bo", email: "nobody@example.invalid" } };
      const incoming = { ...partial.incoming, host: "in.example.invalid", port: 0 };
      const stages = recordStages(transport);
      await transport.accountSetupRetest(id, { ...partial, incoming });
      await vi.waitFor(() => {
        expect(stages).toEqual(["lookingUp", "guessing", "found"]);
      });
      const config = await transport.accountSetupConfig(id);
      expect(config).toMatchObject({ source: { kind: "guess" } });
      expect(config?.incoming).toMatchObject({ host: "in.example.invalid", port: 993 });
    });

    it("rejects a wrong password and won't save", async () => {
      const transport = make();
      const { id, stages } = await lookUp(transport, "found@mrv.test", "found");
      const invalid = { error: { kind: "InvalidInput" } };
      await expect(transport.accountSetupVerify(id, null, "wrong")).rejects.toMatchObject(invalid);
      expect(stages.at(-1)).toBe("failed");
      await expect(transport.accountSetupFinish(id)).rejects.toMatchObject(invalid);
    });

    it("asks to trust a self-signed certificate, then verifies", async () => {
      const transport = make();
      const failures: SetupStage[] = [];
      transport.onEvent((e) => {
        if (e.kind === "AccountSetupProgress" && e.stage.kind === "failed") failures.push(e.stage);
      });
      const { id } = await lookUp(transport, "selfsigned@mrv.test", "found");
      await expect(transport.accountSetupVerify(id, null, "secret")).rejects.toBeInstanceOf(
        CoreRequestError,
      );
      expect(failures[0]).toMatchObject({ failure: { kind: "certificate", overridable: true } });
      await expect(transport.accountSetupTrustCertificate(id, "00")).rejects.toThrow();
      await transport.accountSetupTrustCertificate(id, MOCK_CERT_SHA256);
      await expect(transport.accountSetupVerify(id, null, "secret")).resolves.toBeTruthy();
    });

    it("rejects a bad address and forgets a cancelled setup", async () => {
      const transport = make();
      await expect(transport.accountSetupStart("no-at-sign", "Bo")).rejects.toMatchObject({
        error: { kind: "InvalidInput" },
      });
      const id = await transport.accountSetupStart("found@mrv.test", "Bo");
      await transport.accountSetupCancel(id);
      await expect(transport.accountSetupConfig(id)).rejects.toBeInstanceOf(CoreRequestError);
    });
  });

  describe(`${name}: events`, () => {
    it("delivers emitted events to every listener", () => {
      const transport = make();
      const [first, second] = [vi.fn(), vi.fn()];
      transport.onEvent(first);
      transport.onEvent(second);
      transport.emit({ kind: "MessagesChanged", view_ids: [3] });
      expect(first).toHaveBeenCalledWith({ kind: "MessagesChanged", view_ids: [3] });
      expect(second).toHaveBeenCalledTimes(1);
    });
  });
}

transportContract("MockTransport", () => createMockTransport());

describe("MockTransport fixtures", () => {
  it("lists no accounts on a first run", async () => {
    await expect(createMockTransport({ accounts: [] }).accountsList()).resolves.toEqual([]);
  });
});

describe("MockTransport in browser mode", () => {
  it("keeps settings across a reload through localStorage", async () => {
    localStorage.clear();
    await createMockTransport({ persistSettings: true }).settingsSet("app", "ui.theme", {
      theme: "dark",
    });
    const reloaded = createMockTransport({ persistSettings: true });
    expect(await reloaded.settingsGet("app", "ui.theme")).toEqual({ theme: "dark" });
    expect(await createMockTransport().settingsGet("app", "ui.theme")).toBeNull();
  });
});
