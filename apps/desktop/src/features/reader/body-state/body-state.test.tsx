import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { BodyLoading } from "./body-loading";
import { BodyUnavailable } from "./body-unavailable";

describe("BodyLoading", () => {
  it("announces a download while the body is still on the server", () => {
    renderWithCore(<BodyLoading downloading />);
    expect(screen.getByRole("status", { name: "Downloading the message" })).toBeInTheDocument();
  });

  it("announces a plain load for a stored body", () => {
    renderWithCore(<BodyLoading />);
    expect(screen.getByRole("status", { name: "Loading the message" })).toBeInTheDocument();
  });
});

describe("BodyUnavailable", () => {
  it("says the message isn't downloaded and retries on request", () => {
    const onRetry = vi.fn();
    renderWithCore(<BodyUnavailable onRetry={onRetry} />);
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("This message isn't downloaded yet");
    expect(alert).toHaveTextContent("Connect to read it.");
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("tells a refused fetch from being offline", () => {
    renderWithCore(<BodyUnavailable onRetry={() => {}} failed />);
    expect(screen.getByRole("alert")).toHaveTextContent("couldn't be downloaded");
  });
});
