import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Checkbox } from "./checkbox";
import { Label } from "./label";

describe("Label", () => {
  it("names its control and toggles it when clicked", () => {
    render(
      <>
        <Checkbox id="snippets" />
        <Label htmlFor="snippets">Show snippets</Label>
      </>,
    );
    const box = screen.getByRole("checkbox", { name: "Show snippets" });
    fireEvent.click(screen.getByText("Show snippets"));
    expect(box).toBeChecked();
  });
});
