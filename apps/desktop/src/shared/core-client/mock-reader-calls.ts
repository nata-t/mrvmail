import type {
  CoreEventPayload,
  MessageDetail,
  MessageRow,
  RemoteScope,
  RemoteSummary,
  ThreadDetail,
} from "./bindings";
import { CoreRequestError } from "./core-error";
import type { DemoMailSource } from "./demo/demo-mail-source";
import { parseAddressList as addresses } from "./email-address";
import { demoAttachments } from "./mock-attachment-calls";
import type { Transport } from "./transport";

/** The page Vite serves from `public/` in place of `mrv://` bodies. */
export const DEMO_BODY_PAGE = "/demo-message.html";

type ReaderCalls = Pick<
  Transport,
  | "getMessage"
  | "getThread"
  | "messageBodyUrl"
  | "allowRemoteContent"
  | "listRemotePermissions"
  | "removeRemotePermission"
>;

/** Demo newsletters carry blocked remote content, so the banner shows. */
const DEMO_HOSTS = ["cdn.tidepool.example", "track.tidepool.example"];

function remoteSummary(row: MessageRow, allowed: boolean): RemoteSummary {
  const sender = addresses(row.sender)[0]?.address ?? null;
  const newsletter = /newsletter/i.test(row.subject ?? "");
  return {
    blocked: newsletter && !allowed,
    count: newsletter ? 12 : 0,
    hosts: newsletter ? DEMO_HOSTS : [],
    sender,
    domain: sender?.split("@")[1] ?? null,
  };
}

/** A demo message's detail: its header from the row, an HTML body. */
export function demoDetail(
  row: MessageRow,
  allowed = false,
  folders: string[] = [],
): MessageDetail {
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
    attachments: demoAttachments(row),
    part_outline: [],
    remote: remoteSummary(row, allowed),
    info: {
      body: "full",
      folders,
      // About the size of the demo body page, plus headers.
      size: 4_096 + (row.id % 7) * 512,
      message_id: `demo-${String(row.id)}@mrvmail.example`,
    },
  };
}

/** "Show once" and the stored permissions, in memory. */
function remoteState() {
  const shownOnce = new Set<number>();
  const permissions = new Map<string, number>();
  return {
    allowed(row: MessageRow): boolean {
      const { sender, domain } = demoDetail(row).remote;
      return (
        shownOnce.has(row.id) ||
        permissions.has(sender ?? "") ||
        permissions.has(`@${domain ?? ""}`)
      );
    },
    allow(row: MessageRow, scope: RemoteScope): void {
      const { sender, domain } = demoDetail(row).remote;
      if (scope === "once") shownOnce.add(row.id);
      else if (scope === "sender" && sender) permissions.set(sender, Date.now());
      else if (scope === "domain" && domain) permissions.set(`@${domain}`, Date.now());
    },
    list: () =>
      [...permissions]
        .sort()
        .map(([pattern, created_at]) => ({ pattern, allowed: true, created_at })),
    remove: (pattern: string) => permissions.delete(pattern),
  };
}

/** A demo conversation, named after its first message that isn't a reply. */
function demoThread(mail: DemoMailSource, id: number): ThreadDetail {
  const messages = mail.thread(id);
  const oldest = messages[0];
  if (!oldest) {
    throw new CoreRequestError({ kind: "InvalidInput", message: `no thread ${String(id)}` });
  }
  const root = messages.find((m) => !/^re:/i.test(m.subject ?? "")) ?? oldest;
  return { thread_id: id, subject: root.subject, messages };
}

/** The reader's calls, answered by the demo mailbox, with remote-content state in memory. */
export function readerCalls(
  mail: DemoMailSource,
  emit: (event: CoreEventPayload) => void,
): ReaderCalls {
  const remote = remoteState();
  const find = (id: number) => {
    const row = mail.message(id);
    if (!row)
      throw new CoreRequestError({ kind: "InvalidInput", message: `no message ${String(id)}` });
    return row;
  };
  return {
    getMessage: (id) =>
      Promise.resolve().then(() => {
        const row = find(id);
        return demoDetail(row, remote.allowed(row), mail.folderNames(id));
      }),
    getThread: (id) => Promise.resolve().then(() => demoThread(mail, id)),
    messageBodyUrl: (id, options) => {
      const query = new URLSearchParams({ id: String(id), theme: options.theme });
      if (options.version !== undefined) query.set("v", String(options.version));
      return `${DEMO_BODY_PAGE}?${query.toString()}`;
    },
    allowRemoteContent: (id, scope) =>
      Promise.resolve().then(() => {
        remote.allow(find(id), scope);
        emit({ kind: "RemoteContentChanged", message_ids: scope === "once" ? [id] : [] });
      }),
    listRemotePermissions: () => Promise.resolve(remote.list()),
    removeRemotePermission: (pattern) =>
      Promise.resolve().then(() => {
        const removed = remote.remove(pattern);
        if (removed) emit({ kind: "RemoteContentChanged", message_ids: [] });
        return removed;
      }),
  };
}
