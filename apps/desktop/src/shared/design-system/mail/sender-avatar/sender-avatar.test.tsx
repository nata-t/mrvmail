import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { tagHues } from "../../tokens/tokens.tags";
import { SenderAvatar } from "./sender-avatar";
import { hueFor, initialsFor } from "./sender-avatar.logic";
import { demoSenders, SenderAvatarPreview } from "./sender-avatar.preview";

describe("hueFor", () => {
  it("always gives the same address the same color, whatever the case or spacing", () => {
    expect(hueFor("Ada@Example.com ")).toBe(hueFor("ada@example.com"));
    for (let i = 0; i < 5; i++) {
      expect(hueFor("ada@example.com")).toBe("orange");
    }
  });

  it("spreads addresses over every hue", () => {
    const counts = new Map<string, number>();
    for (let i = 0; i < 800; i++) {
      const hue = hueFor(`user${String(i)}@example.com`);
      counts.set(hue, (counts.get(hue) ?? 0) + 1);
    }
    expect([...counts.keys()].sort()).toEqual([...tagHues].sort());
    for (const count of counts.values()) {
      expect(count).toBeGreaterThan(60);
    }
  });
});

describe("initialsFor", () => {
  it("takes the first and last words of the name", () => {
    expect(initialsFor("Margaret Heafield Hamilton", "m@example.com")).toBe("MH");
    expect(initialsFor("ada lovelace", "a@example.com", 1)).toBe("A");
  });

  it("falls back to the address, skipping punctuation and emoji", () => {
    expect(initialsFor(undefined, "noreply@example.com")).toBe("N");
    expect(initialsFor("🚀 Launch Team", "x@example.com")).toBe("LT");
    expect(initialsFor("", "<bob@example.com>")).toBe("B");
  });
});

describe("SenderAvatar", () => {
  it("fills the circle from the tag palette, at each size", () => {
    render(<SenderAvatar email="ada@example.com" name="Ada Lovelace" size="md" />);
    const avatar = screen.getByText("AL").closest('[data-slot="sender-avatar"]');
    expect(avatar).toHaveAttribute("data-hue", "orange");
    expect(avatar).toHaveClass("bg-tag-orange", "text-tag-orange-text", "size-6", "rounded-full");
    expect(avatar).not.toHaveClass("bg-pill-neutral");
  });

  it("shows one initial at the xs size", () => {
    render(<SenderAvatar email="ada@example.com" name="Ada Lovelace" size="xs" />);
    expect(screen.getByText("A")).toBeInTheDocument();
  });

  it("shows the initials while a picture has not loaded", () => {
    render(<SenderAvatar email="ada@example.com" name="Ada Lovelace" src="/ada.png" />);
    expect(screen.getByText("AL")).toBeInTheDocument();
  });

  it("previews one sender per hue in both themes", () => {
    expect(new Set(demoSenders.map((s) => hueFor(s.email))).size).toBe(tagHues.length);
    render(<SenderAvatarPreview />);
    for (const theme of ["light", "dark"]) {
      expect(screen.getByRole("group", { name: `${theme} theme` })).toHaveAttribute(
        "data-theme",
        theme,
      );
    }
  });
});
