import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { LabelPill } from "./label-pill";
import { contrastRatio, readableTextOn } from "./label-pill.logic";
import { LabelPillPreview } from "./label-pill.preview";

const pillOf = (name: string) => screen.getByText(name).closest('[data-slot="label-pill"]');

describe("readableTextOn", () => {
  it("picks black on light fills and white on dark ones, as Thunderbird does", () => {
    expect(readableTextOn("#ffd400")).toBe("#000000");
    expect(readableTextOn("#1f6f43")).toBe("#ffffff");
    expect(readableTextOn("#808080")).toBe("#ffffff");
  });

  it("measures contrast on the WCAG scale", () => {
    expect(contrastRatio("#000000", "#ffffff")).toBeCloseTo(21, 5);
    expect(contrastRatio("#777777", "#777777")).toBe(1);
  });
});

describe("LabelPill", () => {
  it("uses the gray tag by default, at the row size", () => {
    render(<LabelPill>Ada Lovelace</LabelPill>);
    expect(pillOf("Ada Lovelace")).toHaveAttribute("data-hue", "gray");
    expect(pillOf("Ada Lovelace")).toHaveClass(
      "bg-tag-gray",
      "text-tag-gray-text",
      "text-xs",
      "rounded-xs",
    );
  });

  it("takes a palette hue and the header size", () => {
    render(
      <LabelPill hue="green" size="md">
        Updates
      </LabelPill>,
    );
    expect(pillOf("Updates")).toHaveClass("bg-tag-green", "text-sm");
  });

  it("gives a custom color readable text", () => {
    render(<LabelPill color="#1f6f43">Custom</LabelPill>);
    expect(pillOf("Custom")).toHaveStyle({ backgroundColor: "#1f6f43", color: "#ffffff" });
    expect(pillOf("Custom")).not.toHaveAttribute("data-hue");
  });

  it("ignores a custom color that is not #rrggbb", () => {
    render(<LabelPill color="red; background: url(x)">Odd</LabelPill>);
    expect(pillOf("Odd")).toHaveClass("bg-tag-gray");
    expect(pillOf("Odd")).not.toHaveAttribute("style");
  });

  it("is removable with a focusable button named after the label", () => {
    const onRemove = vi.fn();
    render(<LabelPill onRemove={onRemove}>Travel</LabelPill>);
    const remove = screen.getByRole("button", { name: "Remove Travel" });
    expect(remove).toHaveClass("focus-visible:ring-focus-ring");
    remove.focus();
    expect(remove).toHaveFocus();
    fireEvent.click(remove);
    expect(onRemove).toHaveBeenCalledOnce();
  });

  it("previews every hue, both sizes and removal in both themes", () => {
    render(<LabelPillPreview />);
    expect(screen.getAllByText("Action required")).toHaveLength(4);
    fireEvent.click(screen.getAllByRole("button", { name: "Remove Travel" })[0] as HTMLElement);
    expect(screen.getAllByRole("button", { name: "Remove Travel" })).toHaveLength(1);
  });
});
