// Run with `node --test eslint-rules/` (part of `pnpm test`).
import { describe, it } from "node:test";
import { RuleTester } from "eslint";
import tseslint from "typescript-eslint";
import rule from "./no-raw-design-values.js";

RuleTester.describe = describe;
RuleTester.it = it;
RuleTester.itOnly = it.only;

const tester = new RuleTester({
  languageOptions: {
    parser: tseslint.parser,
    parserOptions: { ecmaFeatures: { jsx: true } },
  },
});

const error = (fragment) => ({ message: new RegExp(fragment.replace(/[[\]()]/g, "\\$&")) });

tester.run("no-raw-design-values", rule, {
  valid: [
    'const a = <div className="bg-surface-hover p-4 text-text-muted" />;',
    'const a = <div className="w-(--sidebar-width) rounded-lg" />;',
    'const a = <div style={{ color: "var(--text-muted)" }} />;',
    'const href = "#main"; const id = "issue-#12";',
    'const label = "Use #hashtags freely";',
    "const t = `px-2 ${active ? 'bg-surface-selected' : ''}`;",
  ],
  invalid: [
    { code: 'const a = <div className="w-[37px]" />;', errors: [error("w-[37px]")] },
    { code: 'const a = <div className="hover:bg-[#fff]" />;', errors: [error("bg-[#fff]")] },
    { code: 'const a = <div style={{ color: "#22201c" }} />;', errors: [error("#22201c")] },
    { code: 'const c = "rgb(0 0 0 / 0.5)";', errors: [error("rgb(")] },
    { code: 'const c = "hsl(210 50% 40%)";', errors: [error("hsl(")] },
    { code: 'const c = "oklch(0.5 0.1 200)";', errors: [error("oklch(")] },
    { code: 'const a = <div className="[color:red] p-2" />;', errors: [error("[color:red]")] },
    { code: "const t = `p-2 text-[13px]`;", errors: [error("text-[13px]")] },
  ],
});
