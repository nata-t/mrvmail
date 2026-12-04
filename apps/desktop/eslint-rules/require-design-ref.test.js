// Run with `node --test eslint-rules/` (part of `pnpm test`).
import { describe, it } from "node:test";
import { RuleTester } from "eslint";
import tseslint from "typescript-eslint";
import rule from "./require-design-ref.js";

RuleTester.describe = describe;
RuleTester.it = it;
RuleTester.itOnly = it.only;

const tester = new RuleTester({
  languageOptions: { parser: tseslint.parser, parserOptions: { ecmaFeatures: { jsx: true } } },
});

const body = "\nexport function Row() {\n  return <div />;\n}\n";

tester.run("require-design-ref", rule, {
  valid: [
    `// design-ref: inbox-row | U1, U19${body}`,
    `// design-ref: * | U1 (Components / Notion Icons, fig:b8rhGY:14363:11)${body}`,
    `import { x } from "y";\n\n\n\n\n// design-ref: sidebar | U4${body}`,
  ],
  invalid: [
    { code: body, errors: [{ message: /Missing "\/\/ design-ref/ }] },
    {
      code: `\n\n\n\n\n\n\n\n// design-ref: sidebar | U4${body}`,
      errors: [{ message: /first 8 lines/ }],
    },
    { code: `// design-ref: sidebar${body}`, errors: [{ message: /needs both parts/ }] },
    { code: `/* design-ref: sidebar | U4 */${body}`, errors: [{ message: /Missing/ }] },
  ],
});
