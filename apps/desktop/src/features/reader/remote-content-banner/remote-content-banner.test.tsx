import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import type { RemoteSummary } from "@/shared/core-client";

import { RemoteContentBanner } from "./remote-content-banner";

const blocked: RemoteSummary = {
  blocked: true,
  count: 12,
  hosts: ["cdn.news.example", "track.news.example"],
  sender: "news@news.example",
  domain: "news.example",
};

describe("RemoteContentBanner", () => {
  it("says how much is blocked", () => {
    render(<RemoteContentBanner remote={blocked} onAllow={vi.fn()} />);
    expect(screen.getByRole("status", { name: "Remote content blocked" })).toHaveTextContent(
      /Remote content blocked\s*12 items/,
    );
  });

  it("shows nothing when nothing is blocked", () => {
    const { container } = render(
      <RemoteContentBanner remote={{ ...blocked, blocked: false }} onAllow={vi.fn()} />,
    );
    expect(container).toBeEmptyDOMElement();
  });

  it("allows once, or always for the sender or the domain", () => {
    const onAllow = vi.fn();
    render(<RemoteContentBanner remote={blocked} onAllow={onAllow} />);
    fireEvent.click(screen.getByRole("button", { name: "Show once" }));
    expect(onAllow).toHaveBeenLastCalledWith("once");

    const openMenu = () => {
      const trigger = screen.getByRole("button", { name: "More remote content choices" });
      fireEvent.pointerDown(trigger, { button: 0, ctrlKey: false });
    };
    openMenu();
    expect(screen.getByRole("menuitem", { name: "cdn.news.example" })).toHaveAttribute(
      "data-disabled",
    );
    fireEvent.click(screen.getByRole("menuitem", { name: "Always for news@news.example" }));
    expect(onAllow).toHaveBeenLastCalledWith("sender");
    openMenu();
    fireEvent.click(screen.getByRole("menuitem", { name: "Always for @news.example" }));
    expect(onAllow).toHaveBeenLastCalledWith("domain");
  });
});
