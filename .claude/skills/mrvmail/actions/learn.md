# learn N: check, build or write a phase learning site

The spec is `plan/foundations/08-learning-sites.md`. Read it first.

## Check

1. Run `python3 .claude/skills/mrvmail/scripts/check_learn.py N`. It checks:
   - the fixed pages and the walkthrough pages the phase file plans;
   - SUMMARY links;
   - that every `{{#include path:anchor}}` resolves to a real `ANCHOR:` in the
     source;
   - the hub entry;
   - the mdbook build, if mdbook is installed.
2. Then review the content. Every walkthrough page:
   - covers one topic, in about 300–800 words, with short sections;
   - starts with **In one sentence** and **Where it lives**;
   - shows each code block through `{{#include}}`, never pasted, with a
     **File:** line before it and **What it does** / **Why it's written this
     way** after it;
   - links to the Thunderbird file the idea came from;
   - ends with **Try it**: a command or a click path.
3. The fixed pages are filled:
   - `00-overview` has screenshots and the 5-step demo;
   - `03-thunderbird` says what was studied, copied, simplified or skipped;
   - `05-data-model` shows the real DDL;
   - `06-design` lists the surfaces built and the accepted differences;
   - `07-tests` explains one real test;
   - `08-decisions` links the decision records.

## Write or fix

- **Add anchors in the source** (`// ANCHOR: snake_name` … `// ANCHOR_END:
  snake_name`, or `-- ANCHOR:` in SQL) around short regions of 30 lines or fewer.
  Anchors are the only comments allowed just for the site.
- **Write pages from the real code and real behavior.** Run the "Try it"
  commands yourself, and paste only output you actually saw.
- **Keep the SUMMARY order** from the template. Walkthrough pages are numbered
  in reading order.
- **Hub:**
  - add or refresh the phase row in `learn/hub/src/phases.md`, linking
    `phase-NN/index.html`;
  - merge the phase glossary into `learn/hub/src/glossary.md`;
  - update `learn/hub/src/architecture.md` if this phase changed the big
    picture.
- **Build:**
  - Run `just learn-phase N` (or `mdbook build learn/phase-NN --dest-dir learn/site/phase-NN`).
  - Then run `just learn` for the hub.
  - Open `learn/site/index.html` to confirm that links work from the file
    system.

## Output

The check results, the pages added or changed, and the build result.
