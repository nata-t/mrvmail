import type { EmailAddress, MessageDetail, MessageRow } from "./bindings";
import { CoreRequestError } from "./core-error";
import type { DemoMailSource } from "./demo/demo-mail-source";
import type { Transport } from "./transport";

/** The page Vite serves from `public/` in place of `mrv://` bodies. */
export const DEMO_BODY_PAGE = "/demo-message.html";

type ReaderCalls = Pick<Transport, "getMessage" | "messageBodyUrl">;

/** `"Ana Lee <ana@x>"` as an address; a bare address has no name. */
function address(text: string): EmailAddress {
  const match = /^(.*)<([^>]+)>\s*$/.exec(text);
  if (!match) return { name: null, address: text.trim() };
  const name = (match[1] ?? "").trim().replace(/^"|"$/g, "");
  return { name: name || null, address: (match[2] ?? "").trim() };
}

function addresses(list: string | null): EmailAddress[] {
  return list ? list.split(",").filter(Boolean).map(address) : [];
}

/** A demo message's detail: its header from the row, an HTML body. */
export function demoDetail(row: MessageRow): MessageDetail {
  return {
    id: row.id,
    header: {
      subject: row.subject,
      from: addresses(row.sender),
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
