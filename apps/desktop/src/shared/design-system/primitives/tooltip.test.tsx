import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Tooltip, TooltipContent, TooltipTrigger } from "./tooltip";

function renderTooltip(shortcut?: string) {
  render(
    <Tooltip>
      <TooltipTrigger>Archive</TooltipTrigger>
      <TooltipContent shortcut={shortcut}>Archive</TooltipContent>
    </Tooltip>,
  );
  return screen.getByRole("button", { name: "Archive" });
}

describe("Tooltip", () => {
  it("opens on keyboard focus, dark in both themes, with the shortcut hint", async () => {
    fireEvent.focus(renderTooltip("E"));
    const tip = await screen.findByRole("tooltip");
    expect(tip).toHaveTextContent("Archive");
    const content = document.querySelector('[data-slot="tooltip-content"]');
    expect(content).toHaveClass("bg-surface-inverse", "text-text-on-inverse");
    expect(document.querySelector('[data-slot="tooltip-shortcut"]')).toHaveTextContent("E");
  });

  it("leaves the hint out when there is none, and closes with Escape", async () => {
    const trigger = renderTooltip();
    fireEvent.focus(trigger);
    await screen.findByRole("tooltip");
    expect(document.querySelector('[data-slot="tooltip-shortcut"]')).toBeNull();
    fireEvent.keyDown(trigger, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
    });
  });
});
