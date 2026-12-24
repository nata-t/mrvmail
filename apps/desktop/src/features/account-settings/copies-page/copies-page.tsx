// design-ref: settings-row, settings-modal | am-copies.inc.xhtml's groups as U5 fig:Ml8zBe:1:174 document sections (16px semibold titles over settings-row.tsx rows); switch.tsx, input.tsx and folder-picker.tsx for folders
import type { ReactNode } from "react";

import type { IdentityView } from "@/shared/core-client";

/** The identity settings that name a folder. */
type FolderKey =
  | "copies.fcc_folder"
  | "copies.archives_folder"
  | "copies.drafts_folder"
  | "copies.templates_folder";

import { SwitchRow, TextRow } from "../setting-controls/setting-controls";
import { useIdentitySetting } from "../use-account-edits";
import { FolderPicker } from "./folder-picker";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">{title}</h2>
      <div>{children}</div>
    </section>
  );
}

// ANCHOR: copies_page
/** Copies & Folders (`am-copies.inc.xhtml`) for the default identity, saved as they change. */
export function CopiesPage({ identity, accountId }: { identity: IdentityView; accountId: number }) {
  const save = useIdentitySetting(identity.id);
  const s = identity.settings;
  const picker = (kind: string, key: FolderKey, label: string) => (
    <FolderPicker
      accountId={accountId}
      label={label}
      kind={kind}
      value={s[key]}
      onChange={(path) => {
        save(key, path);
      }}
    />
  );
  return (
    <div className="flex flex-col gap-6">
      <Section title="When sending messages">
        <SwitchRow
          label="Place a copy in the Sent folder"
          checked={s["copies.fcc_enabled"]}
          onChange={(on) => {
            save("copies.fcc_enabled", on);
          }}
        />
        {picker("Sent", "copies.fcc_folder", "Sent folder")}
        <SwitchRow
          label="Place replies in the folder of the message being replied to"
          checked={s["copies.fcc_reply_follows_parent"]}
          onChange={(on) => {
            save("copies.fcc_reply_follows_parent", on);
          }}
        />
        <TextRow
          label="Cc these addresses"
          description="Separate addresses with commas."
          value={s["copies.cc_list"]}
          onSave={(list) => {
            save("copies.cc_list", list);
          }}
        />
        <TextRow
          label="Bcc these addresses"
          description="Separate addresses with commas."
          value={s["copies.bcc_list"]}
          onSave={(list) => {
            save("copies.bcc_list", list);
          }}
        />
        <SwitchRow
          label="Bcc myself"
          checked={s["copies.bcc_self"]}
          onChange={(on) => {
            save("copies.bcc_self", on);
          }}
        />
      </Section>
      <Section title="Message archives">
        <SwitchRow
          label="Keep message archives"
          checked={s["copies.archive_enabled"]}
          onChange={(on) => {
            save("copies.archive_enabled", on);
          }}
        />
        {picker("Archives", "copies.archives_folder", "Archives folder")}
      </Section>
      <Section title="Drafts and templates">
        {picker("Drafts", "copies.drafts_folder", "Drafts folder")}
        {picker("Templates", "copies.templates_folder", "Templates folder")}
      </Section>
    </div>
  );
}
// ANCHOR_END: copies_page
