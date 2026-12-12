import { fireEvent, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { cycleLayoutMode, toggleReader, toggleSidebar } from "./pane-actions";
import { ThreePane } from "./three-pane";
import { defaultPaneLayout } from "./three-pane.logic";

describe("pane actions", () => {
  it("toggle one pane and leave the rest", () => {
    expect(toggleReader(defaultPaneLayout)).toEqual({ ...defaultPaneLayout, readerVisible: false });
    expect(toggleSidebar(defaultPaneLayout)).toEqual({
      ...defaultPaneLayout,
      sidebarVisible: false,
    });
    expect(toggleReader(toggleReader(defaultPaneLayout))).toEqual(defaultPaneLayout);
  });

  it("cycle split view, reader below and full view", () => {
    const modes = [defaultPaneLayout];
    for (let i = 0; i < 3; i += 1) modes.push(cycleLayoutMode(modes.at(-1) ?? defaultPaneLayout));
    expect(modes.map((layout) => layout.mode)).toEqual([
      "split-vertical",
      "split-horizontal",
      "full",
      "split-vertical",
    ]);
  });
});

function MailTab() {
  const [layout, setLayout] = useState(defaultPaneLayout);
  return (
    <>
      <button
        type="button"
        onClick={() => {
          setLayout(toggleReader);
        }}
      >
        Toggle reader
      </button>
      <ThreePane
        layout={layout}
        sidebar="folders"
        list="messages"
        reader={<article>message</article>}
      />
    </>
  );
}

describe("toggleReader in a mail tab", () => {
  it("hides the reader and brings it back", async () => {
    renderWithCore(<MailTab />);
    expect(await screen.findByRole("article")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Toggle reader" }));
    expect(screen.queryByRole("article")).not.toBeInTheDocument();
    expect(
      screen.queryByRole("separator", { name: "Resize the message list" }),
    ).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Toggle reader" }));
    expect(await screen.findByRole("article")).toBeInTheDocument();
  });
});
