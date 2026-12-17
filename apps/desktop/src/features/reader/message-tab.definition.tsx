// design-ref: thread-view | the message tab type: renders reader.tsx in a whole tab; U1 "mail" icon for its tab
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";
import type { MessageRow } from "@/shared/core-client";

import { Reader } from "./reader";

/**
 * A message opened in its own tab. It keeps the row it was opened from, so
 * the tab can show and title itself before the core can load a message by
 * id (Phase 5).
 */
export interface MessageTabState {
  message: MessageRow;
}

const messageRow = z.object({
  id: z.number(),
  thread_id: z.number().nullable(),
  date: z.number(),
  sender: z.string().nullable(),
  sender_name: z.string().nullable(),
  recipients: z.string().nullable(),
  subject: z.string().nullable(),
  snippet: z.string().nullable(),
  flags: z.number(),
  has_attachments: z.boolean(),
});

export const messageTabType: TabTypeDefinition<MessageTabState> = {
  type: "message",
  canClose: () => true,
  title: (state) => state.message.subject ?? "(no subject)",
  icon: "mail",
  render: ({ state }) => <Reader message={state.message} single />,
  persist: (state) => state,
  restore: restoreWith(z.object({ message: messageRow })),
};
