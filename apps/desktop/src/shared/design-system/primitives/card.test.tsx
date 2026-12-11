import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./card";

describe("Card", () => {
  it("lays out its slots as the sidebar notice card", () => {
    render(
      <Card>
        <CardHeader>
          <CardTitle>Account</CardTitle>
          <CardDescription>Connected</CardDescription>
        </CardHeader>
        <CardContent>Body</CardContent>
      </Card>,
    );
    const card = screen.getByText("Body").closest('[data-slot="card"]');
    expect(card).toHaveClass("rounded-md", "border-border-subtle", "bg-surface-raised");
    expect(screen.getByText("Account")).toHaveAttribute("data-slot", "card-title");
    expect(screen.getByText("Connected")).toHaveAttribute("data-slot", "card-description");
  });
});
