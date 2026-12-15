import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";

import { MessageFlag, type MessageRow, type ViewRow } from "@/shared/core-client";

import { fromRows, MessageRows } from "./message-rows";

function message(id: number, flags = MessageFlag.Read): MessageRow {
  const base = { id, thread_id: id, date: 0, sender: null, sender_name: `Sender ${String(id)}` };
  return {
    ...base,
    recipients: null,
    subject: `Subject ${String(id)}`,
    snippet: null,
    flags,
    has_attachments: false,
  };
}

const rows: ViewRow[] = [1, 2, 3].map((id) => ({ kind: "Message", ...message(id) }));

function Rows() {
  const [selected, setSelected] = useState<number | null>(null);
  return (
    <MessageRows
      {...fromRows(rows)}
      selectedId={selected}
      onSelect={(picked) => {
        setSelected(picked.id);
      }}
      now={0}
    />
  );
}

const option = (id: number) =>
  screen.getByRole("option", { name: new RegExp(`Sender ${String(id)}`) });

describe("MessageRows", () => {
  it("puts the first row in the Tab order until one is selected", () => {
    render(<Rows />);
    expect(option(1)).toHaveAttribute("tabindex", "0");
    fireEvent.click(option(2));
    expect(option(2)).toHaveAttribute("aria-selected", "true");
    expect(option(2)).toHaveAttribute("tabindex", "0");
    expect(option(1)).toHaveAttribute("tabindex", "-1");
  });

  it("moves the selection and focus with Up and Down, stopping at the ends", () => {
    render(<Rows />);
    fireEvent.click(option(1));
    fireEvent.keyDown(option(1), { key: "ArrowDown" });
    expect(option(2)).toHaveAttribute("aria-selected", "true");
    expect(option(2)).toHaveFocus();
    fireEvent.keyDown(option(2), { key: "ArrowDown" });
    fireEvent.keyDown(option(3), { key: "ArrowDown" });
    expect(option(3)).toHaveAttribute("aria-selected", "true");
    fireEvent.keyDown(option(3), { key: "ArrowUp" });
    expect(option(2)).toHaveFocus();
  });
});
