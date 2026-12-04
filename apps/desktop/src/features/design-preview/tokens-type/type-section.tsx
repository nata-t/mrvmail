// design-ref: inbox-row, sidebar-item, thread-view, composer-full | typography.css (sizes measured in 2.2.4, Figma weights and tracking)
import { useRef } from "react";

import { PreviewEntry, PreviewRow } from "../primitives/preview-grid";
import { useComputed } from "../token-value/use-token-value";
import { TypeSpecimen } from "./type-specimen";

const sizes = [
  { name: "xs", className: "text-xs" },
  { name: "sm", className: "text-sm" },
  { name: "base", className: "text-base" },
  { name: "lg", className: "text-lg" },
  { name: "xl", className: "text-xl" },
  { name: "2xl", className: "text-2xl" },
] as const;

const weights = [
  { name: "regular", className: "font-regular" },
  { name: "medium", className: "font-medium" },
  { name: "label", className: "font-label" },
  { name: "label-strong", className: "font-label-strong" },
  { name: "semibold", className: "font-semibold" },
  { name: "bold", className: "font-bold" },
] as const;

const readMetrics = (style: CSSStyleDeclaration) => `${style.fontSize} / ${style.lineHeight}`;

function SizeRow({ name, className }: { name: string; className: string }) {
  const ref = useRef<HTMLParagraphElement>(null);
  const metrics = useComputed(ref, readMetrics);
  return (
    <PreviewRow label={`--text-${name}`}>
      <p ref={ref} data-type-size={name} className={`${className} text-text-primary`}>
        Your March invoice is ready
      </p>
      <span className="text-xs text-text-muted">{metrics}</span>
    </PreviewRow>
  );
}

export function TypeSection() {
  return (
    <div className="flex flex-col gap-14">
      <PreviewEntry title="Type scale">
        {sizes.map((size) => (
          <SizeRow key={size.name} {...size} />
        ))}
      </PreviewEntry>
      <PreviewEntry title="Weights and families">
        <PreviewRow label="weights">
          {weights.map((weight) => (
            <span key={weight.name} className={`${weight.className} text-sm text-text-primary`}>
              {weight.name}
            </span>
          ))}
        </PreviewRow>
        <PreviewRow label="tracking">
          <span className="text-sm tracking-label text-text-primary">label: Inbox, Drafts</span>
          <span className="text-xl tracking-tight text-text-primary">tight: M</span>
        </PreviewRow>
        <PreviewRow label="mono">
          <code className="font-mono text-sm text-text-primary">
            Message-ID: &lt;a1@b.example&gt;
          </code>
        </PreviewRow>
      </PreviewEntry>
      <PreviewEntry title="Specimen: Figma Page 2 side panel">
        <TypeSpecimen />
      </PreviewEntry>
    </div>
  );
}
