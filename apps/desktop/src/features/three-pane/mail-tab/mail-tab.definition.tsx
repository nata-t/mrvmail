// design-ref: app-frame | the mail tab type: renders mail-tab.tsx; U1 "inbox" icon for its tab
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";

import type { MailTabState } from "../three-pane.types";
import { MailTab } from "./mail-tab";

/** What a mail tab saves: Thunderbird's `mail3PaneTab.persistTab`, without the message. */
const savedMailTab = z.object({
  folderId: z.number().nullable(),
  folderName: z.string().nullable(),
  sidebarVisible: z.boolean(),
  readerVisible: z.boolean(),
  first: z.boolean(),
});

const restoreSaved = restoreWith(savedMailTab);

// ANCHOR: mail_tab_type
export const mailTabType: TabTypeDefinition<MailTabState> = {
  type: "mail",
  isDefault: true,
  canClose: (state) => !state.first,
  title: (state) => state.folderName ?? "Mail",
  icon: "inbox",
  render: (props) => <MailTab {...props} />,
  persist: (state) => ({ ...state, messageId: null }),
  restore: (raw) => {
    const saved = restoreSaved(raw);
    return saved && { ...saved, messageId: null };
  },
};
// ANCHOR_END: mail_tab_type
