import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ScrollArea } from "./scroll-area";

describe("ScrollArea", () => {
  it("wraps its content in a viewport with a focus ring", () => {
    render(
      <ScrollArea className="h-20">
        <p>Long list</p>
      </ScrollArea>,
    );
    const viewport = screen.getByText("Long list").closest('[data-slot="scroll-area-viewport"]');
    expect(viewport).toHaveClass("focus-visible:ring-focus-ring");
    expect(viewport?.closest('[data-slot="scroll-area"]')).toHaveClass("overflow-hidden");
  });
});
