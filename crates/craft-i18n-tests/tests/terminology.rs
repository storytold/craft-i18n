//! The terminology checker over small fixture trees: variant grouping, the rows it leaves out,
//! reverse conflicts and glossary drift.

use std::path::{Path, PathBuf};

use craft_i18n_tests::terminology::{Category, check};

const H: &str = "# Clean room: written from the plain meaning.\n";

/// A fresh tree under the test target directory holding `files` (path relative to the root).
fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    root
}

#[test]
fn reports_variants_conflicts_and_glossary_drift_but_skips_format_and_english() {
    let root = fixture(
        "terminology",
        &[
            (
                "locales/fa/common.tsv",
                &format!(
                    "{H}\tSave\tذخیره\n\tOpen\tباز کردن\n\tPercent\t%\n\t{{0}}\t{{0}}\n\tCancel\tCancel\n\tClose\tبستن\n\tDiagram\tدیاگرام\n"
                ),
            ),
            (
                "locales/fa/app.tsv",
                &format!("{H}\tSave\tثبت\n\tOpen\tباز کردن\n\tCancel\tلغو\n\tNear\tبستن\n"),
            ),
            ("locales/fa/wordcraft.tsv", &format!("{H}\tSave\tذخیره\n")),
            (
                "GLOSSARY.md",
                "| Locale | Diagram | Decorative Text |\n| --- | --- | --- |\n| fa | نمودار | متن تزئینی |\n",
            ),
        ],
    );
    let report = check(&root, "fa").unwrap();
    let by = |category: Category| {
        report
            .findings
            .iter()
            .filter(|f| f.category == category)
            .collect::<Vec<_>>()
    };

    let inconsistent = by(Category::InconsistentTerm);
    assert_eq!(inconsistent.len(), 1, "{:?}", report.findings);
    let save = inconsistent[0];
    assert_eq!(
        (
            save.english.as_str(),
            save.current.as_str(),
            save.suggested.as_str()
        ),
        ("Save", "ثبت", "ذخیره")
    );
    assert!(
        save.reason.contains("ذخیره")
            && save.reason.contains("common.tsv:2")
            && save.reason.contains("app.tsv:2"),
        "{}",
        save.reason
    );

    let conflicts = by(Category::ReverseConflict);
    assert_eq!(conflicts.len(), 1, "{:?}", report.findings);
    assert_eq!(
        (conflicts[0].english.as_str(), conflicts[0].current.as_str()),
        ("Near", "بستن")
    );

    let drift = by(Category::GlossaryDrift);
    assert_eq!(drift.len(), 1, "{:?}", report.findings);
    assert_eq!(
        (drift[0].english.as_str(), drift[0].suggested.as_str()),
        ("Diagram", "نمودار")
    );
    assert_eq!(report.glossary_terms, 2);

    let summary = report.summary();
    assert!(
        summary.contains("inconsistent-term: 1")
            && summary.contains("reverse-conflict: 1")
            && summary.contains("glossary-drift: 1"),
        "{summary}"
    );
    assert_eq!(
        report.jsonl().unwrap().lines().count(),
        report.findings.len()
    );
}

#[test]
fn a_context_is_part_of_the_grouping_key() {
    let root = fixture(
        "terminology-context",
        &[
            ("locales/fa/common.tsv", &format!("{H}menu\tOpen\tباز\n")),
            ("locales/fa/app.tsv", &format!("{H}\tOpen\tگشودن\n")),
        ],
    );
    let report = check(&root, "fa").unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
}

#[test]
fn a_missing_locale_is_an_error() {
    let root = fixture("terminology-missing", &[]);
    assert!(check(&root, "fa").is_err());
}
