import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Providers } from "@/app/providers";
import { createMockTransport, CoreRequestError } from "@/shared/core-client";

import { AppStatus } from "./app-status";
import { coreInfoFixture } from "./app-status.fixtures";

describe("AppStatus", () => {
  it("shows the four values from the transport", async () => {
    render(
      <Providers transport={createMockTransport({ coreInfo: coreInfoFixture })}>
        <AppStatus />
      </Providers>,
    );
    expect(await screen.findByText("0.1.0")).toBeInTheDocument();
    expect(screen.getByText("/home/test/.local/share/app.mrvmail.desktop")).toBeInTheDocument();
    expect(screen.getByText("1")).toBeInTheDocument();
    expect(screen.getByText("1.2 MB")).toBeInTheDocument();
  });

  it("says so when the core fails", async () => {
    const failing = {
      coreInfo: () => Promise.reject(new CoreRequestError({ kind: "Core", message: "disk full" })),
    };
    render(
      <Providers transport={failing}>
        <AppStatus />
      </Providers>,
    );
    expect(await screen.findByRole("alert")).toHaveTextContent("disk full");
  });
});
