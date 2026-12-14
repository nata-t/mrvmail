import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { AboutPage } from "./about-page";

describe("AboutPage", () => {
  it("shows what the core reports about itself", async () => {
    renderWithCore(<AboutPage />);
    expect(screen.getByText("Core status")).toBeInTheDocument();
    expect(await screen.findByText("0.1.0-mock")).toBeInTheDocument();
  });
});
