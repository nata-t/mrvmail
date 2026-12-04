import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Tabs, TabsContent, TabsList, TabsTrigger } from "./tabs";

describe("Tabs", () => {
  it("moves and activates with the arrow keys, like a segmented control", async () => {
    render(
      <Tabs defaultValue="general">
        <TabsList aria-label="Sections">
          <TabsTrigger value="general">General</TabsTrigger>
          <TabsTrigger value="accounts">Accounts</TabsTrigger>
        </TabsList>
        <TabsContent value="general">General settings</TabsContent>
        <TabsContent value="accounts">Account settings</TabsContent>
      </Tabs>,
    );
    const general = screen.getByRole("tab", { name: "General" });
    expect(general).toHaveClass(
      "data-[state=active]:bg-surface-selected-nav",
      "focus-visible:ring-focus-ring",
    );
    general.focus();
    fireEvent.keyDown(general, { key: "ArrowRight" });
    const accounts = screen.getByRole("tab", { name: "Accounts" });
    await waitFor(() => {
      expect(accounts).toHaveFocus();
    });
    fireEvent.mouseDown(accounts);
    expect(screen.getByRole("tabpanel")).toHaveTextContent("Account settings");
  });
});
