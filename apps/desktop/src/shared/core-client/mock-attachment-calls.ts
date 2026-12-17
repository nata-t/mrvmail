import type { AttachmentView, MessageRow } from "./bindings";
import { CoreRequestError } from "./core-error";
import type { Transport } from "./transport";

type AttachmentCalls = Pick<
  Transport,
  "attachmentUrl" | "openAttachment" | "saveAttachment" | "saveAllAttachments" | "pickSavePath"
>;

/** What the mock did, for tests: opened attachment IDs and saved paths. */
export interface MockAttachments {
  opened: number[];
  saved: string[];
}

/** The image Vite serves from `public/` as every demo photo. */
export const DEMO_ATTACHMENT_IMAGE = "/demo-attachment.svg";

const CATALOGUE: readonly Omit<AttachmentView, "id">[] = [
  { file_name: "Q4 planning notes.pdf", content_type: "application/pdf", size: 248_312 },
  { file_name: "site-visit.png", content_type: "image/png", size: 1_204_118 },
  {
    file_name: "budget.xlsx",
    content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    size: 18_944,
  },
  { file_name: "setup.sh", content_type: "application/x-sh", size: 912 },
].map((a, i) => ({ ...a, part_id: String(i + 2), content_id: null, is_inline: false }));

/**
 * A demo message's attachments: none unless its row has some, then two
 * from the catalogue, picked by its ID. IDs are `message × 10 + n`.
 */
export function demoAttachments(row: MessageRow): AttachmentView[] {
  if (!row.has_attachments) return [];
  return [0, 1].map((n) => {
    const entry = CATALOGUE[(row.id + n) % CATALOGUE.length] ?? CATALOGUE[0];
    return { ...entry, id: row.id * 10 + n } as AttachmentView;
  });
}

/** Opening and saving demo attachments, recorded in `attachments`. */
export function attachmentCalls(
  pickedPath: string | null,
): AttachmentCalls & { attachments: MockAttachments } {
  const attachments: MockAttachments = { opened: [], saved: [] };
  const nameOf = (id: number) => CATALOGUE[id % 10]?.file_name ?? "attachment";
  return {
    attachments,
    attachmentUrl: () => DEMO_ATTACHMENT_IMAGE,
    openAttachment: (id, confirmed) =>
      Promise.resolve().then(() => {
        if (id <= 0) throw new CoreRequestError({ kind: "InvalidInput", message: "no attachment" });
        const file_name = nameOf(id);
        if (!confirmed && file_name.endsWith(".sh")) {
          return { kind: "needs_confirmation" as const, file_name };
        }
        attachments.opened.push(id);
        return { kind: "opened" as const };
      }),
    saveAttachment: (_id, path) =>
      Promise.resolve().then(() => {
        attachments.saved.push(path);
      }),
    saveAllAttachments: (_messageId, dir) =>
      Promise.resolve().then(() => {
        attachments.saved.push(dir);
        return { dir, files: [] };
      }),
    pickSavePath: ({ defaultName }) =>
      Promise.resolve(pickedPath === null ? null : `${pickedPath}/${defaultName}`),
  };
}
