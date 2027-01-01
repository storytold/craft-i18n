#!/usr/bin/env python3
"""Export DesignCraft's built-in Rust tables to `locales/<locale>/designcraft.tsv`.

python tools/export_designcraft.py ../designcraft --ref <source SHA> ja
python tools/export_designcraft.py ../designcraft --ref <source SHA> --check ja

Requires Git and rustc, which decodes the Rust string literals. A locale's rows are those of its own
table (`i18n/<module>.rs`), then its column of the shared table (`i18n/table.rs`) and of the shared
contexts (`i18n.rs`), in the app's lookup order. A blank row is untranslated and left out, and so is
one `common.tsv` translates alike. A row designcraft.tsv already has keeps its wording here.

`--check` writes nothing and fails on a row that is missing or reads differently here, so it also
finds the rows a later app change touched. Record the printed SHA in ATTRIBUTION.md.
"""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from export_texturecraft import output, read
from sync_app import render

ROOT = Path(__file__).resolve().parent.parent
SOURCES = 'crates/ui-egui/src'
# Locale: its name, the module of its own table and its column in the shared table (None: it has
# none). The app calls Simplified Chinese `zh`; its rows are `zh-hans` here, never `zh-hant`.
LOCALES = {
    'ja': ('日本語', 'ja', 3),
    'ko': ('한국어', 'ko', None),
    'zh-hans': ('简体中文', 'zh_hans', 4),
    'zh-hant': ('繁體中文', 'zh_hant', None),
}
# What the catalog checker refuses in a row; a tab separates its columns.
INVISIBLE = re.compile('[\\x00-\\x08\\x0a-\\x1f\\x7f-\\x9f\\ufeff]')
SHARED_CONTEXT = re.compile(r'^const CONTEXT: &\[.*?^\];$', re.M | re.S)
MAIN = r'''fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n") }
fn row(context: &str, source: &str, text: &str) {
    if !text.trim().is_empty() { println!("{}\t{}\t{}", esc(context), esc(source), esc(text)); }
}
fn main() {
'''


def app_rows(checkout, revision, locale):
    """The rows the app's built-in tables have for `locale`, {(context, source): text}, escaped."""
    _, module, column = LOCALES[locale]
    files = output('git', 'ls-tree', '--name-only', revision, f'{SOURCES}/i18n/', cwd=checkout).split()

    def source(path):
        return output('git', 'show', f'{revision}:{SOURCES}/{path}', cwd=checkout)

    with tempfile.TemporaryDirectory() as directory:
        temp = Path(directory)
        code, body = ['#![allow(dead_code)]', MAIN], []
        if f'{SOURCES}/i18n/{module}.rs' in files:
            text = source(f'i18n/{module}.rs')
            (temp / 'own.rs').write_text(text, encoding='utf-8')
            code.insert(1, 'mod own;')
            body.append('for (s, t) in own::TABLE { row("", s, t); }')
            if 'const CONTEXT:' in text:
                body.append('for (s, c, t) in own::CONTEXT { row(c, s, t); }')
        if column is not None:
            (temp / 'table.rs').write_text(source('i18n/table.rs'), encoding='utf-8')
            code[1:1] = ['mod table;', SHARED_CONTEXT.search(source('i18n.rs'))[0]]
            body.append(f'for (s, t) in table::TABLE {{ row("", s, t[{column}]); }}')
            body.append(f'for (s, c, t) in CONTEXT {{ row(c, s, t[{column}]); }}')
        if not body:
            raise ValueError(f'{locale}: the app has no built-in table at {revision}')
        (temp / 'main.rs').write_text('\n'.join(code + body + ['}']), encoding='utf-8')
        binary = temp / ('export.exe' if os.name == 'nt' else 'export')
        subprocess.run(['rustc', '--edition', '2021', str(temp / 'main.rs'), '-o', str(binary)], check=True)
        rows = {}
        for line in output(str(binary)).split('\n')[:-1]:
            context, text, translation = line.split('\t')
            rows.setdefault((context, text), translation)
        for (context, text), translation in rows.items():
            if bad := INVISIBLE.search(context + text + translation):
                raise ValueError(f'{locale}: invisible character {bad[0]!r} in the row for {text!r}')
        return rows


def export(root, locale, rows, check=False):
    """Write `rows` to the locale's designcraft.tsv unless `check`; returns those that don't
    resolve to the same text afterwards."""
    folder = root / 'locales' / locale
    path = folder / 'designcraft.tsv'
    shared, kept = read(folder / 'common.tsv'), read(path)
    if not check:
        kept = {key: text for key, text in rows.items() if shared.get(key) != text} | kept
        path.write_text(render(LOCALES[locale][0], locale, 'DesignCraft', kept), encoding='utf-8', newline='\n')
    here = shared | kept
    return [key for key, text in rows.items() if here.get(key) != text]


def main():
    """Export or check the locales named on the command line."""
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('checkout', type=Path)
    parser.add_argument('--ref', required=True)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('locales', nargs='+', choices=sorted(LOCALES))
    args = parser.parse_args()
    sha = output('git', 'rev-parse', '--verify', args.ref + '^{commit}', cwd=args.checkout).strip()
    failed = False
    for locale in args.locales:
        rows = app_rows(args.checkout, sha, locale)
        differ = export(ROOT, locale, rows, args.check)
        print(f'{locale}: {len(rows) - len(differ)} of {len(rows)} built-in rows read the same here')
        for context, source in differ:
            print(f'  differs: {context}\t{source}')
        failed |= bool(differ)
    print(f'Source: designcraft@{sha}')
    return int(args.check and failed)


if __name__ == '__main__':
    sys.exit(main())
