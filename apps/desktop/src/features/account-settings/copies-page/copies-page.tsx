// design-ref: settings-row, settings-modal | am-copies.inc.xhtml's groups as U5 fig:Ml8zBe:1:174 document sections (16px semibold titles over settings-row.tsx rows); switch.tsx, input.tsx and a disabled select.tsx for folders
import type { ReactNode } from "react";

import type { IdentityView } from "@/shared/core-client";

import { FolderRow, SwitchRow, TextRow } from "../setting-controls/setting-controls";
import { useIdentitySetting } from "../use-account-edits";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">{title}</h2>
      <div>{children}</div>
    </section>
  );
}

/** A chosen folder, or the account's own folder of that kind. */
function folderName(folder: string | null, fallback: string): string {
  return folder ?? `${fallback} on this account`;
}

// ANCHOR: copies_page
/** Copies & Folders (`am-copies.inc.xhtml`) for the default identity, saved as they change. */
export function CopiesPage({ identity }: { identity: IdentityView }) {
  const save = useIdentitySetting(identity.id);
  const s = identity.settings;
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
        <FolderRow label="Sent folder" folder={folderName(s["copies.fcc_folder"], "Sent")} />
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
        <FolderRow
          label="Archives folder"
          folder={folderName(s["copies.archives_folder"], "Archives")}
        />
      </Section>
      <Section title="Drafts and templates">
        <FolderRow label="Drafts folder" folder={folderName(s["copies.drafts_folder"], "Drafts")} />
        <FolderRow
          label="Templates folder"
          folder={folderName(s["copies.templates_folder"], "Templates")}
        />
      </Section>
    </div>
  );
}
// ANCHOR_END: copies_page
