//! The checker run over this repository's `locales/`, and over small fixture trees.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use craft_i18n_tests::tree::{check_tree, coverage, shown_texts};

const H: &str = "# Clean room: written from the plain meaning.\n";
/// The row every locale needs for its language picker.
const NAME: &str = "@id\tlanguage.name\tNom\n";
/// A regional locale names itself differently from its base.
const NAME_REGION: &str = "@id\tlanguage.name\tNom (région)\n";

#[test]
fn repository_catalogs_pass() {
    assert_eq!(
        check_tree(&craft_i18n_tests::repo_root()),
        Vec::<String>::new()
    );
}

/// VectorCraft's graph tools sit side by side in one toolbar group, so each needs a name of its own
/// in every language. The names compared are the ones the app shows, so a shared row, a row of the
/// base language and the English fallback count too.
#[test]
fn vectorcraft_graph_tools_have_different_names() {
    const TOOLS: [&str; 9] = [
        "Column Graph Tool",
        "Stacked Column Graph Tool",
        "Bar Graph Tool",
        "Stacked Bar Graph Tool",
        "Line Graph Tool",
        "Area Graph Tool",
        "Scatter Graph Tool",
        "Pie Graph Tool",
        "Radar Graph Tool",
    ];
    let mut translated = 0;
    let shown = shown_texts(&craft_i18n_tests::repo_root(), "vectorcraft", &TOOLS).unwrap();
    for (locale, texts) in &shown {
        let mut names = BTreeMap::new();
        for (tool, name) in TOOLS.into_iter().zip(texts) {
            // Space at either end doesn't show in the toolbar.
            let name = name.trim();
            translated += usize::from(name != tool);
            if let Some(other) = names.insert(name, tool) {
                panic!("{locale}: {other} and {tool} are both {name}");
            }
        }
    }
    assert!(translated > 0, "no catalog translates a graph tool");
}

/// Each source text is found at a different step of the lookup, and a row of an earlier step wins
/// over the later ones. Another app's row, a row with a context and, for a script, the plain
/// language's row are never shown.
#[test]
fn shown_texts_follow_the_lookup_order() {
    let pt_common = format!("{H}{NAME}\tOne\tpt 1\n\tTwo\tpt 2\n\tThree\tpt 3\n\tFour\tpt 4\n");
    let pt_app = format!("{H}\tOne\tpt app 1\n\tTwo\tpt app 2\n\tThree\tpt app 3\n");
    let br_common = format!("{H}{NAME_REGION}\tOne\tbr 1\n\tTwo\tbr 2\nlabel\tFive\tbr 5\n");
    let br_app = format!("{H}\tOne\tbr app 1\n");
    let other_app = format!("{H}\tFive\tother 5\n");
    let sr = format!("{H}{NAME}\tOne\tsr 1\n");
    let root = fixture(
        "shown-texts",
        &[
            ("locales/pt/common.tsv", &pt_common),
            ("locales/pt/vectorcraft.tsv", &pt_app),
            ("locales/pt-br/common.tsv", &br_common),
            ("locales/pt-br/vectorcraft.tsv", &br_app),
            ("locales/pt-br/wordcraft.tsv", &other_app),
            ("locales/sr/common.tsv", &sr),
            ("locales/sr-latn/common.tsv", &format!("{H}{NAME}")),
        ],
    );
    let sources = ["One", "Two", "Three", "Four", "Five"];
    let expected = [
        ("pt", ["pt app 1", "pt app 2", "pt app 3", "pt 4", "Five"]),
        ("pt-br", ["br app 1", "br 2", "pt app 3", "pt 4", "Five"]),
        ("sr", ["sr 1", "Two", "Three", "Four", "Five"]),
        ("sr-latn", sources),
    ]
    .map(|(locale, texts)| (locale.to_owned(), texts.map(str::to_owned).to_vec()));
    assert_eq!(
        shown_texts(&root, "vectorcraft", &sources),
        Ok(BTreeMap::from(expected))
    );
}

/// A tree without `locales/` has no locales; a `locales` that can't be listed is an error.
#[test]
fn shown_texts_need_a_readable_locales_dir() {
    let none = fixture("shown-texts-none", &[("README.md", "")]);
    assert_eq!(
        shown_texts(&none, "vectorcraft", &["One"]),
        Ok(BTreeMap::new())
    );
    let file = fixture("shown-texts-file", &[("locales", "")]);
    let error = shown_texts(&file, "vectorcraft", &["One"]).unwrap_err();
    assert!(error.starts_with("locales: "), "{error}");
}

