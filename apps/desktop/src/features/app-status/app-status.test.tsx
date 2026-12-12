import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport, CoreRequestError } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AppStatus } from "./app-status";
import { coreInfoFixture } from "./app-status.fixtures";

describe("AppStatus", () => {
  it("shows the four values from the transport", async () => {
    renderWithCore(<AppStatus />, createMockTransport({ coreInfo: coreInfoFixture }));
    expect(await screen.findByText("0.1.0")).toBeInTheDocument();
    expect(screen.getByText("/home/test/.local/share/app.mrvmail.desktop")).toBeInTheDocument();
    expect(screen.getByText("1")).toBeInTheDocument();
    expect(screen.getByText("1.2 MB")).toBeInTheDocument();
  });

  it("says so when the core fails", async () => {
    const failing = {
      ...createMockTransport(),
      coreInfo: () =>
        Promise.reject(new CoreRequestError({ kind: "Internal", message: "disk full" })),
    };
    renderWithCore(<AppStatus />, failing);
    expect(await screen.findByRole("alert")).toHaveTextContent("disk full");
  });
});
