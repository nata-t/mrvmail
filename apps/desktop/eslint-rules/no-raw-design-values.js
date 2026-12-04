// Feature code uses design tokens only (plan/foundations/07-design-language.md,
// "Rules"; Phase 2.3.4). Flags raw colors and Tailwind arbitrary values in
// string literals and template text, which covers className strings and
// style values alike. Tokens stay reachable: `w-(--sidebar-width)` and
// `var(--surface-hover)` are fine.

// ANCHOR: patterns
const PATTERNS = [
  {
    // #fff, #ffffff, #ffffff80, standing alone (not part of a word or a URL path).
    regex: /(^|[\s:(,'"=])#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})(?![\w-])/i,
    message: "Raw hex color {{value}}: use a color token (bg-surface-hover, var(--text-muted), …).",
  },
  {
    regex: /\b(?:rgba?|hsla?|oklch|oklab|lab|lch|hwb)\(/i,
    message: "Raw color function {{value}}: use a color token.",
  },
  {
    // w-[37px], bg-[#fff], text-[13px], hover:p-[3px]
    regex: /[\w:-]*[\w)]-\[[^\]\s]+\]/,
    message:
      "Tailwind arbitrary value {{value}}: use a scale utility or a token, e.g. w-(--sidebar-width).",
  },
  {
    // [color:red], [--x:3px]
    regex: /(^|\s|:)\[[\w-]+:[^\]\s]+\]/,
    message: "Tailwind arbitrary property {{value}}: use a token utility.",
  },
];
// ANCHOR_END: patterns

function check(context, node, text) {
  for (const { regex, message } of PATTERNS) {
    const match = regex.exec(text);
    if (match) {
      const value = match[0].trim();
      context.report({ node, message: message.replace("{{value}}", JSON.stringify(value)) });
      return;
    }
  }
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    docs: { description: "Disallow raw colors and Tailwind arbitrary values in feature code" },
    schema: [],
  },
  create(context) {
    return {
      Literal(node) {
        if (typeof node.value === "string") check(context, node, node.value);
      },
      TemplateElement(node) {
        check(context, node, node.value.cooked ?? node.value.raw);
      },
    };
  },
};