/// Prints the coverage report (`cargo test coverage_report -- --nocapture`); never fails.
#[test]
fn coverage_report() {
    for line in coverage(&craft_i18n_tests::repo_root()) {
        println!("{line}");
    }
}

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

fn assert_problems(name: &str, files: &[(&str, &str)], expected: &[&str]) {
    let problems = check_tree(&fixture(name, files));
    assert_eq!(problems.len(), expected.len(), "{problems:?}");
    for (problem, prefix) in problems.iter().zip(expected) {
        assert!(problem.starts_with(prefix), "{problem:?} vs {prefix:?}");
    }
}

#[test]
fn clean_tree_passes() {
    let common = format!("{H}{NAME}\tSave\tEnregistrer\n");
    let app = format!("{H}\tSave\tSauvegarder\n");
    assert_problems(
        "clean",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/fr/wordcraft.tsv", &app),
            ("locales/fr/.DS_Store", ""),
        ],
        &[],
    );
}

#[test]
fn draft_list_entry_needs_its_catalog_row() {
    let common = format!("{H}{NAME}\tSave\tEnregistrer\n");
    let app = format!("{H}\tSave\tSauvegarder\n\tPlay\tJouer\n");
    assert_problems(
        "drafts",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/fr/anicraft.tsv", &app),
            (
                "drafts/fr/common.tsv",
                "# Drafts\n\tSave\n\tOpen\n\tSave\n@id\tlanguage.name\n",
            ),
            ("drafts/fr/anicraft.tsv", "\tPlay\n\tSave\n"),
            ("drafts/fr/cadcraft.tsv", "\tPlay\n"),
        ],
        &[
            "drafts/fr/anicraft.tsv: line 2: an override",
            "drafts/fr/cadcraft.tsv: line 1: no such row",
            "drafts/fr/common.tsv: line 3: no such row",
            "drafts/fr/common.tsv: line 4: listed twice",
            "drafts/fr/common.tsv: line 5: an @id row",
        ],
    );
}

#[test]
fn bad_row_names_file_and_line() {
    let common = format!("{H}{NAME}\tSave\n");
    assert_problems(
        "bad-row",
        &[("locales/fr/common.tsv", &common)],
        &["locales/fr/common.tsv: line 3:"],
    );
}

#[test]
fn bad_locale_name() {
    assert_problems(
        "bad-locale",
        &[("locales/pt_BR/common.tsv", H)],
        &["locales/pt_BR:"],
    );
}

#[test]
fn stray_file() {
    let named = format!("{H}{NAME}");
    assert_problems(
        "stray",
        &[
            ("locales/fr/common.tsv", &named),
            ("locales/fr/common.ftl", ""),
        ],
        &["locales/fr/common.ftl:"],
    );
}

#[test]
fn bad_app_file_name() {
    let named = format!("{H}{NAME}");
    assert_problems(
        "bad-app",
        &[
            ("locales/fr/common.tsv", &named),
            ("locales/fr/Word_Craft.tsv", H),
        ],
        &["locales/fr/Word_Craft.tsv:"],
    );
}

#[test]
fn missing_clean_room_rule() {
    assert_problems(
        "no-clean-room",
        &[(
            "locales/fr/common.tsv",
            &format!("{NAME}\tSave\tEnregistrer\n"),
        )],
        &["locales/fr/common.tsv:"],
    );
}

#[test]
fn redundant_override() {
    let same = format!("{H}\tSave\tEnregistrer\n");
    let common = format!("{same}{NAME}");
    assert_problems(
        "redundant",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/fr/wordcraft.tsv", &same),
        ],
        &["locales/fr/wordcraft.tsv: line 2:"],
    );
}

#[test]
fn plural_count_by_locale() {
    let common = format!("{H}{NAME}@plural\t{{n}} a|{{n}} b\t{{n}} x|{{n}} y\n");
    assert_problems(
        "plural-ja",
        &[("locales/ja/common.tsv", &common)],
        &["locales/ja/common.tsv: line 3:"],
    );
}

