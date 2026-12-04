import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { MotionSection } from "./motion-section";

describe("MotionSection", () => {
  it("shows a dot for each duration and easing", () => {
    render(<MotionSection />);
    const dots = [...document.querySelectorAll("[data-motion]")].map((d) =>
      d.getAttribute("data-motion"),
    );
    expect(dots).toHaveLength(6);
    expect(dots).toContain("--duration-slow --ease-out");
  });
});
