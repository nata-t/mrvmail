import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { createMockTransport, demoMessages } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { createCommandRegistry } from "@/shared/keyboard";

import { detailsPanel } from "./details-panel";
import { registerReaderCommands } from "./reader-panel.commands";
import { readerPanels, registerReaderPanel } from "./reader-panels";
import { ReaderSidePanel } from "./reader-side-panel";
import { READER_PANEL } from "./use-panel-setting";

const first = demoMessages()[0];
if (!first) throw new Error("the demo mailbox is empty");
const message = first.row;
const cleanups: (() => void)[] = [];

afterEach(() => {
  cleanups.splice(0).forEach((remove) => {
    remove();
  });
});

function fakePanel() {
  cleanups.push(
    registerReaderPanel({
      id: "fake",
      title: "Fake panel",
      icon: "comment",
      render: ({ message: m, detail }) => (
        <p>
          Panel for {m.id}, detail {detail ? "loaded" : "pending"}
        </p>
      ),
    }),
  );
}

describe("ReaderSidePanel", () => {
  it("has no toolbar while no panel is registered", () => {
    renderWithCore(<ReaderSidePanel message={message}>reader</ReaderSidePanel>);
    expect(screen.queryByRole("toolbar", { name: "Reader panels" })).not.toBeInTheDocument();
    expect(screen.getByText("reader")).toBeInTheDocument();
  });

  it("opens a registered panel beside the reader, for the reader's message, and saves it", async () => {
    fakePanel();
    const transport = createMockTransport();
    renderWithCore(<ReaderSidePanel message={message}>reader</ReaderSidePanel>, transport);
    const button = within(screen.getByRole("toolbar", { name: "Reader panels" })).getByRole(
      "button",
      { name: "Fake panel" },
    );
    fireEvent.click(button);
    const panel = await screen.findByRole("complementary", { name: "Fake panel" });
    await waitFor(() => {
      expect(panel).toHaveTextContent(`Panel for ${String(message.id)}, detail loaded`);
    });
    expect(screen.getByText("reader")).toBeInTheDocument();
    await waitFor(async () => {
      expect(await transport.settingsGet("app", READER_PANEL)).toMatchObject({ open: "fake" });
    });
    fireEvent.click(screen.getByRole("button", { name: "Close Fake panel" }));
    await waitFor(() => {
      expect(screen.queryByRole("complementary")).not.toBeInTheDocument();
    });
  });

  it("hides the open panel's button, since its X closes it", async () => {
    fakePanel();
    renderWithCore(<ReaderSidePanel message={message}>reader</ReaderSidePanel>);
    fireEvent.click(screen.getByRole("button", { name: "Fake panel" }));
    await screen.findByRole("complementary", { name: "Fake panel" });
    expect(screen.queryByRole("button", { name: "Fake panel" })).not.toBeInTheDocument();
    expect(screen.queryByRole("toolbar", { name: "Reader panels" })).not.toBeInTheDocument();
  });

  it("reader.toggleDetails opens and closes Details", async () => {
    cleanups.push(registerReaderPanel(detailsPanel));
    const commands = createCommandRegistry();
    registerReaderCommands(commands);
    renderWithCore(<ReaderSidePanel message={message}>reader</ReaderSidePanel>);
    await waitFor(() => {
      expect(commands.get("reader.toggleDetails")?.isEnabled?.({ contexts: [] })).toBe(true);
    });
    act(() => {
      commands.run("reader.toggleDetails", { contexts: [] });
    });
    expect(await screen.findByRole("complementary", { name: "Details" })).toBeInTheDocument();
    act(() => {
      commands.run("reader.toggleDetails", { contexts: [] });
    });
    await waitFor(() => {
      expect(screen.queryByRole("complementary")).not.toBeInTheDocument();
    });
  });

  it("refuses two panels with one id", () => {
    fakePanel();
    const [fake] = readerPanels();
    if (!fake) throw new Error("no panel registered");
    expect(() => registerReaderPanel({ ...fake, title: "Again" })).toThrow(/fake/);
  });

  it("Details shows the folder, size, Message-ID and parts", async () => {
    cleanups.push(registerReaderPanel(detailsPanel));
    const transport = createMockTransport();
    await transport.settingsSet("app", READER_PANEL, { open: "details", width: 356 });
    renderWithCore(<ReaderSidePanel message={message}>reader</ReaderSidePanel>, transport);
    const panel = await screen.findByRole("complementary", { name: "Details" });
    await waitFor(() => {
      expect(panel).toHaveTextContent(`demo-${String(message.id)}@mrvmail.example`);
    });
    expect(panel).toHaveTextContent(/Folder\s*\w+/);
    expect(panel).toHaveTextContent(/Size\s*\d/);
  });
});
