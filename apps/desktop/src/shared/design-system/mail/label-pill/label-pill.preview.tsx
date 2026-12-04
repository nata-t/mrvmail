// design-ref: label-pill, inbox-row, message-header | label-pill.tsx variants: every tag hue, both sizes, removable, custom colors
import { useState } from "react";

import { tagHues } from "../../tokens/tokens.tags";
import { ThemePair } from "../theme-pair";
import { LabelPill } from "./label-pill";

const demoNames: Record<(typeof tagHues)[number], string> = {
  gray: "Ada Lovelace",
  brown: "Invoices",
  orange: "Travel",
  yellow: "Support",
  green: "Updates",
  blue: "Action required",
  pink: "Networking",
  red: "Urgent",
};

function RemovableRow() {
  const [labels, setLabels] = useState(["Receipts", "Travel"]);
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {labels.map((name) => (
        <LabelPill
          key={name}
          hue={name === "Travel" ? "orange" : "brown"}
          onRemove={() => {
            setLabels((current) => current.filter((label) => label !== name));
          }}
        >
          {name}
        </LabelPill>
      ))}
    </div>
  );
}

export function LabelPillPreview() {
  return (
    <ThemePair>
      {(["sm", "md"] as const).map((size) => (
        <div key={size} className="flex flex-wrap items-center gap-1.5">
          {tagHues.map((hue) => (
            <LabelPill key={hue} hue={hue} size={size}>
              {demoNames[hue]}
            </LabelPill>
          ))}
        </div>
      ))}
      <RemovableRow />
      <div className="flex flex-wrap items-center gap-1.5">
        <LabelPill color="#ffd400">Custom light</LabelPill>
        <LabelPill color="#1f6f43">Custom dark</LabelPill>
      </div>
    </ThemePair>
  );
}
