import { act, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it } from "vitest";

import { useVirtualRows } from "./use-virtual-rows";

function Probe() {
  const ref = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualRows(1_000, ref);
  return (
    <div ref={ref} data-testid="list">
      {String(virtualizer.getTotalSize())}
    </div>
  );
}

afterEach(() => {
  document.documentElement.removeAttribute("data-density");
  document.documentElement.style.removeProperty("--row-height");
});

describe("useVirtualRows", () => {
  it("sizes rows from --row-height and follows density changes", async () => {
    document.documentElement.style.setProperty("--row-height", "40px");
    render(<Probe />);
    expect(screen.getByTestId("list")).toHaveTextContent("40000");

    document.documentElement.style.setProperty("--row-height", "32px");
    await act(async () => {
      document.documentElement.setAttribute("data-density", "compact");
      await Promise.resolve();
    });
    expect(screen.getByTestId("list")).toHaveTextContent("32000");
  });
});
