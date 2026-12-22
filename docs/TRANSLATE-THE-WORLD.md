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

- `craft-i18n` - catalogs (`locales/`), `GLOSSARY.md`, the checker, language data
  (dictionaries, hyphenation), provenance logs (`docs/fa-provenance.tsv`).
- `craft-libs` - the runtime catalog lookup.
- Each app - per-app terminology docs, e.g. `photocraft/docs/localization-fa.md`.
- Design docs - `docs/translation-checklist.md` (tiers), `docs/review-mode.md` (live
  review + submissions), this file (the overview), `docs/fa-review/` (the worked example).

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
