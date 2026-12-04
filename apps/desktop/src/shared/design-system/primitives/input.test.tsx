import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Input } from "./input";
import { Label } from "./label";

describe("Input", () => {
  it("is labelled, 32 tall, and shows the focus ring", () => {
    render(
      <>
        <Label htmlFor="e">Email</Label>
        <Input id="e" placeholder="Enter your email" />
      </>,
    );
    const input = screen.getByRole("textbox", { name: "Email" });
    expect(input).toHaveClass(
      "h-8",
      "rounded-sm",
      "focus-visible:ring-2",
      "focus-visible:ring-focus-ring",
    );
  });

  it("marks an invalid value with the danger border", () => {
    render(<Input aria-label="Email" aria-invalid />);
    expect(screen.getByRole("textbox", { name: "Email" })).toHaveClass(
      "aria-invalid:border-danger",
    );
  });

  it("takes focus from the keyboard", () => {
    render(<Input aria-label="Email" />);
    const input = screen.getByRole("textbox", { name: "Email" });
    input.focus();
    expect(input).toHaveFocus();
  });
});
