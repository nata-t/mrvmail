import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { registerTabCommands } from "@/features/tabs";

import { ShortcutsPage } from "./shortcuts-page";

registerTabCommands();

describe("ShortcutsPage", () => {
  it("lists the commands with their keys, and nothing can be edited", () => {
    render(<ShortcutsPage />);
    const tabs = screen.getByRole("region", { name: "Tabs" });
    expect(within(tabs).getByText("Close tab").parentElement).toHaveTextContent("Ctrl W");
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  });
});
