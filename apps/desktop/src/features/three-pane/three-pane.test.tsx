import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ThreePane, type ThreePaneProps } from "./three-pane";
import type { PaneLayout } from "./three-pane.types";

const split: PaneLayout = { mode: "split-vertical", sidebarVisible: true, readerVisible: true };

function renderPanes(props: Partial<ThreePaneProps> = {}) {
  return render(
    <ThreePane
      layout={split}
      sidebar={<nav>folders</nav>}
      list={<p>messages</p>}
      reader={<article>message</article>}
      {...props}
    />,
  );
}

describe("ThreePane", () => {
  it("shows sidebar, list and reader with a divider between each", () => {
    renderPanes();
    expect(screen.getByText("folders")).toBeInTheDocument();
    expect(screen.getByText("messages")).toBeInTheDocument();
    expect(screen.getByText("message")).toBeInTheDocument();
    expect(screen.getByRole("separator", { name: "Resize the sidebar" })).toBeInTheDocument();
    expect(screen.getByRole("separator", { name: "Resize the message list" })).toBeInTheDocument();
  });

  it("drops a hidden pane and its divider", () => {
    renderPanes({ layout: { ...split, sidebarVisible: false, readerVisible: false } });
    expect(screen.queryByText("folders")).not.toBeInTheDocument();
    expect(screen.queryByText("message")).not.toBeInTheDocument();
    expect(screen.queryByRole("separator")).not.toBeInTheDocument();
  });

  it("offers a way back from the reader in full view", () => {
    const onBackToList = vi.fn();
    renderPanes({ layout: { ...split, mode: "full" }, focus: "reader", onBackToList });
    expect(screen.queryByText("messages")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Back to list" }));
    expect(onBackToList).toHaveBeenCalledOnce();
  });
});
