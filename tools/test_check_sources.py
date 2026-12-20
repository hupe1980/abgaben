"""Tests for check_sources.py, without the network: python3 tools/test_check_sources.py"""
import contextlib
import datetime
import io
import importlib.util
import pathlib
import unittest

HERE = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location("check_sources", HERE / "check_sources.py")
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)

RATES = "| x | [0.446](https://a.example/kwkg \"§ 26 KWKG, read 2026-12-11\") | [2.05](https://b.example/tax \"x\") |"
CHECKS = [("https://a.example/kwkg", ["Höhe von 0,446 ct/kWh"]), ("https://b.example/tax", ["20,50 Euro", "!Vorbehalt"])]


class Check(unittest.TestCase):
    def run_main(self, pages, rates=RATES, today=datetime.date(2026, 12, 11), argv=()):
        def fetch(address):
            if address not in pages:
                raise OSError("timed out")
            return pages[address]
        original = check.CHECKS
        check.CHECKS = CHECKS
        self.output = io.StringIO()
        try:
            with contextlib.redirect_stdout(self.output):
                return check.main(list(argv), fetch=fetch, today=today, rates=rates, pause=0)
        finally:
            check.CHECKS = original

    def pages(self, **changes):
        pages = {"https://a.example/kwkg": "in Höhe von 0,446 ct/kWh", "https://b.example/tax": "20,50 Euro je MWh"}
        pages.update(changes)
        return pages

    def test_all_as_held(self):
        self.assertEqual(self.run_main(self.pages()), 0)

    def test_an_unread_page_fails(self):
        pages = self.pages()
        del pages["https://b.example/tax"]
        self.assertEqual(self.run_main(pages), 1)
        self.assertIn("could not read  https://b.example/tax", self.output.getvalue())

    def test_a_changed_figure_fails(self):
        self.assertEqual(self.run_main(self.pages(**{"https://a.example/kwkg": "in Höhe von 0,500 ct/kWh"})), 1)
        self.assertIn("CHANGED         https://a.example/kwkg", self.output.getvalue())

    def test_a_reservation_that_comes_back_fails(self):
        self.assertEqual(self.run_main(self.pages(**{"https://b.example/tax": "20,50 Euro unter Vorbehalt"})), 1)

    def test_an_unwatched_address_fails_even_offline(self):
        rates = RATES + " [1](https://c.example/new \"x\") |"
        self.assertEqual(self.run_main({}, rates=rates, argv=["--offline"]), 1)
        self.assertIn("NOT WATCHED     https://c.example/new", self.output.getvalue())
        self.assertEqual(check.unwatched(rates, CHECKS), ["https://c.example/new"])

    def test_plain_http_fails(self):
        self.assertEqual(check.insecure("[1](http://c.example/x)", CHECKS), ["http://c.example/x"])

    def test_offline_reads_nothing(self):
        self.assertEqual(self.run_main({}, argv=["--offline"]), 0)

    def test_a_due_publication_fails_the_day_after(self):
        due = check.DUE[0][0]
        self.assertEqual(self.run_main(self.pages(), today=due), 0)
        self.assertEqual(self.run_main(self.pages(), today=due + datetime.timedelta(days=1)), 1)

    def test_a_pdf_is_searched_as_its_bytes(self):
        pdf = b"%PDF-1.7\n<</Contents(Drucksache 688/26\r)/RC(<?xml version=\"1.0\" ?><p>x</p>)>>\n\xe4"
        text = check.as_text(pdf)
        self.assertEqual(check.missing(text, [r"^%PDF", r"Drucksache 688/26"]), [])
        self.assertEqual(check.missing(check.as_text(b"%PDF-1.7 Drucksache 687/26"), [r"Drucksache 688/26"]),
                         [r"Drucksache 688/26"])

    def test_html_is_read_as_text(self):
        self.assertEqual(check.as_text("<p>65&nbsp;Euro</p><script>x</script>".encode()), " 65 Euro ")  # a no-break space is a space

    def test_the_real_page_is_fully_watched(self):
        rates = (HERE.parent / "RATES.md").read_text()
        self.assertGreater(len(check.rates_urls(rates)), 20)
        self.assertEqual(check.unwatched(rates), [])
        self.assertEqual(check.insecure(rates), [])


if __name__ == "__main__":
    unittest.main()
