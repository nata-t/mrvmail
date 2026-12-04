import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { KbdHint } from "./kbd-hint";
import { formatShortcut } from "./kbd-hint.logic";

describe("formatShortcut", () => {
  it("writes chords as the palette does, per platform", () => {
    expect(formatShortcut("mod+a", "other")).toBe("Ctrl A");
    expect(formatShortcut("mod+a", "mac")).toBe("⌘ A");
    expect(formatShortcut("mod+shift+p", "other")).toBe("Ctrl Shift P");
  });

  it("writes sequences with 'then'", () => {
    expect(formatShortcut("g t", "other")).toBe("G then T");
    expect(formatShortcut("  g   h ", "mac")).toBe("G then H");
  });

  it("spells keys out for screen readers", () => {
    expect(formatShortcut("mod+a", "mac", true)).toBe("Control A");
    expect(formatShortcut("esc", "other", true)).toBe("Escape");
  });
});

describe("KbdHint", () => {
  it("renders a faint kbd element with a spoken label", () => {
    render(<KbdHint shortcut="g t" platform="other" />);
    const hint = screen.getByText("G then T");
    expect(hint.tagName).toBe("KBD");
    expect(hint).toHaveClass("text-xs", "text-text-faint");
    expect(hint).toHaveAttribute("aria-label", "G then T");
  });

  it("uses the platform's modifier names", () => {
    render(<KbdHint shortcut="mod+k" platform="mac" />);
    expect(screen.getByText("⌘ K")).toHaveAttribute("aria-label", "Control K");
  });
});
