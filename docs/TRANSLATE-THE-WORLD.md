# TRANSLATE-THE-WORLD

How translation works across the Craft apps: draft, check, review live, submit, moderate,
sign off. Design notes, 2026-12-22.

## Goal

Every Craft app in every language, with drafts reviewable in the live UI, native speakers
responsible for sign-off, and models doing the mechanical work without ever certifying it.

## Principles

1. English is the source and the key; translations start from its plain meaning.
2. **Clean room:** never consult or copy another product's localisation, string table or
   translated interface. Tutorials and community usage may inform terminology.
3. **Provenance per row** (`llm`, `kept-english`, `reviewed`, ...) in the locale's
   provenance log.
4. **A model may review, never sign off.** "Reviewed" means a native speaker.
5. Automate what is mechanical; spend human time on judgement.

## Where the pieces live

Split by audience:

- **`craft-i18n` (data and contracts):** catalogs (`locales/`), `GLOSSARY.md`, the
  deterministic checker, language data (dictionaries, hyphenation), provenance logs
  (`docs/fa-provenance.tsv`), and the policy docs (`translation-checklist.md`,
  `review-mode.md`, this file).
- **`craft-i18n-tools` (separate repo, pipeline):** MT runners, model attestations,
  frontier escalation, caching, report artifacts, the submission gate, Weblate config.
  Separate because it is fast-changing code with API keys and model versions, and
  translation contributors should not have to navigate it.
- **`craft-libs` (runtime):** catalog lookup and the runtime catalog-load hook.
- **Each app:** `?lang=`/direction, review mode, the callsite registry; per-app
  terminology docs, e.g. `photocraft/docs/localization-fa.md`.
- **Weblate:** the editing, suggestion and moderation UI.

What an ordinary ArtCraft developer sees: one line in a pull request -
`i18n gate: PASS (0 unresolved; policy abc123)`. Row-level provenance and model
attestations are machine data for translators, reviewers and pipeline maintainers,
never app changelogs or PR descriptions. The one human-facing fact is `reviewed`:
signed off by a native speaker.

## The pipeline

```
MT / LLM draft  ->  Tier 0-2 checks  ->  live WASM review  ->  suggestion
      ->  CAPTCHA + moderation  ->  accepted  ->  native-speaker sign-off
      ->  provenance updated  ->  ships
```

Nothing skips a stage: drafts are never shipped, suggestions are never auto-applied,
and automated checks never replace sign-off.

## Drafting

- Drafts are produced by MT or an LLM and stored under `drafts/<locale>/`, never in the
  shipped catalogs. The producing model and date are recorded.
- Product names, file formats and symbols stay in a keep-English list.
- Every catalog row gets a provenance row (origin + note).

## Checking

Full policy: `docs/translation-checklist.md`.

- **Tier 0 (CI):** placeholders, trailing ellipsis, CLDR plural forms, escapes, context,
  untranslated rows, duplicate/conflicting rows.
- **Tier 1 (language data):** spellcheck against the pinned dictionaries, script sanity,
  glossary terminology both directions, digit policy, length heuristics, bidi.
- **Tier 2 (advisory models):** cheap catalog review first, back-translation,
  grammar-checker delta, Google Translate only as a third opinion. A frontier model is
  escalated to only for rows the cheaper layers could not resolve, batched, with concise
  machine-readable output (`fix`/`ok`/`unclear` + suggested text + short reason), cached
  by row hash and capped per run. Suggestions are a queue, never applied automatically.

