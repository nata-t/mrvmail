import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "./resizable";

describe("Resizable", () => {
  it("splits panes with a focusable 1px separator", () => {
    render(
      <ResizablePanelGroup orientation="horizontal">
        <ResizablePanel>List</ResizablePanel>
        <ResizableHandle />
        <ResizablePanel>Reader</ResizablePanel>
      </ResizablePanelGroup>,
    );
    const handle = screen.getByRole("separator");
    expect(handle).toHaveAttribute("tabindex", "0");
    expect(handle).toHaveClass("w-px", "bg-border-subtle", "focus-visible:bg-primary");
    handle.focus();
    expect(handle).toHaveFocus();
  });
});
