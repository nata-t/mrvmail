import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { Sidebar, type SidebarSectionData } from "./sidebar";

const sections: SidebarSectionData[] = [
  { id: "account:1", title: "Work", content: <p>Work folders</p> },
  { id: "account:2", title: "Personal", content: <p>Personal folders</p> },
];

describe("Sidebar", () => {
  it("shows one open section per account", async () => {
    renderWithCore(<Sidebar sections={sections} />);
    expect(await screen.findByRole("button", { name: "Work" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    expect(screen.getByRole("button", { name: "Personal" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    expect(screen.getByText("Work folders")).toBeVisible();
  });

  it("keeps a collapsed section collapsed after a restart", async () => {
    const transport = createMockTransport();
    const first = renderWithCore(<Sidebar sections={sections} />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "Work" }));
    await waitFor(() => {
      expect(screen.getByText("Work folders")).not.toBeVisible();
    });
    expect(await transport.settingsGet("app", "ui.sidebar")).toEqual({ collapsed: ["account:1"] });
    first.unmount();

    renderWithCore(<Sidebar sections={sections} />, transport);
    expect(await screen.findByRole("button", { name: "Work" })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    expect(screen.getByText("Work folders")).not.toBeVisible();
    expect(screen.getByText("Personal folders")).toBeVisible();
  });

  it("opens a collapsed section again", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.sidebar", { collapsed: ["account:2"] });
    renderWithCore(<Sidebar sections={sections} />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "Personal" }));
    await waitFor(() => {
      expect(screen.getByText("Personal folders")).toBeVisible();
    });
  });
});
