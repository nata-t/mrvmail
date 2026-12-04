import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Popover, PopoverContent, PopoverTrigger } from "./popover";

describe("Popover", () => {
  it("opens from its trigger, floats on the popover layer and closes with Escape", async () => {
    render(
      <Popover>
        <PopoverTrigger>Snooze</PopoverTrigger>
        <PopoverContent>
          <button type="button">Tomorrow</button>
        </PopoverContent>
      </Popover>,
    );
    const trigger = screen.getByRole("button", { name: "Snooze" });
    fireEvent.click(trigger);
    const panel = screen.getByRole("dialog");
    expect(panel).toHaveClass("z-(--z-popover)", "shadow-popover", "rounded-md");
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Tomorrow" })).toHaveFocus();
    });
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
    expect(trigger).toHaveFocus();
  });
});
