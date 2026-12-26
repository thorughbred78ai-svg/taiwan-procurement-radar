#!/usr/bin/env python3
"""Offline unit tests for telegram/bot.py formatting. Creator: HHHuang. MIT."""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(__file__))
import bot


class FmtTest(unittest.TestCase):
    def test_info(self):
        s = bot.fmt_info({"latest_data_time": "2026-12-24", "notice_count": 14802702})
        self.assertIn("2026-12-24", s)
        self.assertIn("web.pcc.gov.tw", s)

    def test_records_flags_hint_only(self):
        s = bot.fmt_records([{"notice_type": "決標公告", "title": "工程",
                              "unit_name": "機關", "award_amount": 100,
                              "flags": ["single_company_in_notice"]}])
        self.assertIn("single_company_in_notice", s)

    def test_records_empty_cannot_judge(self):
        self.assertIn("無法判讀", bot.fmt_records([]))

    def test_match(self):
        s = bot.fmt_match({"matches": [{"rule_name": "r", "count": 0, "records": []}]})
        self.assertIn("符合 0 筆", s)


if __name__ == "__main__":
    unittest.main()
