// The frame's quote folding (crates/mrv-core/src/content/frame_quotes.js),
// run in jsdom on what each mail program writes under a reply.
import { readFileSync } from "node:fs";
import path from "node:path";

import { describe, expect, it } from "vitest";

const SCRIPT = readFileSync(
  path.resolve(import.meta.dirname, "../../../../crates/mrv-core/src/content/frame_quotes.js"),
  "utf8",
);

function fold(html: string) {
  document.body.innerHTML = html;
  // Runs the script's text, as the frame does; it is a crate asset, not a module.
  // eslint-disable-next-line @typescript-eslint/no-implied-eval, @typescript-eslint/no-unsafe-call
  new Function(SCRIPT)();
  return [...document.querySelectorAll<HTMLButtonElement>(".mrv-quote-stub")];
}

const field = (stub: HTMLElement | undefined, name: string) =>
  stub?.querySelector(`.mrv-quote-${name}`)?.textContent ?? "";

/** What a reader sees: the text left visible. */
function visibleText(): string {
  const copy = document.body.cloneNode(true) as HTMLElement;
  copy.querySelectorAll(".mrv-folded, .mrv-folded-attribution, .mrv-quote-stub").forEach((n) => {
    n.remove();
  });
  // Blocks read as separate words, as on screen.
  copy.querySelectorAll("p, div, blockquote, li").forEach((n) => {
    n.append(" ");
  });
  return copy.textContent.replace(/\s+/g, " ").trim();
}

describe("quote folding", () => {
  it("Thunderbird: folds the cited reply under its 'wrote:' line", () => {
    const [stub, ...rest] = fold(`
      <p>Sounds good, see you then.</p>
      <div class="moz-cite-prefix">On 2026-10-15 17:56, Kumlachew Gashaw wrote:<br></div>
      <blockquote type="cite"><p>Dear Lidiya, kindly download the patch.</p></blockquote>`);
    expect(rest).toEqual([]);
    expect(field(stub, "who")).toBe("Kumlachew Gashaw");
    expect(field(stub, "when")).not.toBe("");
    expect(field(stub, "text")).toBe("Dear Lidiya, kindly download the patch.");
    expect(visibleText()).toBe("Sounds good, see you then.");
  });

  it("Gmail: reads the name and date from the attribution line", () => {
    const [stub] = fold(`
      <div dir="ltr">Thanks!</div><br>
      <div class="gmail_quote"><div class="gmail_attr">On Mon, Jul 20, 2026 at 9:18 AM Lidiya Terefe &lt;lidiya@bank.example&gt; wrote:<br></div>
      <blockquote class="gmail_quote">Thank you for your clarification.</blockquote></div>`);
    expect(field(stub, "who")).toBe("Lidiya Terefe");
    expect(field(stub, "avatar")).toBe("LT");
    expect(visibleText()).toBe("Thanks!");
  });

  it("Outlook: wraps each From/Sent block, nested, and counts the earlier ones", () => {
    const stubs = fold(`
      <div class="WordSection1"><p>Dear Kumlachew, we are ready.</p><p>Regards, Lidiya</p>
      <div style="border-top:solid #E1E1E1 1.0pt"><p><b>From:</b> Kumlachew G. [mailto:k@moti.example]<br><b>Sent:</b> Thursday, October 15, 2026 9:12 AM<br><b>To:</b> Lidiya<br><b>Subject:</b> Re: TMS</p></div>
      <p>Dear Lidiya, the patch is ready.</p>
      <hr><p><b>From:</b> Lidiya Terefe<br><b>Sent:</b> Monday, July 20, 2026 9:18 AM<br><b>To:</b> Kumlachew<br><b>Subject:</b> RE: TMS</p>
      <p>Please share the path.</p></div>`);
    expect(stubs).toHaveLength(2);
    expect(field(stubs[0], "who")).toBe("Kumlachew G.");
    expect(field(stubs[0], "more")).toBe("+1 earlier");
    expect(field(stubs[0], "text")).toBe("Dear Lidiya, the patch is ready.");
    expect(field(stubs[1], "who")).toBe("Lidiya Terefe");
    expect(field(stubs[1], "more")).toBe("");
    expect(visibleText()).toBe("Dear Kumlachew, we are ready. Regards, Lidiya");
  });

  it("opens one layer at a time", () => {
    const stubs = fold(`
      <p>New</p><div class="moz-cite-prefix">On 1 Jan 2026 10:00, Ana wrote:</div>
      <blockquote type="cite"><p>Middle</p><div class="moz-cite-prefix">On 1 Jan 2026 09:00, Ben wrote:</div>
      <blockquote type="cite"><p>Oldest</p></blockquote></blockquote>`);
    const [outer, inner] = stubs;
    expect(field(outer, "more")).toBe("+1 earlier");
    outer?.click();
    expect(outer?.getAttribute("aria-expanded")).toBe("true");
    expect(visibleText()).toBe("New Middle");
    inner?.click();
    expect(visibleText()).toBe("New Middle Oldest");
    outer?.click();
    expect(visibleText()).toBe("New");
  });

  it("plain text: folds the '>' quote and hides only the 'wrote:' line", () => {
    const [stub] = fold(
      `<div class="mrv-plain">Fine by me.\nOn Tue, 3 Mar 2026 14:02, Abush wrote:\n<blockquote type="cite">Can we move it?</blockquote></div>`,
    );
    expect(field(stub, "who")).toBe("Abush");
    expect(visibleText()).toBe("Fine by me.");
  });

  it("keeps an inline reply open: new text after the quote", () => {
    const stubs = fold(`
      <blockquote type="cite">Can you send the file?</blockquote><p>Attached.</p>
      <blockquote type="cite">And the logs?</blockquote><p>Tomorrow.</p>`);
    expect(stubs).toEqual([]);
    expect(visibleText()).toContain("Can you send the file?");
    expect(visibleText()).toContain("Attached.");
  });

  it("ignores the frame's own script after the message", () => {
    const stubs = fold(`
      <p>Yes.</p><blockquote type="cite">Ready?</blockquote><script>/* the frame script */</script>`);
    expect(stubs).toHaveLength(1);
  });

  it("keeps a signature after the quote from counting as new text", () => {
    const stubs = fold(`
      <p>Yes.</p><blockquote type="cite">Ready?</blockquote><div class="moz-signature">-- Ana</div>`);
    expect(stubs).toHaveLength(1);
  });

  it("leaves forwards open", () => {
    const stubs = fold(`
      <p>FYI, see below.</p>
      <div><p><b>From:</b> Bank Security<br><b>Sent:</b> Monday, July 20, 2026<br><b>To:</b> All<br><b>Subject:</b> FW: Patch window</p>
      <p>The window is Saturday night.</p></div>`);
    expect(stubs).toEqual([]);
    expect(visibleText()).toContain("The window is Saturday night.");
  });
});
