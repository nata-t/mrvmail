import type { AttachmentView } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";
import { formatBytes } from "@/shared/format";

/** The attachments the list shows: everything but images the body shows inline. */
export function listedAttachments(all: readonly AttachmentView[]): AttachmentView[] {
  return all.filter((a) => !a.is_inline);
}

// ANCHOR: list_summary
/**
 * "2 attachments · 1.4 MB", as Thunderbird's attachment bar counts them.
 * Unknown sizes add nothing; with none known, the size is left out.
 */
export function listSummary(list: readonly AttachmentView[]): string {
  const count = list.length === 1 ? "1 attachment" : `${String(list.length)} attachments`;
  const sizes = list.flatMap((a) => (a.size === null ? [] : [a.size]));
  if (sizes.length === 0) return count;
  return `${count} · ${formatBytes(sizes.reduce((sum, size) => sum + size, 0))}`;
}
// ANCHOR_END: list_summary

/** The size under a chip's name, or nothing when it isn't known. */
export function sizeLabel(attachment: AttachmentView): string {
  return attachment.size === null ? "" : formatBytes(attachment.size);
}

/** Raster images the chip shows as a thumbnail (never SVG, which is a document). */
const THUMBNAIL_TYPES = new Set([
  "image/png",
  "image/jpeg",
  "image/gif",
  "image/webp",
  "image/avif",
  "image/bmp",
]);

export function hasThumbnail(attachment: AttachmentView): boolean {
  return THUMBNAIL_TYPES.has(attachment.content_type.toLowerCase());
}

/** [pattern on the MIME type, icon], first match wins. */
const ICON_RULES: readonly (readonly [RegExp, IconName])[] = [
  [/^message\/rfc822$/, "mail"],
  [/^text\/calendar$/, "calendar"],
  [/^text\/(x-)?vcard$/, "contact-card"],
  [/spreadsheet|excel|^text\/csv$/, "spreadsheet"],
  [/zip|tar|7z|rar|compressed/, "archive"],
  [/^video\//, "video"],
  [/^audio\//, "audio"],
  [/json|javascript|xml|x-sh$|x-python|x-shellscript/, "code"],
  [/pdf|^text\/|word|opendocument\.text|rtf|presentation|powerpoint/, "file-text"],
];

/** The icon for an attachment's type; plain `file` when nothing matches. */
export function iconFor(attachment: AttachmentView): IconName {
  const type = attachment.content_type.toLowerCase();
  return ICON_RULES.find(([pattern]) => pattern.test(type))?.[1] ?? "file";
}
