// design-ref: settings-modal, app-frame | the Core status card (app-status.tsx, shadcn Card restyled in 2.3) under a 14px text-secondary note, in the settings document column (U5 fig:Ml8zBe:1:174)
import { AppStatus } from "@/features/app-status";

// ANCHOR: about_page
/** What this build is: the Rust core's own report about itself. */
export function AboutPage() {
  return (
    <div className="flex flex-col gap-6">
      <p className="text-sm text-text-secondary">
        mrvmail is a desktop email client. Everything it knows lives on this computer.
      </p>
      <AppStatus />
    </div>
  );
}
// ANCHOR_END: about_page
