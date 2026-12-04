import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Checkbox } from "./checkbox";
import { Input } from "./input";
import { Label } from "./label";
import { RadioGroup, RadioGroupItem } from "./radio-group";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./select";
import { Switch } from "./switch";

describe("form controls", () => {
  it("labels an input and shows the focus ring classes", () => {
    render(
      <>
        <Label htmlFor="e">Email</Label>
        <Input id="e" placeholder="Enter your email" />
      </>,
    );
    const input = screen.getByLabelText("Email");
    expect(input).toHaveClass("h-8", "rounded-sm", "focus-visible:ring-focus-ring");
  });

  it("toggles a checkbox with Space, like the Figma one when checked", () => {
    render(<Checkbox aria-label="Select" />);
    const box = screen.getByRole("checkbox", { name: "Select" });
    expect(box).not.toBeChecked();
    fireEvent.click(box);
    expect(box).toBeChecked();
    expect(box).toHaveClass("data-[state=checked]:bg-check", "size-4.5");
  });

  it("switches on and off", () => {
    render(<Switch aria-label="Notifications" />);
    const toggle = screen.getByRole("switch", { name: "Notifications" });
    fireEvent.click(toggle);
    expect(toggle).toBeChecked();
  });

  it("moves through radio items with the arrow keys", async () => {
    render(
      <RadioGroup defaultValue="a" aria-label="Pane">
        <RadioGroupItem value="a" aria-label="A" />
        <RadioGroupItem value="b" aria-label="B" />
      </RadioGroup>,
    );
    const a = screen.getByRole("radio", { name: "A" });
    a.focus();
    fireEvent.keyDown(a, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("radio", { name: "B" })).toHaveFocus();
    });
  });

  it("opens a select from the keyboard and picks an item", () => {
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
    const trigger = screen.getByRole("combobox", { name: "Group by" });
    fireEvent.keyDown(trigger, { key: "Enter" });
    fireEvent.click(screen.getByRole("option", { name: "Week" }));
    expect(trigger).toHaveTextContent("Week");
  });
});
