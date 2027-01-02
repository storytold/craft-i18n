//! Terminology consistency across one locale's catalogs, without a model.
//!
//! Rows of `locales/<locale>/*.tsv` are grouped by their English source text (and context when
//! one is given), and by translation, to report:
//!
//! - `inconsistent-term`: one English source text translated more than one way. The most
//!   frequent translation is `suggested`; every variant with its count and `file:line` is in
//!   `reason`.
//! - `reverse-conflict` (a warning): one translation reused for English sources that are not
//!   clearly synonymous (same text after lowercasing, folding placeholders and `&`, dropping
//!   trailing punctuation and common inflections). `suggested` is the source's most frequent
//!   other translation, or the shared one when it has none yet.
//! - `glossary-drift`: a row whose English text is a term `GLOSSARY.md` pins a preferred target
//!   form for, translated differently. The glossary's prose definitions alone pin nothing; only
//!   its per-locale term tables (today the Diagram / Decorative Text table) do.
//!
//! Rows that are only placeholders or punctuation (`{n}`, `%`) and rows kept in English
//! (translation equals source) are left out of the grouping. Output uses the schema of
//! `docs/fa-review/fa-improvements.jsonl`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::catalog::{Row, read_catalog};
use crate::locale::plural_forms;

/// What a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    /// One English source text has more than one translation.
    InconsistentTerm,
    /// One translation is reused for English sources that are not clearly synonymous.
    ReverseConflict,
    /// A glossary term's translation differs from the preferred one.
    GlossaryDrift,
}

impl Category {
    /// The category as the JSONL schema writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Category::InconsistentTerm => "inconsistent-term",
            Category::ReverseConflict => "reverse-conflict",
            Category::GlossaryDrift => "glossary-drift",
        }
    }
}

/// One JSONL line: the schema of `docs/fa-review/fa-improvements.jsonl`.
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub english: String,
    pub current: String,
    pub suggested: String,
    pub category: Category,
    pub term: String,
    pub reason: String,
}

/// What [`check`] found.
#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    /// Catalog rows read, over every `.tsv` of the locale.
    pub rows: usize,
    /// Rows grouped for terminology: not pure format, not kept in English.
    pub checked: usize,
    /// Preferred target forms `GLOSSARY.md` gives this locale (0 when it pins none).
    pub glossary_terms: usize,
}

impl Report {
    /// The findings as JSONL (one line each), the established report schema.
    ///
    /// # Errors
    ///
    /// Returns an error when a finding cannot be serialised (it holds only strings and numbers,
    /// so this does not happen in practice).
    pub fn jsonl(&self) -> Result<String, serde_json::Error> {
        let mut out = String::new();
        for finding in &self.findings {
            out.push_str(&serde_json::to_string(finding)?);
            out.push('\n');
        }
        Ok(out)
    }

    /// A short human summary: findings by category and the ten most reported terms.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut lines = vec![format!(
            "terminology: {} findings in {} checked rows ({} rows read, {} glossary terms for this locale)",
            self.findings.len(),
            self.checked,
            self.rows,
            self.glossary_terms
        )];
        for category in [
            Category::InconsistentTerm,
            Category::ReverseConflict,
            Category::GlossaryDrift,
        ] {
            let count = self
                .findings
                .iter()
                .filter(|f| f.category == category)
                .count();
            lines.push(format!("  {}: {count}", category.as_str()));
        }
        let mut terms: BTreeMap<&str, usize> = BTreeMap::new();
        for finding in &self.findings {
            *terms.entry(finding.term.as_str()).or_default() += 1;
        }
        let mut top: Vec<(&str, usize)> = terms.into_iter().collect();
        top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        if !top.is_empty() {
            let listed: Vec<String> = top
                .iter()
                .take(10)
                .map(|(term, n)| format!("{term:?} ×{n}"))
                .collect();
            lines.push(format!("  top terms: {}", listed.join(", ")));
        }
        lines.join("\n")
    }
}

/// A catalog row with the file it came from.
#[derive(Debug)]
struct Entry {
    file: String,
    row: Row,
}

