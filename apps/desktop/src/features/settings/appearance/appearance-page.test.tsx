import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ThemeProvider } from "@/shared/design-system";

import { AppearancePage } from "./appearance-page";

describe("AppearancePage", () => {
  it("shows the current choices and saves a change", () => {
    const onChange = vi.fn();
    render(
      <ThemeProvider
        initial={{ theme: "light", density: "normal", fontScale: "md" }}
        onChange={onChange}
      >
        <AppearancePage />
      </ThemeProvider>,
    );
    const theme = screen.getByRole("group", { name: "Theme" });
    expect(theme.querySelector('[data-state="on"]')).toHaveTextContent("Light");
    fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
    expect(onChange).toHaveBeenLastCalledWith({
      theme: "dark",
      density: "normal",
      fontScale: "md",
    });
    expect(document.documentElement).toHaveAttribute("data-theme", "dark");
    fireEvent.click(screen.getByRole("radio", { name: "Compact" }));
    expect(onChange).toHaveBeenLastCalledWith({
      theme: "dark",
      density: "compact",
      fontScale: "md",
    });
  });
});
