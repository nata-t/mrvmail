// design-ref: settings-row, settings-modal | U5 fig:Ml8zBe:1:174 document column (16px semibold section titles over their rows); settings-row.tsx rows with switch.tsx and select.tsx controls; U9 fig:SMhKvO:2:29089 Enterprise settings lists
import type { ReactNode } from "react";

import type { AccountDetails } from "@/shared/core-client";

import { FolderRow, SelectRow, SwitchRow } from "../setting-controls/setting-controls";
import { useAccountSetting } from "../use-account-edits";
import { connectionOptions, DELETE_OPTIONS, minuteOptions } from "./server-options.logic";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">{title}</h2>
      <div>{children}</div>
    </section>
  );
}

// ANCHOR: server_options
/** The incoming server's options (`am-server.xhtml`, `am-server-advanced.xhtml`), saved as they change. */
export function ServerOptions({ account }: { account: AccountDetails }) {
  const save = useAccountSetting(account.id);
  const s = account.settings;
  return (
    <>
      <Section title="Message checking">
        <SwitchRow
          label="Check for new messages at startup"
          checked={s["server.check_on_startup"]}
          onChange={(on) => {
            save("server.check_on_startup", on);
          }}
        />
        <SelectRow
          label="Check for new messages every"
          value={String(s["server.check_every_minutes"])}
          options={minuteOptions(s["server.check_every_minutes"])}
          onChange={(minutes) => {
            save("server.check_every_minutes", Number(minutes));
          }}
        />
        <SwitchRow
          label="Allow immediate server notifications"
          description="The server tells mrvmail about new messages as they arrive (IMAP IDLE)."
          checked={s["imap.use_idle"]}
          onChange={(on) => {
            save("imap.use_idle", on);
          }}
        />
      </Section>
      <Section title="Deleting messages">
        <SelectRow
          label="When I delete a message"
          value={s["imap.delete_model"]}
          options={DELETE_OPTIONS}
          onChange={(model) => {
            save("imap.delete_model", model);
          }}
        />
        <FolderRow label="Trash folder" folder={s["imap.trash_folder"]} />
        <SwitchRow
          label="Clean up (expunge) Inbox on exit"
          checked={s["imap.cleanup_inbox_on_exit"]}
          onChange={(on) => {
            save("imap.cleanup_inbox_on_exit", on);
          }}
        />
        <SwitchRow
          label="Empty Trash on exit"
          checked={s["server.empty_trash_on_exit"]}
          onChange={(on) => {
            save("server.empty_trash_on_exit", on);
          }}
        />
      </Section>
      <Section title="Advanced">
        <SwitchRow
          label="Show only subscribed folders"
          checked={s["imap.use_subscription"]}
          onChange={(on) => {
            save("imap.use_subscription", on);
          }}
        />
        <SelectRow
          label="Server connections to keep open"
          description="More connections let several folders update at once."
          value={String(s["imap.max_connections"])}
          options={connectionOptions(s["imap.max_connections"])}
          onChange={(count) => {
            save("imap.max_connections", Number(count));
          }}
        />
      </Section>
    </>
  );
}
// ANCHOR_END: server_options