Upstream, briefly: [Hunspell](https://hunspell.github.io/) dictionaries (pinned from
[LibreOffice dictionaries](https://github.com/LibreOffice/dictionaries)) do spelling;
[LanguageTool](https://languagetool.org/) (dev docs: <https://dev.languagetool.org/>) or a
per-language equivalent does grammar deltas; [Unicode CLDR](https://cldr.unicode.org/)
defines plural rules; [Google Translate](https://translate.google.com/) is only a
sanity reference.

## Cross-language context and language bleed

A completed sibling language can help disambiguate vague English ("Filter" as verb or
noun?), but it is context, never a template:

- **Only this project's own catalogs may be consulted.** Clean room: never another
  product's localisation or translation memory - including open-source ones. Our
  `locales/<other>/` files are allowed and useful.
- **Use the sibling to decide the sense, not the wording.** Ask for a sense
  classification (verb/noun, menu label/sentence), never for text in the target
  language, and keep generation prompts isolated to English -> target. Feeding Danish
  into a Swedish prompt produces "Svorsk"; even when it doesn't, it hides errors the
  two languages share.
- **Anchor terminology to the target language's own conventions**: platform glossaries
  (Microsoft Language Portal, Apple style guides), and for domain terms tutorials and
  community usage in that language. Treat a platform glossary as terminology
  reference, not a string table to copy; if the clean-room rule is read strictly,
  tutorials and community usage replace it.
- **Sibling consensus is not correctness.** Two languages can share the same wrong
  reading, or disagree because of grammar, not meaning.
- **Verify**: script check on the output (language bleed often shows as the wrong
  script or foreign function words), back-translation to English, and native review.
  Record the model and the references used in provenance.

## Reviewing live

Full spec: `docs/review-mode.md`.

- One WASM build serves every locale: `?lang=fa&review=1` in draft deployments. The
  web build already switches locale at runtime and re-requests script fonts; it does
  not yet parse the URL parameter.
- Review mode highlights translatable widgets on hover and right-click deep-links the
  matching Weblate unit, keyed by `(context, source)`.
- A side panel lists the strings on screen in order with status, plus "next missing";
  overlay colours distinguish missing / draft / reviewed; a direction toggle checks RTL.

Upstream, briefly: [egui](https://github.com/emilk/egui) draws the UI,
[eframe](https://docs.rs/eframe) hosts it (WASM included), and
[egui_kittest](https://docs.rs/egui_kittest) covers widget-level tests.

## Submitting and moderating

Plan: `docs/review-mode.md` ("Anonymous submissions and abuse control").

- Anonymous users **suggest**, never edit; all suggestions go to a moderation queue.
- Layered bot defence: honeypot + timing, proof-of-work or CAPTCHA, rate limits,
  deduplication.
- Content is validated before queueing (placeholders, plurals, length, no HTML/URLs
  unless in the source, no bidi-override characters).
- Moderators accept or reject with full context; acceptance records the moderator.
  Reputation tokens skip the CAPTCHA, never the moderation.
- Addresses are stored as salted, rotated hashes with short retention.

Upstream, briefly: [Weblate](https://weblate.org/) (<https://docs.weblate.org/>) provides
the suggestion, review, moderation, glossary and history workflow; see
`docs/adr/0006-suggestions-in-self-hosted-weblate.md`. For bot defence:
[ALTCHA](https://altcha.org/) and [mCaptcha](https://mcaptcha.org/) are self-hostable
proof-of-work, [Cloudflare Turnstile](https://developers.cloudflare.com/turnstile/) and
[hCaptcha](https://www.hcaptcha.com/) are hosted alternatives.

## Community language packs (a language with no moderator)

A translator can publish a language pack instead of waiting for official review:

- **Pack:** `manifest.json` plus the TSV catalogs and a detached signature
  (minisign/GPG/ssh). Manifest fields: channel, author, locale, revision, per-file
  `sha256`, `includes` (other channels it trusts, with hashes), a provenance summary and
  a timestamp.
- **Trust is a web of trust:** a channel may merge channels its author trusts; every row
  keeps its provenance, so users can see who translated what and with which model.
- **In the WASM app:** `?lang=fa&pack=https://.../manifest.json` (needs the runtime
  catalog-load hook and CORS), with a banner: "community language pack by X - not
  verified by ArtCraft". Opt-in, easy to remove, never auto-loaded.
- **Install:** the stock app or ArtCraft Launcher installs the pack into
  `~/.local/share/<app>/i18n/<locale>-<channel>/`, verifies the signature and offers
  uninstall. Do **not** distribute custom installers that wrap the stock app - it is a
  phishing look-alike risk and breaks updates.

Safety checks, layered:

- **Deterministic:** catalog format checks on the pack (untrusted input); a destructive
  term in the source must use the official catalog's translation (Delete, Erase, Format,
  Discard, Overwrite, Reset, Shut down); length and untranslated anomalies.
- **AI triage (advisory):** classify the source alone and the translation alone as
  destructive / safe / neutral, then compare (a blind check catches "Erase Harddisk" ->
  "Save Document" without anchoring on the source); back-translate and flag meaning
  drift; hate-speech rubric in the target language, confirmed by a second model.
- **Quarantine, don't block:** flagged rows fall back to English; destructive rows are
  never applied without a human check. A risk summary is shown before install ("12
  destructive strings, 0 mismatches; 3 abuse flags pending review").
- **Limits:** models can be fooled (especially in low-resource languages), and false
  positives annoy legitimate translators. Signature, provenance, deterministic checks,
  AI triage and human review are layers, not substitutes.

Proposed default limits (tune later):

| what | default |
|---|---|
| one translation | <= 2 KB and <= 4x the source length (floor 64 B) |
| one pack | <= 5 MB, <= 200k rows, sizes declared in the manifest and checked before fetch |
| keys | only existing `(context, source)` keys; a pack cannot add rows |
| suggestions | 20 per address per hour, 200 per day, one per row per 10 min |
| pending queue | 500 per address; global cap with backpressure |
| address retention | salted hash, 30 days |

Rejecting on shape and script alone already kills "encode my MP3 collection as
translations"; quotas and moderation cover steganography spread across real rows.

A pack channel does not close the moderation gap by itself: appoint community reviewers
for the language in Weblate as well. The pack makes the state of the language visible.

## Legal and abuse policy - DRAFT FOR REVIEW

**Status: draft policy for review. This is not legal advice; a lawyer must check it
against the project owner's jurisdiction before it is adopted.**

Scope: user-submitted translation content - suggestions in the review queue, community
language packs, and anything posted in Weblate.

### Prohibited content

- Sexual content involving minors. Zero tolerance: remove immediately and report to the
  relevant authorities or hotline; no notice from the user is required.
- Incitement to violence or hatred, harassment, or threats, as defined by the
  jurisdiction the project operates in.
- Defamation of identifiable people.
- Content infringing copyright or other rights - including another product's localisation
  or a fan translation of copyrighted material.
- Personal data of others, doxxing, or impersonation.
- Malware, phishing, or links to them.
- Content that is itself illegal to publish where the project is hosted or operated.

### Enforcement

- Moderators may remove content, ban a channel or address hash, and protect rows.
- Removals of illegal content are logged (who, when, why, which authority if any) with
  minimal retention.
- Appeals go to a maintainer; responses aim at 30 days, faster for illegal content.
- Reports: an abuse contact and a security contact are published in the repo and the
  app's About page.

### Takedown process

- Notice-and-action: a rights holder reports a row or pack with a URL and evidence; the
  maintainers acknowledge, remove or explain, and record the outcome.
- If a US DMCA-style agent is designated, its contact and the counter-notice path are
  published; other jurisdictions use their equivalent process.
- Packs are author-hosted, so a takedown usually means delisting the channel and asking
  the author to remove it, not deleting files we never hosted.

### Contributor terms

- Contributors assert the translation is their own work written from the English source
  (clean room), and license it under the project's license (DCO sign-off or CLA).
- Provenance (model, date, reviewer) is recorded and may not be spoofed.

### Data and retention

- Suggestions store text plus a salted, rotated address hash, kept 30 days.
- No raw IPs, no unrelated personal data.
- Illegal content may be retained longer only where the law requires it for investigation.

### Open questions for counsel

- Which jurisdiction governs: where the maintainers live, where the server is, or both?
- Does the EU DSA apply (notice-and-action, transparency reporting)?
- Is a DMCA-style agent designated, and where?
- Do we need an age policy or a minors provision beyond the CSAM rule?
- Is a formal content policy required in Weblate itself?

## Attestation and submission gate

Model self-sign-off is **recorded, not trusted**. Each automated step emits a
machine-readable attestation:

`{step, model, batch, rows_covered, row_hashes, evidence_files, verdict, ts}`

so everything one model produced can be yanked later, and so a claim of "done" can be
checked against what it actually covered.

- **Coverage beats signatures:** if a step was asked to check 500 rows and accounts for
  380, it is rejected whatever its verdict.
- Evidence must exist and contain the claimed rows. Citations (e.g. the tutorial behind
  a term) are auditable; a signature is not.
- A frontier model audits only unresolved or contradictory rows plus a random sample of
  clean ones. Its `ALL_GOOD` is still not a sign-off.
- A `submit` tool refuses unless: all catalog checks pass; every row has a provenance
  record whose content hash matches the row; no row is reviewed without a named human;
  model attestations cover their claims; nothing was blessed by a model; and the diff
  contains only intended files. It records the policy/tool hash.
- CI re-runs the same gates on the PR - never trust the local tool.
- A human override is allowed with a recorded reason, never because "the model said
  it's fine".

## Sign-off

A native speaker reviews register, naturalness, domain terminology (validated against
tutorials in the target language), cultural fit and UI length. The sign-off is recorded
in the provenance log and `ATTRIBUTION.md`. Until then a row stays `llm`/unreviewed,
whatever the automated checks said.

## Worked example: Farsi PhotoCraft

`docs/fa-review/fa-terminology-guide.md` and `fa-improvements.jsonl`: 100 suggestions over
the 7,129-row catalog (73 inconsistent-term, 13 wrong-meaning, 8 punctuation, 2
untranslated, 2 unnatural, 1 rtl, 1 placeholder). Top issues: **Track** had four Persian
equivalents (recommended «مسیر»), **Warp** five («کج‌نمایی»), **Artboard** mixed
«آرت‌برد»/«آرت‌بورد»/«بوم هنری» (a suite-level decision). No catalog rows were changed;
a native speaker must confirm before applying anything.

## MVP roadmap

1. `?lang=` override in the web build, plus a `drafts/<locale>/` catalog directory.
2. Weblate instance with suggestions and moderation; link it from the provenance docs.
3. Callsite registry + review-mode overlay + Weblate deep links.
4. Tier 1/2 automation for all locales, then frontier escalation on unresolved rows.
5. Refresh the per-language capability table and repeat the worked example per language.

## Non-goals and do-not list

- Do not copy GIMP, Adobe or any other product's localisation.
- Do not translate placeholders, product names or file-format names.
- Do not apply model output without native review.
- Do not mark a catalog reviewed from automated checks alone.
- Do not build per-language WASM binaries.
- Not a CAT-tool replacement: Weblate is the editor, the app is the preview.

## Open questions

- **Localised loading screen in the web build.** Should the web shell get a tiny
  *external* boot script (not inline) that reads `location.search`, swaps the static
  loading/stalled/stopped text, then loads the module? It works in every deployment, but
  it is JavaScript on a Rust-only page - a policy change that needs blessing. Note it
  would need its own copy of the loading strings, which would drift from the catalog
  unless generated from craft-i18n. Alternatives if not: language-neutral loading text,
  or server-side injection of the text.

## TODO - demo backlog

In progress: `?lang=` override, `&dir=` toggle, terminology consistency checker.

Short term (S = hours, M = a day or two):

- [ ] S: provenance coverage check - every catalog row has a provenance row; add a
      `reviewed` origin and validate it.
- [ ] S: script/font coverage report - scripts used per catalog vs the font stack, to
      catch tofu before a demo.
- [ ] S: CAPTCHA/PoW demo page - ALTCHA or mCaptcha in front of a mock suggestion queue.
- [ ] M: static review page (HTML+JS, no server) - browse a catalog in order, search
      English or target text, context/placeholder/glossary hints, export a patch.
- [ ] M: review overlay lite in the app - a `tr()` wrapper records visible strings;
      `?review=1` draws a hover highlight and a side panel with status. This is the
      callsite registry the full spec needs.
- [ ] M: Weblate deep-link URL builder plus unit tests (demo once an instance exists).
- [ ] M: real `&revision=n` - a runtime catalog-load hook in craft-libs and a dev
      endpoint serving catalog TSVs by git revision (`revision=shipped|draft` first).

Later (L):

- [ ] back-translation and grammar-checker delta automation (Tier 2), then frontier
      escalation for unresolved rows.
- [ ] anonymous submission backend with a moderation queue (mock first), reputation and
      bans.
- [ ] refresh the per-language capability table and repeat the worked example per
      language.
- [ ] self-hosted Weblate instance with the suggestion/review workflow.
