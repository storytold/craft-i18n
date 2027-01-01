import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import export_designcraft as export

FILES = {
    'i18n/ja.rs': r'''pub(super) const TABLE: &[(&str, &str)] = &[("Open\n\"it\"", "開く\n\u{300c}it\u{300d}"), ("Skew:", ""), ("File", "ファ\u{2028}イル")];
pub(super) const CONTEXT: &[(&str, &str, &str)] = &[("Columns:", "grid", "列:")];''',
    'i18n/table.rs': '''pub(super) const TABLE: &[(&str, [&str; 5])] = &[("Skew:", ["", "", "", "傾き:", "倾斜："]), ("File", ["", "", "", "古\\u{85}い", "文件"])];''',
    'i18n.rs': '''fn before() {}
const CONTEXT: &[(&str, &str, [&str; 5])] = &[
    ("Number:", "count", ["", "", "", "数:", "数量："]),
];
fn after() {}''',
}


class ExportTests(unittest.TestCase):
    def rows(self, locale):
        """`app_rows` for a checkout holding FILES, with the real compiler."""
        real = export.output

        def output(*args, cwd=None):
            if args[:2] == ('git', 'ls-tree'):
                return '\n'.join(f'{export.SOURCES}/{path}' for path in FILES)
            if args[:2] == ('git', 'show'):
                return FILES[args[2].split(f':{export.SOURCES}/')[1]]
            return real(*args, cwd=cwd)

        with patch.object(export, 'output', side_effect=output):
            return export.app_rows(Path('.'), 'fixture', locale)

    def test_own_table_wins_and_blank_rows_fall_to_the_shared_column(self):
        self.assertEqual(self.rows('ja'), {
            ('', r'Open\n"it"'): r'開く\n「it」', ('', 'File'): 'ファ\u2028イル', ('', 'Skew:'): '傾き:',
            ('grid', 'Columns:'): '列:', ('count', 'Number:'): '数:',
        })

    def test_the_apps_chinese_column_is_simplified_only(self):
        self.assertEqual(self.rows('zh-hans')[('', 'File')], '文件')
        with self.assertRaisesRegex(ValueError, 'no built-in table'):
            self.rows('zh-hant')

    def test_a_row_the_checker_would_refuse_stops_the_export(self):
        with patch.dict(FILES, {'i18n/ja.rs': FILES['i18n/ja.rs'].replace('2028', '85')}):
            with self.assertRaisesRegex(ValueError, 'invisible character'):
                self.rows('ja')

    def test_export_leaves_out_shared_rows_and_keeps_the_wording_here(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory) / 'locales' / 'ja'
            folder.mkdir(parents=True)
            (folder / 'common.tsv').write_text('\tSave\t保存\n\tType\t種類\n', encoding='utf-8')
            (folder / 'designcraft.tsv').write_text('\tMax:\t上限:\n', encoding='utf-8')
            rows = {('', 'Save'): '保存', ('', 'Type'): '書式', ('', 'Max:'): '最大:'}
            self.assertEqual(export.export(Path(directory), 'ja', rows, check=True), [('', 'Type'), ('', 'Max:')])
            self.assertEqual(export.export(Path(directory), 'ja', rows), [('', 'Max:')])
            self.assertEqual(export.read(folder / 'designcraft.tsv'), {('', 'Type'): '書式', ('', 'Max:'): '上限:'})
