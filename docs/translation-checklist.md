# Translation checklist (all locales)

Policy draft, 2026-12-22. Applies to every locale in `locales/` and every Craft app.
The Farsi review in `docs/fa-review/` is the worked example.

## Principles

1. English is the source and the key; translations start from its plain meaning.
2. **Clean room:** never consult or copy another product's localisation, string table or
   translated interface. Tutorials and community usage may inform terminology.
3. **Provenance per row** (`llm`, `kept-english`, reviewed, ...) in the locale's
   provenance log, e.g. `docs/fa-provenance.tsv`.
4. **A model may review, never sign off.** "Reviewed" means a native speaker.
5. Automate what is mechanical; spend human time on judgement.

## Tier 0 - CI mechanical (all locales)

Already in `docs/catalog-format.md`: placeholders, trailing ellipsis, `@plural` CLDR
forms, escapes, context. Add:

- untranslated rows (translation == English) unless the row is in a keep-English list;
- duplicate source with different translations, and one translation reused for
  different sources (warn only);
- **fragment marker:** a row without terminal punctuation is a fragment. Grammar rules
  that assume a full sentence are suppressed for it - a fragment is not an error.

## Tier 1 - language data (all locales with a pack)

- Spellcheck against the pinned hunspell pack (`language-data/manifest.toml`,
  self-checked by `language-data/checks/<locale>.toml`).
- Script sanity: the target uses the locale's expected scripts; flag source-language
  leftovers unless allowlisted.
- Terminology: `GLOSSARY.md` preferred forms used everywhere; reverse conflicts
  (one translation for different source terms) warned.
- Digit policy (the interface language's own digits where the app uses them).
- Length heuristic vs source length (UI overflow risk).
- Bidi: Latin tokens inside RTL text are correctly ordered/isolated.
- Punctuation inventory per locale where the check data provides one.

## Tier 2 - advisory model review (never auto-applied)

Cheap layers first:

- **a) Catalog review** (the Farsi run is the prototype): source + context +
  translation + glossary terms -> JSONL findings.
- **b) Back-translation:** target -> English, compare meaning with the source, flag drift.
- **c) Grammar-checker delta:** run the checker on source and translation, report only
  errors present in the translation but not the source; fragment-aware.
- **d) Google Translate as a third opinion only** - never copied, never authority.

**e) Frontier escalation - only rows the cheaper layers could not resolve.**

- The frontier model receives the unresolved rows in batches, with source, context,
  current translation, glossary terms and the cheaper layer's finding.
- Output is concise and machine-readable, one JSON object per row, no prose:
  `{"line": 123, "verdict": "fix"|"ok"|"unclear", "suggested": "...", "category": "...", "reason": "<=120 chars"}`
- `fix` must include a suggested translation that keeps placeholders and glossary
  terms; `ok` is no objection, not a sign-off.
- Cost controls: batch rows, skip rows already exact-matched by the glossary, cache by
  hash of (source, context, translation), cap retries, stop when the marginal finding
  rate drops. Cap the number of findings per run (the Farsi run capped at 100).
- Suggestions are a queue for native review, never applied automatically.

## Tier 3 - native speaker sign-off

Register and tone, naturalness, domain terminology validated against tutorials and
community usage in the target language, cultural fit, UI length by eye. Record the
sign-off in the provenance log and `ATTRIBUTION.md`.

## Per-language capability table

Snapshot from `language-data/manifest.toml` and `checks/` (2026-12-22): 80 locales have
spelling packs, 56 have self-check word lists. Absence from the manifest means the pack
is embedded or absent - check `language-data/README.md` before assuming either.

| locale   | spelling | hyphenation | self-check | glossary | grammar checker | notes |
|----------|----------|-------------|------------|----------|-----------------|-------|
| af       | yes      | yes         | yes        | shared   | external        |       |
| ar       | yes      | -           | yes        | shared   | external        |       |
| de       | yes      | yes         | yes        | shared   | external        |       |
| fa       | yes      | -           | yes        | shared   | external        | worked example |
| it       | yes      | yes         | yes        | shared   | external        |       |
| ja       | ?        | ?           | ?          | shared   | external        | not in manifest |
| zh-hans  | ?        | ?           | ?          | shared   | external        | not in manifest |

Regenerate the pack columns from the manifest; grammar-checker support depends on the
external tool, not this repo.

## Reports

- Generated reports are CI artifacts or git-ignored; only this checklist and
  human-facing guides are committed.
- Machine-readable schema (same as `docs/fa-review/fa-improvements.jsonl`):
  `{"file", "line", "english", "current", "suggested", "category", "term", "reason"}`
  with categories such as `inconsistent-term`, `wrong-meaning`, `unnatural`,
  `untranslated`, `placeholder`, `plural`, `punctuation`, `rtl`.

## Do not

- copy GIMP, Adobe or any other product's localisation;
- translate placeholders, product names or file-format names;
- apply model output without native review;
- mark a catalog reviewed from automated checks alone.
