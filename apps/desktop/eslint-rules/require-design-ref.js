// Every UI file records where its design came from (07-design-language,
// "Design-first rules" 4; Phase 2.3.4a): a comment in the first 8 lines like
//   // design-ref: inbox-row, label-pill | U1, U19 (fig:Ml8zBe:1:174)
// naming the surfaces it builds, then the usage rows or library ids used.
// eslint.config.js decides which files need it (tests and index.tsx don't).

const MAX_LINE = 8;
// ANCHOR: design_ref_format
const FORMAT = /^\s*design-ref:\s*\S.*\|\s*\S/;
// ANCHOR_END: design_ref_format

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    docs: { description: "Require a `// design-ref: <surfaces> | <references>` line in UI files" },
    schema: [],
  },
  create(context) {
    return {
      Program(node) {
        const comments = context.sourceCode.getAllComments();
        const ref = comments.find((c) => c.type === "Line" && /^\s*design-ref:/.test(c.value));
        if (!ref || ref.loc.start.line > MAX_LINE) {
          context.report({
            node,
            loc: { line: 1, column: 0 },
            message: `Missing "// design-ref: <surfaces> | <usage rows or library ids>" in the first ${MAX_LINE} lines.`,
          });
        } else if (!FORMAT.test(ref.value)) {
          context.report({
            node: ref,
            message: 'design-ref needs both parts: "<surfaces> | <usage rows or library ids>".',
          });
        }
      },
    };
  },
};
