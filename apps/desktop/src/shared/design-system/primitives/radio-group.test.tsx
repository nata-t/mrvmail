import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { RadioGroup, RadioGroupItem } from "./radio-group";

describe("RadioGroup", () => {
  it("moves through radio items with the arrow keys", async () => {
    render(
      <RadioGroup defaultValue="a" aria-label="Pane">
        <RadioGroupItem value="a" aria-label="A" />
        <RadioGroupItem value="b" aria-label="B" />
      </RadioGroup>,
    );
    const a = screen.getByRole("radio", { name: "A" });
    expect(a).toHaveClass("focus-visible:ring-focus-ring");
    a.focus();
    fireEvent.keyDown(a, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("radio", { name: "B" })).toHaveFocus();
    });
  });
});
