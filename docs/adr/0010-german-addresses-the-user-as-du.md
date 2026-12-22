# German addresses the user as *du*

German text in the Craft apps addresses the user with the informal *du* ("Wähle eine Datei",
"deine Signatur"), not with *Sie* ("Wählen Sie eine Datei", "Ihre Signatur"). This was decided for
every Craft app in a vote in the German channel of the project's Discord server, which ended on
22 December 2026.

Three apps had already settled on *du* in writing, each in its own repository: FilmCraft in the
header of `crates/ui-egui/src/i18n/de.tsv`, LightCraft in `docs/localization-de.md` and Craft
Anything in `docs/localization.md`. FontCraft's German rows use *du* throughout. The other catalogs
use *Sie* (CADCraft, DeckCraft, FigCraft, VectorCraft, WordCraft) or both (Craft Launcher, PdfCraft,
PhotoCraft, TextureCraft).

## Decision

1. Text addresses the user in the second person singular: the imperative for instructions
   ("Wähle", "Speichere") and *dein* for what is the user's.
2. *du*, *dich*, *dir* and *dein* are written in lower case, except at the start of a sentence.
3. Text that addresses no one stays that way: a command or label in the infinitive
   ("Datei öffnen") does not become "Öffne die Datei".
4. A sentence does not start with *Ihr* or *Ihre* meaning "their": at the start it reads as the
   formal address.
5. Shared rows (`common.tsv`) are written to address no one, so every app can use them. The one
   exception is an existing row, the warning "Ihre Änderungen gehen verloren, wenn Sie sie nicht
   speichern." It stays as it is ([ADR 0003](0003-shared-catalog-grows-additively.md)), and an app
   that shows it gives it a *du* override in its own catalog.

## Consequences

- Rows of an app's own catalog that use *Sie*, or start a sentence with *Ihr* or *Ihre* meaning
  "their" (rule 4), change, one app per pull request, so each is reviewed on its own. No shared row
  changes, so ADR 0003 stays as it is.
- New rows use *du*. A reviewer points open pull requests to this decision; whether they switch
  before they merge is up to their authors. Rows they add in *Sie* change with the rest of their
  app's catalog, or in a follow-up pull request if that app has already switched.
- An app whose German catalog still lives in its own repository follows the same rule in it.
- Only how this repo's catalogs are written changes, so no RFC is needed.

## Considered options

- ***Sie* throughout.** The other choice in the vote.
- **A choice in each app's preferences**, as proposed in storytold/pdfcraft#1406 (closed without
  merging). Every app would need two German catalogs, each reviewed.
- **No address at all.** Rejected: instructions and error messages often can't avoid addressing the
  user.
