import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Avatar, AvatarFallback } from "./avatar";

describe("Avatar", () => {
  it("shows initials in a 24px circle by default", () => {
    render(
      <Avatar>
        <AvatarFallback>AP</AvatarFallback>
      </Avatar>,
    );
    const avatar = screen.getByText("AP").closest('[data-slot="avatar"]');
    expect(avatar).toHaveClass("size-6", "rounded-full", "bg-pill-neutral");
    expect(avatar).toHaveAttribute("data-shape", "circle");
  });

  it("is a rounded square for page items, in each size", () => {
    render(
      <Avatar shape="square" size="lg">
        <AvatarFallback>R</AvatarFallback>
      </Avatar>,
    );
    const avatar = screen.getByText("R").closest('[data-slot="avatar"]');
    expect(avatar).toHaveClass("size-8", "rounded-sm");
  });
});
