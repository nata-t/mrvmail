import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport, demoMessages } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { ReaderWindow } from "./reader-window";

describe("ReaderWindow", () => {
  it("shows the one message, with its subject and body", async () => {
    const row = demoMessages()[3]?.row;
    renderWithCore(<ReaderWindow messageId={row?.id ?? 0} />);
    expect(
      await screen.findByRole("heading", { level: 1, name: row?.subject ?? "" }),
    ).toBeInTheDocument();
    expect(screen.getByTitle("Message body")).toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Messages" })).not.toBeInTheDocument();
  });

  it("says so when the message can't be found", async () => {
    renderWithCore(<ReaderWindow messageId={999_999} />, createMockTransport());
    expect(await screen.findByText("This message can't be opened")).toBeInTheDocument();
  });
});
