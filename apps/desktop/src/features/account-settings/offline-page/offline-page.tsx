// design-ref: settings-row, settings-modal | am-offline.xhtml's "Disk Space" group as a U5 fig:Ml8zBe:1:174 document section (16px semibold title over settings-row.tsx rows); U10 fig:SMhKvO:2:26722 Contact Sales (figma-export/contact-sales-page.png: a small label, the select beside it, a muted helper line); switch.tsx and select.tsx primitives
import type { ReactNode } from "react";

import type { AccountDetails } from "@/shared/core-client";

import { SelectRow, SwitchRow } from "../setting-controls/setting-controls";
import { useAccountSetting } from "../use-account-edits";
import { ageOptions, sizeOptions } from "./offline-page.logic";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">{title}</h2>
      <div>{children}</div>
    </section>
  );
}

// ANCHOR: offline_page
/**
 * Synchronization & Storage (`am-offline.xhtml`): whether message bodies
 * download for offline use while the app is idle, and the age and size
 * limits, saved as they change. Both limits default to none (decision 0028).
 */
export function OfflinePage({ account }: { account: AccountDetails }) {
  const save = useAccountSetting(account.id);
  const s = account.settings;
  return (
    <div className="flex flex-col gap-6">
      <Section title="Offline use">
        <SwitchRow
          label="Keep messages for this account on this computer"
          description="Bodies download in the background while mrvmail is idle, so they open without a connection."
          checked={s["sync.prefetch_enabled"]}
          onChange={(on) => {
            save("sync.prefetch_enabled", on);
          }}
        />
      </Section>
      <Section title="Disk space">
        <SelectRow
          label="Don't download messages older than"
          value={String(s["sync.prefetch_max_age_days"])}
          options={ageOptions(s["sync.prefetch_max_age_days"])}
          onChange={(days) => {
            save("sync.prefetch_max_age_days", Number(days));
          }}
        />
        <SelectRow
          label="Don't download messages larger than"
          description="Larger messages still open on demand; only their first part is kept."
          value={String(s["sync.prefetch_max_message_kb"])}
          options={sizeOptions(s["sync.prefetch_max_message_kb"])}
          onChange={(kib) => {
            save("sync.prefetch_max_message_kb", Number(kib));
          }}
        />
      </Section>
    </div>
  );
}
// ANCHOR_END: offline_page
