# Review mode: draft WASM with deep links into Weblate

Spec draft, 2026-12-22. Companion to `translation-checklist.md`.

## Goal

A native speaker reviews a draft language in the real app - one WASM build, any locale via
`?lang=XX` - and jumps from any visible string to the matching Weblate unit for editing
and moderation. No per-language WASM builds.

## Non-goals

- Editing translations inside the app (Weblate owns editing, history and moderation).
- Shipping draft catalogs to users.
- Replacing the automated checks or CI.

## UX

- Enable with `?lang=fa&review=1`. The `review` flag is honoured only in draft/dev
  deployments; release builds ignore it.
- In review mode, hovering a translatable widget highlights it and shows a small badge
  with the source text and context label.
- Right-click opens a popup (or navigates directly): source, context, current
  translation, provenance, and buttons `[Edit in Weblate] [Copy key] [Next untranslated]`.
  If right-click conflicts with an app context menu, use Ctrl+right-click or
  long-press on touch.
- Optional side panel: the strings visible on this screen, in order, with status;
  keyboard navigation and "next missing".
- Overlay states, review mode only: missing (English shown) red, draft (`llm`) amber,
  reviewed green. A banner says "draft - unreviewed".
- A direction toggle (LTR/RTL) for checking layout independently of the language.

## Data model

- Per frame, record `{context, source, current, rect, widget_id, status}` for every
  rendered string.
- Status is derived from catalog metadata: translated / missing / same as English /
  reviewed (provenance).
- The row key is `(context, source)` - exactly the TSV key, so duplicate English texts
  with different contexts are unambiguous.

## Weblate deep link

- Config (file, not code): `weblate_base`, project, and component per app, plus the
  locale mapping.
- URL shape: `<base>/translate/<project>/<component>/<locale>/?q=<query>`.
- Query: try `context:<ctx> AND source:<text>` first, fall back to `source:<text>`.
  URL-encode everything.
- Open in a new tab; the WASM page stays open. If the query cannot target one unit,
  land on the filtered list and show the key in the popup for manual search.

## Implementation notes

- i18n layer: one wrapper around `tr`/`tr_ctx` that records callsites only in review
  mode (zero cost otherwise).
- egui: take `Response.rect`, handle secondary click, and suppress the browser context
  menu in the web build.
- WASM: `web_sys::window().open_with_url_and_target(url, "_blank")`.
- Native builds: `xdg-open`/`open`, or copy the URL to the clipboard.
- Drafts are served from a `drafts/<locale>/` catalog directory, never the shipped
  catalogs.
- Fonts and shaping must cover every offered script; document the font-stack limits.

## Submission and moderation

- Reviewers submit suggestions in Weblate; moderators accept them. On accept, the
  provenance log records the reviewer.
- CI runs the Tier 0/1 checks on the catalog diff (see `translation-checklist.md`)
  before merge.

## Security and privacy

- Review mode is off by default in release builds.
- The Weblate URL comes from config, not user input; no query parameter is injected
  into the DOM as HTML.

## Testing

- Unit: URL builder (context+source, escaping, fallback), registry hit-testing
  (innermost rect wins), status classification.
- WASM smoke test: `?lang=XX&review=1` renders the overlay, and the link opens the
  expected URL (mock `window.open`).
- Verify one WASM build serves two languages by switching `?lang`.

## Open questions

- Actual component names, and whether the self-hosted Weblate URL is stable.
- Link only, or an inline editor that writes to the Weblate API?
- How to present shared `common.tsv` rows and their app overrides.
