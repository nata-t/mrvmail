import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ToggleGroup, ToggleGroupItem } from "./toggle-group";

describe("ToggleGroup", () => {
  it("is a single-choice group that moves with the arrow keys", async () => {
    render(
      <ToggleGroup type="single" defaultValue="list" aria-label="Layout">
        <ToggleGroupItem value="list">List</ToggleGroupItem>
        <ToggleGroupItem value="split">Split</ToggleGroupItem>
      </ToggleGroup>,
    );
    expect(screen.getByRole("radiogroup", { name: "Layout" })).toBeInTheDocument();
    const list = screen.getByRole("radio", { name: "List" });
    expect(list).toBeChecked();
    list.focus();
    fireEvent.keyDown(list, { key: "ArrowRight" });
    const split = screen.getByRole("radio", { name: "Split" });
    await waitFor(() => {
      expect(split).toHaveFocus();
    });
    fireEvent.click(split);
    expect(split).toBeChecked();
  });
});
