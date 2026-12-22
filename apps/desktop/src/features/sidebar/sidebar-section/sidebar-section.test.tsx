import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { SidebarSection } from "./sidebar-section";

const longAddress = "natnael.tadele@motiengineering.com";

describe("SidebarSection", () => {
  it("truncates a long title so the chevron keeps its place, and shows it in full on hover", () => {
    render(
      <SidebarSection title={longAddress} collapsed={false} onToggle={() => {}}>
        <p>folders</p>
      </SidebarSection>,
    );
    const header = screen.getByRole("button", { name: longAddress });
    expect(header).toHaveAttribute("title", longAddress);
    expect(header).toHaveClass("max-w-full", "min-w-0");
    expect(screen.getByText(longAddress)).toHaveClass("min-w-0", "truncate");
    expect(header.lastElementChild).not.toBe(screen.getByText(longAddress));
  });

  it("toggles and hides its rows when collapsed", () => {
    const onToggle = vi.fn();
    render(
      <SidebarSection title="Work" collapsed onToggle={onToggle}>
        <p>folders</p>
      </SidebarSection>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Work" }));
    expect(onToggle).toHaveBeenCalledOnce();
    expect(screen.getByRole("button", { name: "Work" })).toHaveAttribute("aria-expanded", "false");
    expect(screen.getByText("folders")).not.toBeVisible();
  });
});
