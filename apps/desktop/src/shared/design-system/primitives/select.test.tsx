import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./select";

function renderSelect() {
  render(
    <Select defaultValue="day">
      <SelectTrigger aria-label="Group by">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="day">Day</SelectItem>
        <SelectItem value="week">Week</SelectItem>
      </SelectContent>
    </Select>,
  );
  return screen.getByRole("combobox", { name: "Group by" });
}

describe("Select", () => {
  it("opens from the keyboard and picks an item", () => {
    const trigger = renderSelect();
    fireEvent.keyDown(trigger, { key: "Enter" });
    expect(screen.getByRole("option", { name: "Week" })).toHaveAttribute(
      "data-slot",
      "select-item",
    );
    fireEvent.click(screen.getByRole("option", { name: "Week" }));
    expect(trigger).toHaveTextContent("Week");
  });

  it("closes with Escape", async () => {
    const trigger = renderSelect();
    fireEvent.keyDown(trigger, { key: "Enter" });
    fireEvent.keyDown(screen.getByRole("listbox"), { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    });
  });
});