/// Check every catalog of `locale` under `root/locales`, using `root/GLOSSARY.md` when present.
///
/// # Errors
///
/// Returns an error when the locale has no catalog directory or a catalog cannot be read.
pub fn check(root: &Path, locale: &str) -> Result<Report, String> {
    let dir = root.join("locales").join(locale);
    let files = catalog_files(&dir)?;
    if files.is_empty() {
        return Err(format!("{locale}: no .tsv catalogs in {}", dir.display()));
    }
    // Only the plural form count is needed to read rows; a locale the runtime has no rules for
    // still reads with one form.
    let forms = plural_forms(locale).unwrap_or(1);
    let mut entries = Vec::new();
    for file in files {
        let path = dir.join(&file);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (rows, _) = read_catalog(&text, forms);
        for row in rows {
            entries.push(Entry {
                file: format!("locales/{locale}/{file}"),
                row,
            });
        }
    }
    let mut report = Report {
        rows: entries.len(),
        ..Report::default()
    };
    let usable: Vec<&Entry> = entries
        .iter()
        .filter(|e| !is_pure_format(&e.row.source) && !is_kept_english(&e.row))
        .collect();
    report.checked = usable.len();
    report.findings.extend(inconsistent(&usable));
    report.findings.extend(reverse_conflicts(&usable));
    let glossary = std::fs::read_to_string(root.join("GLOSSARY.md")).unwrap_or_default();
    let preferred = preferred_terms(&glossary, locale);
    report.glossary_terms = preferred.len();
    report.findings.extend(glossary_drift(&usable, &preferred));
    report.findings.sort_by(|a, b| {
        (a.file.as_str(), a.line, a.category, a.current.as_str()).cmp(&(
            b.file.as_str(),
            b.line,
            b.category,
            b.current.as_str(),
        ))
    });
    Ok(report)
}

/// The `.tsv` names in `dir`, sorted; dotfiles are not catalogs.
fn catalog_files(dir: &Path) -> Result<Vec<String>, String> {
    let read = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in read {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && name.ends_with(".tsv") {
            files.push(name);
        }
    }
    files.sort();
    Ok(files)
}

/// A source text with no letters outside `{placeholders}`: `{n}`, `%`, `{0}: {1}`. Such a row
/// says nothing about terminology.
fn is_pure_format(text: &str) -> bool {
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        if before.chars().any(char::is_alphabetic) {
            return false;
        }
        let Some((_, tail)) = after.split_once('}') else {
            return !after.chars().any(char::is_alphabetic);
        };
        rest = tail;
    }
    !rest.chars().any(char::is_alphabetic)
}

/// A row left in English (the translation is the source): it is a missing translation, not a
/// terminology choice.
fn is_kept_english(row: &Row) -> bool {
    row.translation
        .trim()
        .eq_ignore_ascii_case(row.source.trim())
}

/// `inconsistent-term`: one (context, source) translated more than one way.
fn inconsistent(entries: &[&Entry]) -> Vec<Finding> {
    let mut groups: BTreeMap<(&str, &str), BTreeMap<&str, Vec<&Entry>>> = BTreeMap::new();
    for entry in entries {
        groups
            .entry((entry.row.context.as_str(), entry.row.source.as_str()))
            .or_default()
            .entry(entry.row.translation.as_str())
            .or_default()
            .push(entry);
    }
    let mut out = Vec::new();
    for ((context, source), variants) in groups {
        if variants.len() < 2 {
            continue;
        }
        let mut list: Vec<(&str, Vec<&Entry>)> = variants.into_iter().collect();
        // The most frequent variant wins; ties go to the lexicographically first text, so the
        // report does not depend on file order.
        list.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(b.0)));
        let every = list
            .iter()
            .map(|(text, rows)| format!("{text:?} ×{} [{}]", rows.len(), locations(rows)))
            .collect::<Vec<_>>()
            .join("; ");
        let suggested = list[0].0;
        for (variant, rows) in &list[1..] {
            let Some(first) = rows.first() else { continue };
            let where_context = if context.is_empty() {
                String::new()
            } else {
                format!("context {context:?}: ")
            };
            out.push(Finding {
                file: first.file.clone(),
                line: first.row.line,
                english: source.to_owned(),
                current: (*variant).to_owned(),
                suggested: suggested.to_owned(),
                category: Category::InconsistentTerm,
                term: source.to_owned(),
                reason: format!("{where_context}{} translations: {every}", list.len()),
            });
        }
    }
    out
}