/// A language with no plural rules (Klingon) passes, but its `@plural` rows don't.
#[test]
fn no_plural_rules_rejects_only_plural_rows() {
    let common = format!("{H}{NAME}\tSave\tpol\n@plural\t{{n}} a|{{n}} b\t{{n}} x\n");
    assert_problems(
        "plural-tlh",
        &[("locales/tlh/common.tsv", &common)],
        &["locales/tlh/common.tsv: line 4:"],
    );
}

#[test]
fn msg_templates_one_good_two_bad() {
    // Good: literal text around a placeholder. Bad: no literal text; two placeholders in a row.
    let common = format!(
        "{H}{NAME}@msg\tCouldn't open {{name}}\tImpossible d'ouvrir {{name}}\n@msg\t{{x}}\t{{x}}\n@msg\tOpen {{a}}{{b}}\tOuvrir {{a}}{{b}}\n"
    );
    assert_problems(
        "msg-templates",
        &[("locales/fr/common.tsv", &common)],
        &[
            "locales/fr/common.tsv: line 4:",
            "locales/fr/common.tsv: line 5:",
        ],
    );
}

#[test]
fn redundant_regional_row() {
    let es = format!("{H}{NAME}\tSave\tGuardar\n\tOpen\tAbrir\n");
    let mx = format!("{H}{NAME_REGION}\tSave\tGuardar\n\tOpen\tAbrir ahora\n");
    assert_problems(
        "regional",
        &[
            ("locales/es/common.tsv", &es),
            ("locales/es-mx/common.tsv", &mx),
        ],
        &["locales/es-mx/common.tsv: \"\" \"Save\": same translation as es"],
    );
}

#[test]
fn regional_app_row_compares_with_base_app_then_shared() {
    let common = format!("{H}{NAME}\tSave\tGuardar\n");
    let es_app = format!("{H}\tSave\tSalvar\n");
    // In wordcraft the base's app row wins: this row, equal to the shared one, is not redundant.
    let mx_differs = format!("{H}\tSave\tGuardar\n");
    // In pdfcraft the base has no app row, so the shared one decides: redundant.
    let mx_same = format!("{H}\tSave\tGuardar\n");
    let mx_common = format!("{H}{NAME_REGION}");
    assert_problems(
        "regional-app",
        &[
            ("locales/es/common.tsv", &common),
            ("locales/es/wordcraft.tsv", &es_app),
            ("locales/es-mx/common.tsv", &mx_common),
            ("locales/es-mx/wordcraft.tsv", &mx_differs),
            ("locales/es-mx/pdfcraft.tsv", &mx_same),
        ],
        &["locales/es-mx/pdfcraft.tsv: \"\" \"Save\": same translation as es"],
    );
}

#[test]
fn script_and_baseless_locales_have_no_regional_check() {
    // `sr-latn` is a script, `pt-br` has no `pt/` here: rows equal to another locale's stay.
    let row = format!("{H}{NAME}\tSave\tSacuvaj\n");
    assert_problems(
        "script",
        &[
            ("locales/sr/common.tsv", &row),
            ("locales/sr-latn/common.tsv", &row),
            ("locales/pt-br/common.tsv", &row),
        ],
        &[],
    );
}

/// The names are compared as the app shows them: a shared row against an app row (`fr`), a row
/// against the English text of an untranslated tool (`de`), and a regional row against a row of the
/// base language (`es-mx`). A third tool can't take the name that two names of one tool share.
#[test]
fn two_tools_with_one_name() {
    let fr_common = format!(
        "{H}{NAME}\tZoom Tool\tOutil Échelle\n\tCrop Tool\tOutil Cadre\n\tFrame Tool\tOutil Cadre\n"
    );
    // The space at the end doesn't tell the tools apart.
    let fr_app = format!("{H}\tScale Tool\tOutil Échelle \n");
    let de_app = format!("{H}{NAME}\tScale Tool\tZoom Tool\n");
    let es_common = format!(
        "{H}{NAME}\tZoom Tool\tLupa\n\tSelect Tool\tSelección\n\tSelection Tool\tSelección\n"
    );
    let mx_app = format!("{H}{NAME_REGION}\tScale Tool\tLupa\n\tLasso Tool\tSelección\n");
    assert_problems(
        "tool-names",
        &[
            ("locales/fr/common.tsv", &fr_common),
            ("locales/fr/vectorcraft.tsv", &fr_app),
            ("locales/de/vectorcraft.tsv", &de_app),
            ("locales/es/common.tsv", &es_common),
            ("locales/es-mx/vectorcraft.tsv", &mx_app),
        ],
        &[
            "locales/de: \"Scale Tool\", \"Zoom Tool\" have the same name \"Zoom Tool\" in vectorcraft;",
            "locales/es-mx: \"Lasso Tool\", \"Select Tool\", \"Selection Tool\" have the same name \"Selección\" in vectorcraft;",
            "locales/es-mx: \"Scale Tool\", \"Zoom Tool\" have the same name \"Lupa\" in vectorcraft;",
            "locales/fr: \"Crop Tool\", \"Frame Tool\" have the same name \"Outil Cadre\" in common.tsv, vectorcraft;",
            "locales/fr: \"Scale Tool\", \"Zoom Tool\" have the same name \"Outil Échelle\" in vectorcraft;",
        ],
    );
}

