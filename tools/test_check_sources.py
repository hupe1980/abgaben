"""Tests for check_sources.py, without the network: python3 tools/test_check_sources.py"""
import contextlib
import datetime
import io
import importlib.util
import pathlib
import re
import unittest
import urllib.error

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
            if isinstance(pages[address], Exception):
                raise pages[address]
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
        self.assertIn("NO ANSWER       b.example: 1 pages not read", self.output.getvalue())

    def test_on_a_schedule_a_silent_host_is_a_warning_and_a_change_still_fails(self):
        pages = self.pages()
        del pages["https://b.example/tax"]
        self.assertEqual(self.run_main(pages, argv=["--silent-hosts-warn"]), 0)
        self.assertIn("::warning::b.example: 1 pages not read", self.output.getvalue())
        pages["https://a.example/kwkg"] = "in Höhe von 0,500 ct/kWh"
        self.assertEqual(self.run_main(pages, argv=["--silent-hosts-warn"]), 1)

    def test_a_page_a_host_refuses_always_fails(self):
        gone = urllib.error.HTTPError("https://b.example/tax", 404, "Not Found", None, None)
        self.addCleanup(gone.close)
        self.assertEqual(self.run_main(self.pages(**{"https://b.example/tax": gone}), argv=["--silent-hosts-warn"]), 1)
        self.assertIn("could not read  https://b.example/tax", self.output.getvalue())

    def test_a_silent_host_is_given_up_after_one_page(self):
        asked = []

        def fetch(address):
            asked.append(address)
            raise OSError("timed out")
        group = [("https://a.example/1", []), ("https://a.example/2", [])]
        self.assertEqual(check.read_host(group, fetch, 0), [])
        self.assertEqual(asked, ["https://a.example/1"])

    def test_an_amendment_fails_though_the_paragraph_reads_as_before(self):
        stand = next(patterns for address, patterns in check.CHECKS if "/stromstg/BJNR" in address)
        self.assertEqual(check.missing("Stand: Zuletzt geändert durch Art. 15 G v. 21.12.2026 I Nr. 393", stand), [])
        self.assertEqual(check.missing("Stand: Zuletzt geändert durch Art. 1 G v. 1.3.2027 I Nr. 50", stand), stand)
        never = next(patterns for address, patterns in check.CHECKS if "/ebev_2030/BJNR" in address)
        self.assertEqual(check.missing("Ausfertigungsdatum: 21.12.2022 Stand: Geändert", never), ["!Stand: "])

    def test_every_law_on_the_page_has_its_amendment_watched(self):
        def laws(addresses):
            return {address.split("/")[3] for address in addresses if address.startswith(check.LAW)}
        held = laws(check.rates_urls((HERE.parent / "RATES.md").read_text()))
        self.assertEqual(held | {"co2kostaufg"}, laws(address for address, _ in check.CHECKS if "/BJNR" in address))
        self.assertEqual(len(held), 8)

    def test_the_website_states_the_number_of_pages(self):
        site = (HERE.parent / "site/content/_index.md").read_text()
        stated = re.search(r'value = "(\d+)"\nlabel = "official pages', site)
        self.assertEqual(int(stated[1]), len(check.CHECKS))

    def test_a_changed_figure_fails(self):
        self.assertEqual(self.run_main(self.pages(**{"https://a.example/kwkg": "in Höhe von 0,500 ct/kWh"})), 1)
        self.assertIn("CHANGED         https://a.example/kwkg", self.output.getvalue())

    def test_next_years_figure_fails_the_day_it_appears(self):
        out = {
            "KWKG-Umlage-2027": ["KWKG-Umlage 2028"],
            "Offshore-Netzumlage-2027": ["Offshore Netzumlage 2028", "Offshore-Netzumlage 2028"],
            "Netznutzung-2027": ["Aufschlag für besondere Netznutzung 2028"],
            "kohlendioxidkostenaufteilungsgesetz_node.html": [
                "Im Zeitraum vom 01.01.2028 bis zum 31.12.2028 beträgt daher der maßgebliche Preis",
                "für Rechnungsstellungen im Kalenderjahr 2028",
            ],
        }
        for page, news in out.items():
            [patterns] = [patterns for address, patterns in check.CHECKS if address.endswith(page)]
            awaited = [pattern for pattern in patterns if str(check.NEXT) in pattern]
            self.assertTrue(awaited, page)
            for text in news:
                self.assertEqual(len(check.missing(text, awaited)), 1, text)
                self.assertEqual(check.missing(text.replace("2028", "2027"), awaited), [], text)

    def test_the_awaited_year_is_the_one_after_the_last_held(self):
        levies = (HERE.parent / "src/levies.rs").read_text()
        self.assertEqual(max(map(int, re.findall(r"\b(20\d\d) = ", levies))) + 1, check.NEXT)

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
        self.assertEqual(check.missing(check.as_text(b"%PDF-1.7\n<</RC(<p>x</p>)>>\n\xe4"), ["^%PDF", "<p>x</p>"]), [])
        self.assertEqual(check.missing(check.as_text(b"<html>moved</html>"), ["^%PDF"]), ["^%PDF"])

    def test_html_is_read_as_text(self):
        self.assertEqual(check.as_text("<p>65&nbsp;Euro</p><script>x</script>".encode()), " 65 Euro ")  # a no-break space is a space

    def test_the_real_page_is_fully_watched(self):
        rates = (HERE.parent / "RATES.md").read_text()
        self.assertGreater(len(check.rates_urls(rates)), 20)
        self.assertEqual(check.unwatched(rates), [])
        self.assertEqual(check.insecure(rates), [])


if __name__ == "__main__":
    unittest.main()