/// `reverse-conflict`: one translation reused for English sources that are not clearly
/// synonymous. One finding per extra source, at its first row.
fn reverse_conflicts(entries: &[&Entry]) -> Vec<Finding> {
    let mut by_translation: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    // `@id` rows' "source" is a command id; two commands may share one label on purpose.
    for entry in entries.iter().copied().filter(|e| e.row.context != "@id") {
        by_translation
            .entry(entry.row.translation.as_str())
            .or_default()
            .push(entry);
    }
    let mut out = Vec::new();
    for (translation, rows) in by_translation {
        let mut by_source: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
        for entry in &rows {
            by_source
                .entry(entry.row.source.as_str())
                .or_default()
                .push(entry);
        }
        // Sources whose normalized English is the same are one sense ("Save" / "Save…").
        let mut senses: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for source in by_source.keys() {
            senses.entry(english_key(source)).or_default().push(source);
        }
        if senses.len() < 2 {
            continue;
        }
        let mut ranked: Vec<(usize, &str)> = senses
            .values()
            .filter_map(|sources| {
                Some((
                    sources
                        .iter()
                        .map(|s| by_source.get(s).map_or(0, Vec::len))
                        .sum::<usize>(),
                    *sources.first()?,
                ))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        let Some((_, dominant)) = ranked.first() else {
            continue;
        };
        let every = ranked
            .iter()
            .map(|(n, source)| format!("{source:?} ×{n}"))
            .collect::<Vec<_>>()
            .join(", ");
        for (_, source) in &ranked[1..] {
            let Some(first) = by_source.get(source).and_then(|rows| rows.first()) else {
                continue;
            };
            let other = other_translation(entries, source, translation);
            let tail = if other.is_some() {
                ""
            } else {
                "; no separate translation exists yet"
            };
            out.push(Finding {
                file: first.file.clone(),
                line: first.row.line,
                english: (*source).to_owned(),
                current: translation.to_owned(),
                suggested: other.unwrap_or_else(|| translation.to_owned()),
                category: Category::ReverseConflict,
                term: (*source).to_owned(),
                reason: format!("one translation for {} different English sources: {every}; the most frequent sense is {dominant:?}{tail}", ranked.len()),
            });
        }
    }
    out
}

/// `source`'s most frequent translation other than the shared `translation`, if it has one.
fn other_translation(entries: &[&Entry], source: &str, translation: &str) -> Option<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in entries
        .iter()
        .filter(|e| e.row.source == source && e.row.translation != translation)
    {
        *counts.entry(entry.row.translation.as_str()).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(text, _)| text.to_owned())
}

/// The English text with case, placeholder names, `&`, trailing punctuation, whitespace and
/// common inflections folded: equal keys mean "clearly synonymous" for [`reverse_conflicts`].
/// This is a small heuristic, not a thesaurus: "Color"/"Colour", "Detail"/"Details" and
/// "Blend Mode"/"Blending Mode" collapse, while "Active"/"Enabled" or "Crop"/"Cut" stay apart.
fn english_key(source: &str) -> String {
    let mut out = String::new();
    let mut rest = source;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        out.push_str("{}");
        match after.split_once('}') {
            Some((_, tail)) => rest = tail,
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    let folded = out.replace('&', " and ");
    let lower: String = folded.chars().flat_map(char::to_lowercase).collect();
    let trimmed = lower.trim().trim_end_matches(['…', '.', ':', '!', '?']);
    trimmed
        .split_whitespace()
        .map(stem)
        .collect::<Vec<_>>()
        .join(" ")
}

/// One English word without its common plural, gerund, past-tense or noun ending, then a silent
/// `e`; `our` becomes `or` (British spellings). Deliberately tiny: enough to keep obviously
/// synonymous English sources together in [`reverse_conflicts`].
fn stem(word: &str) -> String {
    let mut stem = word.to_owned();
    if let Some(base) = stem.strip_suffix("our") {
        stem = format!("{base}or");
    }
    for suffix in [
        "ization", "isation", "ations", "ation", "ments", "ment", "ings", "ing", "ions", "ion",
        "ison", "ers", "er", "ate", "ize", "ise", "ed", "es", "s",
    ] {
        if let Some(base) = stem.strip_suffix(suffix) {
            let least = if matches!(suffix, "es" | "s") { 4 } else { 3 };
            if base.len() >= least {
                stem = base.to_owned();
                break;
            }
        }
    }
    if let Some(base) = stem.strip_suffix('e')
        && base.len() >= 3
    {
        stem = base.to_owned();
    }
    stem
}

/// `file:line` for every row, comma-separated.
fn locations(rows: &[&Entry]) -> String {
    rows.iter()
        .map(|e| format!("{}:{}", e.file, e.row.line))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The preferred target forms `GLOSSARY.md` pins for `locale`, from its tables headed
/// `| Locale | <English term> | … |`: (lowercased English term, target form).
fn preferred_terms(glossary: &str, locale: &str) -> BTreeMap<String, String> {
    let mut preferred = BTreeMap::new();
    let mut headers: Option<Vec<String>> = None;
    for line in glossary.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            headers = None;
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
        {
            continue;
        }
        match &headers {
            None => {
                if cells
                    .first()
                    .is_some_and(|h| h.eq_ignore_ascii_case("locale"))
                {
                    headers = Some(cells.iter().map(|h| h.to_lowercase()).collect());
                }
            }
            Some(terms) => {
                if !cells
                    .first()
                    .is_some_and(|c| c.eq_ignore_ascii_case(locale))
                {
                    continue;
                }
                for (term, cell) in terms.iter().zip(cells.iter()).skip(1) {
                    if !cell.is_empty() && !matches!(*cell, "—" | "–" | "-") {
                        preferred.insert(term.clone(), (*cell).to_owned());
                    }
                }
            }
        }
    }
    preferred
}

/// `glossary-drift`: rows of a glossary term translated differently from the preferred form.
fn glossary_drift(entries: &[&Entry], preferred: &BTreeMap<String, String>) -> Vec<Finding> {
    if preferred.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in entries {
        let Some((term, want)) = preferred
            .iter()
            .find(|(term, _)| entry.row.source.eq_ignore_ascii_case(term))
        else {
            continue;
        };
        if entry.row.translation.trim() == want.trim() {
            continue;
        }
        out.push(Finding {
            file: entry.file.clone(),
            line: entry.row.line,
            english: entry.row.source.clone(),
            current: entry.row.translation.clone(),
            suggested: want.clone(),
            category: Category::GlossaryDrift,
            term: term.clone(),
            reason: format!("GLOSSARY.md prefers {want:?} for {term:?}"),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_only_sources_have_no_words() {
        for format in ["{n}", "%", "{0}: {1}", "…", "{name}", "100%", ""] {
            assert!(is_pure_format(format), "{format:?}");
        }
        for words in [
            "Open",
            "{n} files",
            "File {n}",
            "Save",
            "باز کردن",
            "{n} of {total} layers",
        ] {
            assert!(!is_pure_format(words), "{words:?}");
        }
    }

    #[test]
    fn english_keys_fold_the_clearly_synonymous() {
        for (a, b) in [
            ("Save", "save"),
            ("Save…", "Save"),
            ("Open {name}", "open {file}"),
            ("Color", "Colour"),
            ("Detail", "Details"),
            ("Blend Mode", "Blending Mode"),
            ("Distort", "Distortion"),
            ("Black & White", "Black and White"),
            ("Compare", "Comparison"),
        ] {
            assert_eq!(english_key(a), english_key(b), "{a:?} / {b:?}");
        }
        for (a, b) in [
            ("Save", "Save as…"),
            ("Open", "Close"),
            ("Active", "Enabled"),
            ("Crop", "Cut"),
        ] {
            assert_ne!(english_key(a), english_key(b), "{a:?} / {b:?}");
        }
    }

    #[test]
    fn glossary_tables_pin_target_forms_per_locale() {
        let glossary = "# Glossary\n\nA **Locale** is a language.\n\n| Locale | Diagram | Decorative Text |\n| --- | --- | --- |\n| de | Schema | Dekorativer Text |\n| fa | نمودار | متن تزئینی |\n";
        let fa = preferred_terms(glossary, "fa");
        assert_eq!(fa.get("diagram").map(String::as_str), Some("نمودار"));
        assert_eq!(
            fa.get("decorative text").map(String::as_str),
            Some("متن تزئینی")
        );
        assert!(
            preferred_terms(glossary, "fr").is_empty(),
            "no row, no pinned form"
        );
        assert!(
            preferred_terms("**Locale**: a language.\n", "fa").is_empty(),
            "prose pins nothing"
        );
    }
}
