import { describe, expect, it } from "vitest";

import { detailFields } from "./detail-fields.logic";
import { headerFromRow } from "./header-from-row.logic";

const base = headerFromRow({
  id: 1,
  thread_id: null,
  date: 0,
  sender: "Ana <ana@x.example>",
  sender_name: "Ana",
  recipients: "me@x.example",
  subject: "s",
  snippet: null,
  flags: 0,
  has_attachments: false,
});

describe("detailFields", () => {
  it("lists only the fields the message has, in Thunderbird's order", () => {
    const fields = detailFields(
      { ...base, list_id: "Team <team.x>", references: ["a@x"] },
      "Dec 1",
    );
    expect(fields.map((f) => f.label)).toEqual(["From", "To", "Date", "List", "References"]);
    expect(fields.at(-1)).toEqual({ label: "References", kind: "text", lines: ["<a@x>"] });
  });

  it("adds the hidden group when the core filled it", () => {
    const all = {
      ...base,
      all_headers: true,
      message_id: "m@x",
      user_agent: "Mailer",
      organization: "Org",
      in_reply_to: ["p@x"],
    };
    const labels = detailFields(all, "Dec 1").map((f) => f.label);
    expect(labels.slice(-4)).toEqual(["In reply to", "Message-ID", "User agent", "Organization"]);
  });
});
