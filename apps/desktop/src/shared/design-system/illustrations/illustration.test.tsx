import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Illustration, illustrationPath } from "./illustration";
import { illustrationUses, type IllustrationMoment } from "./illustration-uses";

const files = import.meta.glob<string>("./svg/*/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});
const moments = Object.keys(illustrationUses) as IllustrationMoment[];

describe("Illustration", () => {
  it("loads the drawing for its moment", async () => {
    const { container } = render(<Illustration name="inbox-zero" label="Inbox zero" />);
    expect(screen.getByRole("img", { name: "Inbox zero" })).toBeInTheDocument();
    await waitFor(() => {
      expect(container.querySelector("svg")).not.toBeNull();
    });
  });

  it("is decorative without a label and sizes from tokens", () => {
    const { container } = render(<Illustration name="sync-error" size="sm" />);
    const box = container.firstElementChild;
    expect(box).toHaveAttribute("aria-hidden", "true");
    expect(box?.getAttribute("style")).toContain("var(--illustration-sm)");
  });
});

describe("illustration uses", () => {
  it("covers every moment the plan lists", () => {
    const planned = [
      "inbox-zero",
      "no-search-results",
      "offline",
      "sync-error",
      "send-success",
      "scheduled",
      "first-run",
      "no-contacts",
      "empty-calendar",
      "ai-thinking",
    ];
    expect(moments).toEqual(expect.arrayContaining(planned));
  });

  it("points every moment at an exported file in both styles, colored by tokens", () => {
    for (const moment of moments) {
      for (const style of ["regular", "duotone"] as const) {
        const svg = files[illustrationPath(moment, style)];
        expect(svg, `${moment} ${style}`).toBeDefined();
        expect(svg).toContain("var(--illustration-ink)");
        expect(svg).not.toMatch(/"(black|white|#A0A0A0)"/);
      }
    }
  });
});