/// One tool under two English names, tools of different apps, a row with a context and texts that
/// name no tool may have equal translations.
#[test]
fn equal_translations_that_are_not_two_tools() {
    let common = format!(
        "{H}{NAME}\tSelect Tool\tOutil Sélection\n\tSelection Tool\tOutil Sélection\n\tMove Tool\tOutil Main\nmenu\tHand Tool\tOutil Main\n\tScale\tÉchelle\n\tZoom\tÉchelle\n"
    );
    let vector = format!("{H}\tScale Tool\tOutil Échelle\n");
    let pdf = format!("{H}\tZoom Tool\tOutil Échelle\n");
    assert_problems(
        "tool-names-allowed",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/fr/vectorcraft.tsv", &vector),
            ("locales/fr/pdfcraft.tsv", &pdf),
        ],
        &[],
    );
}

/// DesignCraft has no Eraser Tool, so its Erase Tool may take the name of the shared one. An app
/// that has both tools needs two names, and so does DesignCraft once its own catalog names both.
#[test]
fn a_shared_tool_that_an_app_does_not_have() {
    let common = format!("{H}{NAME}\tEraser Tool\tOutil Gomme\n");
    let erase = format!("{H}\tErase Tool\tOutil Gomme\n");
    assert_problems(
        "tool-not-in-app",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/fr/designcraft.tsv", &erase),
            ("locales/fr/photocraft.tsv", &erase),
        ],
        &[
            "locales/fr: \"Erase Tool\", \"Eraser Tool\" have the same name \"Outil Gomme\" in photocraft;",
        ],
    );

    let both = format!("{H}{NAME}\tErase Tool\tGumka\n\tEraser Tool\tGumka\n");
    assert_problems(
        "tool-in-app-after-all",
        &[
            ("locales/fr/common.tsv", &common),
            ("locales/pl/designcraft.tsv", &both),
        ],
        &[
            "locales/pl: \"Erase Tool\", \"Eraser Tool\" have the same name \"Gumka\" in designcraft;",
        ],
    );
}

#[test]
fn missing_language_name() {
    let named = format!("{H}{NAME}\tSave\tEnregistrer\n");
    let unnamed = format!("{H}\tSave\tSpeichern\n");
    let app_named = format!("{H}{NAME}");
    assert_problems(
        "language-name",
        &[
            ("locales/fr/common.tsv", &named),
            ("locales/de/common.tsv", &unnamed),
            ("locales/it/wordcraft.tsv", &app_named),
        ],
        &["locales/de:"],
    );
}

#[test]
fn no_locales_dir() {
    assert_problems("empty", &[], &[]);
}

#[test]
fn coverage_counts_rows_against_largest_locale() {
    let fr = format!("{H}\tSave\tEnregistrer\n\tUndo\tAnnuler\n");
    let de = format!("{H}\tSave\tSpeichern\n");
    let report = coverage(&fixture(
        "coverage",
        &[
            ("locales/fr/common.tsv", &fr),
            ("locales/de/common.tsv", &de),
        ],
    ));
    assert!(
        report.contains(&"de/common.tsv: 1/2".to_owned()),
        "{report:?}"
    );
    assert!(
        report.contains(&"fr/common.tsv: 2/2".to_owned()),
        "{report:?}"
    );
}
