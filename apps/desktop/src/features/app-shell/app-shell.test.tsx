import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { AppShell } from "./app-shell";

describe("AppShell", () => {
  it("puts the tab bar in the title-bar strip and the tabs below it", () => {
    render(
      <AppShell tabBar={<nav aria-label="Tabs">tab strip</nav>}>
        <p>mail tab</p>
      </AppShell>,
    );
    const strip = screen.getByRole("banner");
    expect(strip).toContainElement(screen.getByRole("navigation", { name: "Tabs" }));
    expect(screen.getByRole("main")).toHaveTextContent("mail tab");
    expect(strip.compareDocumentPosition(screen.getByRole("main"))).toBe(
      Node.DOCUMENT_POSITION_FOLLOWING,
    );
  });

  it("renders without a tab bar", () => {
    render(<AppShell>content</AppShell>);
    expect(screen.getByRole("banner")).toBeEmptyDOMElement();
    expect(screen.getByRole("main")).toHaveTextContent("content");
  });
});
