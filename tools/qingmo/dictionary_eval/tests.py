"""转换与隔离边界的最小检查，不访问网络或个人输入数据。"""

import json
from pathlib import Path
import tempfile
import unittest
from .convert import canonical_rules, convert, parse_row
from .report import analyze
from .runner import isolated_destination, run


class EvaluationTests(unittest.TestCase):
    def test_runtime_folders_cannot_be_used_as_output_or_cache(self):
        for path in [Path.home()/"Library/Application Support/Qingmo/probe", Path.home()/"Library/Input Methods/Qingmo.app/Contents/probe"]:
            with self.assertRaises(ValueError):
                isolated_destination(path)

    def test_existing_outputs_are_rejected_before_build_or_network(self):
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaises(FileExistsError):
                run(Path(temporary), Path(temporary)/"cache")

    def test_spelling_columns_keep_only_pinyin_and_original_weight(self):
        canonical, _ = canonical_rules()
        self.assertEqual(parse_row("设计\tshe;yu;x ji;yu;y\t123\n", canonical), ("设计", "she ji", 123))
        self.assertEqual(parse_row("略\tlue;x\t0", canonical), ("略", "lve", 0))
        for bad in ["设计\t;yu\t1", "设计\tshe;y ji;y\t-1", "设计\tshe;y ji;y\t1.2"]:
            with self.assertRaises(ValueError):
                parse_row(bad, canonical)

    def test_first_source_priority_preserves_other_readings(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "a").write_text("# header\n---\nname: a\n...\n重\tzhong;x\t10\n重\tchong;y\t5\n", encoding="utf-8")
            (root / "b").write_text("...\n重\tzhong;x\t999\n略\tlue;x\t0\n", encoding="utf-8")
            output, stats = convert(root, root / "output", {"files":[{"path":"a"},{"path":"b"}]})
            rows = output.read_text(encoding="utf-8").splitlines()
            self.assertIn("重\tzhong\t10", rows)
            self.assertIn("重\tchong\t5", rows)
            self.assertIn("略\tlve\t0", rows)
            self.assertEqual(stats["entries"], 3)
            self.assertEqual(stats["tables"][1]["duplicates"], 1)

    def test_analysis_uses_all_candidates_and_does_not_score_ambiguous_inputs(self):
        case = {"id":"a","input":"ui","acceptable":["是"],"score_top1":False,"english":"UI","english_rank":5}
        values = ["时","事","实","使","UI","是"]
        row = {"input":"ui","all_texts":values,"query_ms":1.0,
               "candidates":[{"candidate":{"text":t,"kind":"English" if t=="UI" else "Chinese"}} for t in values]}
        result = analyze([case],[row])[0]
        self.assertFalse(result["scored"])
        self.assertEqual(result["rank"],6)
        self.assertTrue(result["regression_ok"])
        with self.assertRaises(ValueError):
            analyze([case],[])

    def test_symbols_and_page_tail_emoji_do_not_distort_language_ranks(self):
        case = {"id":"a","input":"ui","acceptable":["使"],"score_top1":True,"english":"UI","english_rank":5}
        values = ["是","🙂","时","事","使","UI"]
        row = {"input":"ui","all_texts":values,"query_ms":1.0,
               "candidates":[{"candidate":{"text":t,"kind":"Emoji" if t=="🙂" else "English" if t=="UI" else "Chinese"}} for t in values]}
        result = analyze([case],[row])[0]
        self.assertEqual(result["rank"],4)
        self.assertEqual(result["raw_rank"],5)
        self.assertTrue(result["regression_ok"])


if __name__ == "__main__":
    unittest.main()
