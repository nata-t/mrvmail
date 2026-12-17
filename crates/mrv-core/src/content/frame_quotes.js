// Quoted history (5.9): each earlier message quoted under a reply folds into
// a stub (who, when, its first words, how many more are stacked inside) that
// opens one layer at a time. Forwards and inline replies stay open.
(() => {
  const body = document.body;
  const QUOTE = 'blockquote[type="cite"], blockquote.gmail_quote, blockquote.mrv-quote';
  // No word boundaries: `<br>` leaves "LidiyaSubject:" in textContent.
  const HEADER = /^\s*From:[\s\S]{1,600}?(?:Sent|Date):[\s\S]{1,900}?Subject:/i;
  const ORIGINAL = /-{3,}\s*Original Message\s*-{3,}/i;
  const FORWARD = /Forwarded message|-{3,}\s*Forwarded|Subject:\s*(?:FW|Fwd)\s*:/i;
  const SIGNATURE = ".moz-signature, .gmail_signature, .mrv-sig";
  const LABEL = "(?:From|Sent|Date|To|Cc|Subject):";
  const text = (node) => (node?.textContent ?? "").replace(/\s+/g, " ").trim();
  const isQuote = (el) => el.matches?.(QUOTE);
  const boundary = (el) => el === body || isQuote(el);

  // Outlook marks a quote with a From/Sent/Subject block, not a blockquote:
  // wrap the block and everything after it into one, innermost last.
  const isHeader = (el) => {
    const t = el.textContent ?? "";
    return t.length < 2500 && HEADER.test(t);
  };
  const outlookHeaders = () =>
    [...body.querySelectorAll("p, div, span, font")].filter(
      (el) => isHeader(el) && ![...el.children].some(isHeader) && !el.closest(".mrv-quote-head"),
    );
  const wrapFrom = (header) => {
    let start = header;
    while (!boundary(start.parentElement) && !hasTextBefore(start)) start = start.parentElement;
    const parent = start.parentElement;
    const before = start.previousElementSibling;
    if (before && (before.tagName === "HR" || ORIGINAL.test(text(before)))) start = before;
    const quote = document.createElement("blockquote");
    quote.className = "mrv-quote";
    header.classList.add("mrv-quote-head");
    parent.insertBefore(quote, start);
    while (quote.nextSibling) quote.append(quote.nextSibling);
  };
  const hasTextBefore = (el) => {
    for (let n = el.previousSibling; n; n = n.previousSibling) if (text(n)) return true;
    return false;
  };
  for (let header = outlookHeaders()[0]; header; header = outlookHeaders()[0]) wrapFrom(header);

  // Who and when: the "On …, Name wrote:" line before a quote, or the
  // From/Sent block inside an Outlook one.
  const attributionOf = (quote) => {
    let before = quote.previousSibling;
    while (before && !text(before)) before = before.previousSibling;
    if (!before || !/(wrote|schrieb|a écrit)\s*:?\s*$/i.test(text(before))) return null;
    if (before.nodeType === Node.ELEMENT_NODE) return before;
    // Plain text: only the last line of the text node is the "wrote:" line.
    const raw = before.textContent;
    const cut = raw.trimEnd().lastIndexOf("\n");
    const line = cut >= 0 ? before.splitText(cut + 1) : before;
    const span = document.createElement("span");
    line.replaceWith(span);
    span.append(line);
    return span;
  };
  const field = (all, name) =>
    new RegExp(`${name}:\\s*([\\s\\S]*?)\\s*(?=${LABEL}|$)`, "i").exec(all)?.[1] ?? "";
  const fromLine = (line) => {
    const clean = line.replace(/\[mailto:[^\]]*\]|<[^>]*>|"/g, "").trim();
    return clean || line;
  };
  const describe = (quote, attribution) => {
    const head = [...quote.querySelectorAll(".mrv-quote-head")].find(
      (h) => h.parentElement.closest(QUOTE) === quote,
    );
    if (head) {
      // "[mailto:…]" and "<…>" would end the From field at their "to:".
      const t = text(head).replace(/\[mailto:[^\]]*\]|<[^>]*>/gi, " ");
      const when = field(t, "Sent") || field(t, "Date");
      const forward = FORWARD.test(t) || FORWARD.test(text(quote.firstChild));
      return { who: fromLine(field(t, "From")) || "Earlier message", when, forward };
    }
    const line = text(attribution)
      .replace(/^.*?\bOn\s+/i, "")
      .replace(/\s*(wrote|schrieb|a écrit)\s*:?\s*$/i, "");
    const noMail = line.replace(/<[^>]*>|\[mailto:[^\]]*\]/g, "").trim();
    const time = [...noMail.matchAll(/\d{1,2}:\d{2}(?::\d{2})?\s*(?:[AaPp]\.?[Mm]\.?)?/g)].at(-1);
    let who = "";
    let when = noMail;
    if (time) {
      who = noMail.slice(time.index + time[0].length).replace(/^[\s,]+/, "");
      when = noMail.slice(0, time.index + time[0].length);
    } else if (noMail.includes(",")) {
      who = noMail.slice(noMail.lastIndexOf(",") + 1).trim();
      when = noMail.slice(0, noMail.lastIndexOf(","));
    }
    const mail = /<([^>]+)>/.exec(line)?.[1] ?? "";
    return { who: who || mail || "Earlier message", when: when.replace(/,\s*$/, ""), forward: false };
  };
  const shortDate = (when) => {
    const parsed = Date.parse(when.replace(/\s+at\s+/i, " "));
    if (Number.isNaN(parsed)) return when.length > 32 ? `${when.slice(0, 30)}…` : when;
    const date = new Date(parsed);
    const sameYear = date.getFullYear() === new Date().getFullYear();
    return date.toLocaleDateString(undefined, sameYear
      ? { month: "short", day: "numeric" }
      : { month: "short", day: "numeric", year: "numeric" });
  };
  const initials = (who) =>
    who.replace(/@.*/, "").split(/[\s._-]+/).filter(Boolean).slice(0, 2)
      .map((w) => w[0].toUpperCase()).join("") || "?";
  const firstWords = (quote) => {
    const copy = quote.cloneNode(true);
    copy.querySelectorAll(`${QUOTE}, .mrv-quote-head, hr`).forEach((n) => n.remove());
    const words = text(copy).replace(ORIGINAL, "").trim();
    return words.length > 160 ? `${words.slice(0, 158)}…` : words;
  };

  // A quote folds only when nothing new follows it at its own level, up to
  // the message or the quote around it (else it is an inline reply).
  // This script's own element comes after the message; it is not text.
  const isNew = (node) =>
    text(node) !== "" && !node.matches?.(`${SIGNATURE}, script, style`);
  const trailing = (quote) => {
    for (let el = quote; ; el = el.parentElement) {
      for (let n = el.nextSibling; n; n = n.nextSibling) if (isNew(n)) return false;
      if (!el.parentElement || boundary(el.parentElement)) return true;
    }
  };

  const element = (tag, className, content) => {
    const el = document.createElement(tag);
    el.className = className;
    if (content !== undefined) el.textContent = content;
    return el;
  };
  const stubFor = (quote, info, earlier) => {
    const stub = element("button", "mrv-quote-stub");
    stub.type = "button";
    stub.setAttribute("aria-expanded", "false");
    stub.title = "Show the quoted message";
    stub.append(
      element("span", "mrv-quote-avatar", initials(info.who)),
      element("span", "mrv-quote-who", info.who),
      element("span", "mrv-quote-when", info.when ? shortDate(info.when) : ""),
      element("span", "mrv-quote-text", firstWords(quote)),
    );
    if (earlier > 0) stub.append(element("span", "mrv-quote-more", `+${earlier} earlier`));
    stub.append(element("span", "mrv-quote-chevron"));
    stub.addEventListener("click", () => {
      const open = quote.classList.toggle("mrv-folded") === false;
      stub.setAttribute("aria-expanded", String(open));
      stub.title = open ? "Hide the quoted message" : "Show the quoted message";
    });
    return stub;
  };

  // Outer quotes first, so each stub can count the folded layers inside it.
  const folds = [];
  for (const quote of body.querySelectorAll(QUOTE)) {
    const attribution = attributionOf(quote);
    const info = describe(quote, attribution);
    if (info.forward || !trailing(quote)) continue;
    folds.push({ quote, attribution, info });
  }
  for (const { quote, attribution, info } of folds) {
    const earlier = folds.filter((f) => f.quote !== quote && quote.contains(f.quote)).length;
    quote.before(stubFor(quote, info, earlier));
    quote.classList.add("mrv-folded");
    attribution?.classList.add("mrv-folded-attribution");
  }
})();
