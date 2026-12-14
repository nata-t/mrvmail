import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { MailWorkspace } from "./mail-workspace";

function renderWorkspace() {
  return renderWithCore(
    <MailWorkspace list={(folder) => <h1>{folder?.name ?? "no folder"}</h1>} reader={null} />,
  );
}

describe("MailWorkspace", () => {
  it("opens on the first account's Inbox", async () => {
    renderWorkspace();
    expect(await screen.findByRole("heading", { name: "Inbox" })).toBeInTheDocument();
    const work = screen.getByRole("tree", { name: "Work folders" });
    expect(work.querySelector('[aria-selected="true"]')).toHaveTextContent(/^Inbox/);
  });

  it("shows the folder picked in the sidebar", async () => {
    renderWorkspace();
    fireEvent.click(await screen.findByRole("treeitem", { name: /^Archives/ }));
    expect(await screen.findByRole("heading", { name: "Archives" })).toBeInTheDocument();
    expect(screen.getByRole("treeitem", { name: /^Archives/ })).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });
});
