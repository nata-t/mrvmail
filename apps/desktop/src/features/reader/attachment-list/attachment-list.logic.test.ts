import { describe, expect, it } from "vitest";

import type { AttachmentView } from "@/shared/core-client";

import {
  hasThumbnail,
  iconFor,
  listedAttachments,
  listSummary,
  sizeLabel,
} from "./attachment-list.logic";

function attachment(overrides: Partial<AttachmentView> = {}): AttachmentView {
  return {
    id: 1,
    part_id: "2",
    file_name: "report.pdf",
    content_type: "application/pdf",
    size: 1024,
    content_id: null,
    is_inline: false,
    ...overrides,
  };
}

describe("listedAttachments", () => {
  it("leaves out images the body shows", () => {
    const inline = attachment({ id: 2, is_inline: true });
    expect(listedAttachments([attachment(), inline]).map((a) => a.id)).toEqual([1]);
  });
});

describe("listSummary", () => {
  it("counts and adds up the known sizes", () => {
    expect(listSummary([attachment()])).toBe("1 attachment · 1 KB");
    expect(listSummary([attachment(), attachment({ size: 1_257_267 })])).toBe(
      "2 attachments · 1.2 MB",
    );
    expect(listSummary([attachment(), attachment({ size: null })])).toBe("2 attachments · 1 KB");
    expect(listSummary([attachment({ size: null })])).toBe("1 attachment");
  });
});

describe("sizeLabel", () => {
  it("shows bytes under 1 KB and nothing when unknown", () => {
    expect(sizeLabel(attachment({ size: 912 }))).toBe("912 bytes");
    expect(sizeLabel(attachment({ size: null }))).toBe("");
  });
});

describe("hasThumbnail", () => {
  it("is for raster images only", () => {
    expect(hasThumbnail(attachment({ content_type: "image/PNG" }))).toBe(true);
    expect(hasThumbnail(attachment({ content_type: "image/svg+xml" }))).toBe(false);
    expect(hasThumbnail(attachment())).toBe(false);
  });
});

describe("iconFor", () => {
  it.each([
    ["application/pdf", "file-text"],
    ["text/plain", "file-text"],
    ["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "spreadsheet"],
    ["text/csv", "spreadsheet"],
    ["application/zip", "archive"],
    ["video/mp4", "video"],
    ["audio/ogg", "audio"],
    ["application/x-sh", "code"],
    ["text/calendar", "calendar"],
    ["text/vcard", "contact-card"],
    ["message/rfc822", "mail"],
    ["application/octet-stream", "file"],
  ])("%s → %s", (type, icon) => {
    expect(iconFor(attachment({ content_type: type }))).toBe(icon);
  });
});
