// design-ref: thread-view | the message tab type: renders reader.tsx (one message or its conversation) in a whole tab; U1 "mail" icon for its tab
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";
import type { MessageRow } from "@/shared/core-client";

import { Reader } from "./reader";

/**
 * A message opened in its own tab (Enter), or its conversation
 * (Ctrl+Shift+O, `cmd_openConversation`). It keeps the row it was opened
 * from, so the tab can title itself before anything loads.
 */
export interface MessageTabState {
  message: MessageRow;
  /** Show the whole conversation, opened at this message. */
  conversation: boolean;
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
  render: ({ state }) => (
    <Reader message={state.message} show={state.conversation ? "conversation" : "message"} />
  ),
  persist: (state) => state,
  // Tabs saved before 5.8.1 have no `conversation`: they showed one message.
  restore: restoreWith(z.object({ message: messageRow, conversation: z.boolean().default(false) })),
};
