import { useQuery } from "@tanstack/react-query";
import { screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { createMockTransport } from "../mock-transport";
import { settingsKeys } from "../settings/settings.queries";
import { useTransport } from "../transport-context";
import { registerInvalidation } from "./invalidation-registry";

function Theme() {
  const transport = useTransport();
  const { data } = useQuery({
    queryKey: settingsKeys.value("app", "ui.theme"),
    queryFn: () => transport.settingsGet("app", "ui.theme"),
  });
  return <p>{data === undefined ? "loading" : JSON.stringify(data)}</p>;
}

describe("core events invalidate queries", () => {
  it("refetches a setting when SettingChanged names it", async () => {
    const transport = createMockTransport();
    const get = vi.spyOn(transport, "settingsGet");
    renderWithCore(<Theme />, transport);
    expect(await screen.findByText("null")).toBeInTheDocument();

    await transport.settingsSet("app", "ui.theme", "dark");
    expect(await screen.findByText('"dark"')).toBeInTheDocument();
    expect(get).toHaveBeenCalledTimes(2);
  });

  it("leaves other settings alone", async () => {
    const transport = createMockTransport();
    const get = vi.spyOn(transport, "settingsGet");
    renderWithCore(<Theme />, transport);
    await screen.findByText("null");
    transport.emit({ kind: "SettingChanged", scope: "app", key: "ui.tabs" });
    transport.emit({ kind: "SettingChanged", scope: "account:1", key: "ui.theme" });
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(get).toHaveBeenCalledTimes(1);
  });

  it("runs a feature's rule for its event kind until it is removed", async () => {
    const rule = vi.fn();
    const remove = registerInvalidation("MessagesChanged", rule);
    const transport = createMockTransport();
    renderWithCore(<Theme />, transport);
    await screen.findByText("null");
    transport.emit({ kind: "MessagesChanged", view_ids: [4] });
    await waitFor(() => {
      expect(rule).toHaveBeenCalledWith(
        { kind: "MessagesChanged", view_ids: [4] },
        expect.anything(),
      );
    });
    remove();
    transport.emit({ kind: "MessagesChanged", view_ids: [5] });
    expect(rule).toHaveBeenCalledTimes(1);
  });
});
