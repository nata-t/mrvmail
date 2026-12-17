import type { MessageDetail, MessageRow } from "./bindings";
import { CoreRequestError } from "./core-error";
import type { DemoMailSource } from "./demo/demo-mail-source";
import { parseAddressList as addresses } from "./email-address";
import type { Transport } from "./transport";

/** The page Vite serves from `public/` in place of `mrv://` bodies. */
export const DEMO_BODY_PAGE = "/demo-message.html";

type ReaderCalls = Pick<Transport, "getMessage" | "messageBodyUrl">;

/** A demo message's detail: its header from the row, an HTML body. */
export function demoDetail(row: MessageRow): MessageDetail {
  return {
    id: row.id,
    header: {
      subject: row.subject,
      from: addresses(row.sender).map((a) => ({ ...a, name: a.name ?? row.sender_name })),
      to: addresses(row.recipients),
      cc: [],
      bcc: [],
      reply_to: [],
      newsgroups: [],
      followup_to: [],
      references: [],
      content_base: null,
      tags: [],
      list_id: null,
      date: row.date,
      all_headers: false,
      sender: [],
      in_reply_to: [],
      message_id: null,
      user_agent: null,
      organization: null,
    },
    body: { kind: "html", part_id: "" },
    attachments: [],
    part_outline: [],
  };
}

/** The reader's calls, answered by the demo mailbox. */
export function readerCalls(mail: DemoMailSource): ReaderCalls {
  return {
    getMessage: (id) =>
      Promise.resolve().then(() => {
        const row = mail.message(id);
        if (!row)
          throw new CoreRequestError({ kind: "InvalidInput", message: `no message ${String(id)}` });
        return demoDetail(row);
      }),
    messageBodyUrl: (id, options) => {
      const query = new URLSearchParams({ id: String(id), theme: options.theme });
      if (options.version !== undefined) query.set("v", String(options.version));
      return `${DEMO_BODY_PAGE}?${query.toString()}`;
    },
  };
}
