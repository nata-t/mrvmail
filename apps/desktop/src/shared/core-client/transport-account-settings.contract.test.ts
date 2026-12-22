import { describe, expect, it } from "vitest";

import { CoreRequestError } from "./core-error";
import { createMockTransport, type MockTransport } from "./mock-transport";

/** The account settings half of the transport contract (6.7.2). */
function accountSettingsContract(name: string, make: () => MockTransport) {
  async function firstAccount(transport: MockTransport) {
    const [account] = await transport.accountsList();
    if (!account) throw new Error("the fixtures have an account");
    return transport.accountDetails(account.id);
  }

  describe(`${name}: account settings`, () => {
    it("reads an account's servers, identity and default settings", async () => {
      const details = await firstAccount(make());
      expect(details.incoming.role).toBe("incoming");
      expect(details.outgoing.protocol).toBe("smtp");
      expect(details.identities[0]?.is_default).toBe(true);
      expect(details.settings["server.check_every_minutes"]).toBe(10);
      expect(details.identities[0]?.settings["copies.fcc_enabled"]).toBe(true);
    });

    it("saves settings, identities and servers, announcing each", async () => {
      const transport = make();
      const kinds: string[] = [];
      transport.onEvent((event) => kinds.push(event.kind));
      const { id, incoming, identities } = await firstAccount(transport);
      await transport.accountSettingSet(id, "server.check_every_minutes", 5);
      const identity = identities[0];
      if (!identity) throw new Error("an identity");
      await transport.identitySettingSet(identity.id, "copies.bcc_self", true);
      await transport.accountUpdateIdentity({ ...identity, identity_id: identity.id, name: "Bo" });
      await transport.accountUpdateServer({ ...incoming, server_id: incoming.id, port: 143 });
      const after = await transport.accountDetails(id);
      expect(after.settings["server.check_every_minutes"]).toBe(5);
      expect(after.identities[0]?.settings["copies.bcc_self"]).toBe(true);
      expect(after.identities[0]?.name).toBe("Bo");
      expect(after.incoming.port).toBe(143);
      expect(kinds.filter((kind) => kind === "AccountsChanged")).toHaveLength(4);
    });

    it("keeps the old server when the re-check fails, and refuses bad values", async () => {
      const transport = make();
      const { id, outgoing } = await firstAccount(transport);
      const patch = { ...outgoing, server_id: outgoing.id, host: "nowhere.invalid" };
      await expect(transport.accountUpdateServer(patch)).rejects.toThrow(/Outgoing server/);
      expect((await transport.accountDetails(id)).outgoing.host).toBe(outgoing.host);
      await expect(
        transport.accountSettingSet(id, "server.check_every_minutes", "soon"),
      ).rejects.toBeInstanceOf(CoreRequestError);
    });

    it("changes a password without keeping it", async () => {
      const transport = make();
      const { incoming } = await firstAccount(transport);
      await transport.accountSetPassword(incoming.id, "new secret");
      expect(transport.savedPasswords).toEqual([incoming.id]);
      const after = await firstAccount(transport);
      expect(after.incoming.has_password).toBe(true);
      expect(JSON.stringify(after)).not.toContain("new secret");
    });

    it("removes an account from the list and the folder tree", async () => {
      const transport = make();
      const { id } = await firstAccount(transport);
      const before = (await transport.listFolders()).length;
      await transport.accountRemove(id, { remove_credentials: true });
      expect((await transport.accountsList()).map((a) => a.id)).not.toContain(id);
      expect(await transport.listFolders()).toHaveLength(before - 1);
      await expect(transport.accountDetails(id)).rejects.toThrow(/no account/);
    });

    it("renames an account and its folder-tree root, and resets an empty name", async () => {
      const transport = make();
      const kinds: string[] = [];
      transport.onEvent((event) => kinds.push(event.kind));
      const { id, email } = await firstAccount(transport);
      await transport.accountRename(id, "  Day job  ");
      const named = (await transport.accountsList()).find((a) => a.id === id);
      expect(named?.display_name).toBe("Day job");
      expect((await transport.accountDetails(id)).display_name).toBe("Day job");
      const root = (await transport.listFolders()).find((r) => r.account_id === id);
      expect(root?.name).toBe("Day job");
      await transport.accountRename(id, "");
      expect((await transport.accountDetails(id)).display_name).toBe(email);
      await expect(transport.accountRename(id, "x".repeat(101))).rejects.toThrow(/longer than/);
      expect(kinds.filter((kind) => kind === "AccountsChanged")).toHaveLength(2);
    });
  });
}

accountSettingsContract("MockTransport", () => createMockTransport());
