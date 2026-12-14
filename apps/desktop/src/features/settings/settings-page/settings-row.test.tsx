import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { SettingsRow } from "./settings-row";

describe("SettingsRow", () => {
  it("labels its group and its control, with the description", () => {
    render(
      <SettingsRow
        label="Density"
        description="How much space rows take."
        control={(labelId) => (
          <button type="button" aria-labelledby={labelId}>
            Normal
          </button>
        )}
      />,
    );
    const group = screen.getByRole("group", { name: "Density" });
    expect(group).toHaveAccessibleDescription("How much space rows take.");
    expect(screen.getByRole("button", { name: "Density" })).toHaveTextContent("Normal");
  });

  it("works without a description", () => {
    render(<SettingsRow label="Theme" control={() => <span>control</span>} />);
    expect(screen.getByRole("group", { name: "Theme" })).not.toHaveAttribute("aria-describedby");
  });
});
