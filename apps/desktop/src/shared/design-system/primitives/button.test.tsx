import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { Button } from "./button";

describe("Button", () => {
  it("is a primary, medium button by default", () => {
    render(<Button>Send</Button>);
    const button = screen.getByRole("button", { name: "Send" });
    expect(button).toHaveAttribute("data-variant", "primary");
    expect(button).toHaveAttribute("data-size", "md");
    expect(button).toHaveClass("bg-primary", "h-8", "focus-visible:ring-focus-ring");
  });

  it("uses the reference look for each variant", () => {
    render(<Button variant="secondary">Auto label</Button>);
    expect(screen.getByRole("button")).toHaveClass(
      "rounded-button",
      "border-border-subtle",
      "shadow-control",
      "text-text-control",
    );
  });

  it("is square when it holds only an icon", () => {
    render(<Button variant="ghost" iconOnly size="sm" aria-label="Archive" />);
    expect(screen.getByRole("button", { name: "Archive" })).toHaveClass("w-7", "px-0");
  });

  it("renders its child with the button look (asChild)", () => {
    render(
      <Button asChild variant="ghost">
        <a href="#x">Open</a>
      </Button>,
    );
    expect(screen.getByRole("link", { name: "Open" })).toHaveAttribute("data-slot", "button");
  });

  it("does not fire when disabled", () => {
    const onClick = vi.fn();
    render(
      <Button disabled onClick={onClick}>
        Save
      </Button>,
    );
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(onClick).not.toHaveBeenCalled();
  });
});
