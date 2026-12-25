#!/usr/bin/env python3
"""Read the official pages again and compare them with the figures in this crate.

    python3 -I tools/check_sources.py            # read every page; needs the network
    python3 -I tools/check_sources.py --offline  # only: is every address on RATES.md watched, and over https?
    python3 -I tools/check_sources.py --silent-hosts-warn  # on a schedule: a host that answers nothing is a warning

Exit code 1 means: a page no longer shows a figure the crate holds or already shows the next year's, a law was amended
since it was read, a page could not be read, an address of RATES.md is not watched, or a publication is due. Read the page, then change the
crate by hand; this script never changes a file. Standard library only.
"""
import concurrent.futures
import datetime
import html
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

TSO = "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/"
LAW = "https://www.gesetze-im-internet.de/"
GRID_USE = TSO + "Sonstige-Umlagen/Aufschlag-für-besondere-Netznutzung-19-StromNEV-Umlage/Übersicht-Aufschlag-für-besondere-Netznutzung/"


def url(address):
    """The address as the crate writes it: percent-encoded, ready to open."""
    return urllib.parse.quote(address, safe=":/")


def grid_use(year):
    return url(GRID_USE + (f"-19-StromNEV-Umlage-{year}" if year < 2025 else f"Aufschlag-für-besondere-Netznutzung-{year}"))


# The first year not held. A page of the last year that mentions it means: the next figures are out, read them.
NEXT = 2028


def until_next(year, name):
    return [f"!{name}[ -]{NEXT}"] if year == NEXT - 1 else []


# (address, patterns). A pattern starting with "!" must NOT appear.
CHECKS = [(url(TSO + f"KWKG/KWKG-Umlage/KWKG-Umlagen-Übersicht/KWKG-Umlage-{y}"),
           [rf"Höhe von {v} ct/kWh"] + until_next(y, "KWKG-Umlage")) for y, v in
          [(2023, "0,357"), (2024, "0,275"), (2025, "0,277"), (2026, "0,446"), (2027, "0,451")]]
CHECKS += [(url(TSO + f"Sonstige-Umlagen/Offshore-Netzumlage/Offshore-Netzumlagen-Übersicht/Offshore-Netzumlage-{y}"),
            [rf"Höhe von {v} ct/kWh"] + until_next(y, "Offshore[ -]Netzumlage")) for y, v in
           [(2023, "0,591"), (2024, "0,656"), (2025, "0,816"), (2026, "0,941"), (2027, "1,143")]]
CHECKS += [(grid_use(y), [rf"{y} {v} ct/kWh 0,050 ct/kWh 0,025 ct/kWh 0,000 ct/kWh"] + extra
            + until_next(y, "Aufschlag für besondere Netznutzung")) for y, v, extra in
           [(2023, "0,417", []), (2024, "0,643", []), (2025, "1,558", []), (2026, "1,559", []),
            (2027, "2,027", ["!Vorbehalt", "!Rechtssicherheit"])]]
CHECKS += [
    # The final 2027 tariffs include the federal grant the 2027 surcharge depended on.
    (url("https://www.netztransparenz.de/de-de/Über-uns/Netzentgelte"),
     ["Finale bundeseinheitliche Netznutzungsentgelte 2027", "Zuschuss in Höhe von 5,525 Milliarden Euro"]),
    (LAW + "stromstg/__3.html", ["20,50 Euro für eine Megawattstunde"]),
    # § 16 StromStG for 2027. The Gazette's page states the MD5 of its PDF: this is the one that was read.
    ("https://www.recht.bund.de/bgbl/1/2026/393/VO.html", [
        "Haushaltsbegleitgesetz 2027 BGBl. 2026 I Nr. 393 vom 21.12.2026", "8481d2f477f4655739f2052f175f5ab9",
    ]),
    ("https://www.recht.bund.de/bgbl/1/2026/393/regelungstext.pdf?__blob=publicationFile", ["^%PDF"]),
    (LAW + "stromstg/__9.html", ["11,42 Euro für eine Megawattstunde", "0,50 Euro für eine Megawattstunde"]),
    (LAW + "energiestg/__2.html", [
        "mit einem Schwefelgehalt von höchstens 50 mg/kg 61,35 EUR",
        "1 MWh Erdgas und 1 MWh gasförmige Kohlenwasserstoffe 5,50 EUR",
        "1 000 kg Flüssiggase 60,60 EUR",
    ]),
    (LAW + "kav/__2.html", [
        "0,61 Cent.*1,32 Cent.*1,59 Cent.*1,99 Cent.*2,39 Cent",
        "0,51 Cent.*0,61 Cent.*0,77 Cent.*0,93 Cent",
        "0,22 Cent.*0,27 Cent.*0,33 Cent.*0,40 Cent",
        "bei Strom 0,11 Cent.*bei Gas 0,03 Cent",
    ]),
    (LAW + "behg/__10.html", [
        "2021: 25 Euro.*2022: 30 Euro.*2023: 30 Euro.*2024: 45 Euro.*2025: 55 Euro",
        "Jahre 2026 und 2027 wird ein Preiskorridor mit einem Mindestpreis von 55 Euro .* Höchstpreis von 65 Euro",
    ]),
    (LAW + "behv/__14.html", [
        "im Jahr 2026 zu einem Überschussmengenpreis von 68 Euro",
        "im Jahr 2027 zu einem Überschussmengenpreis von 71 Euro",
    ]),
    (LAW + "behv/__15.html", [
        "für das Jahr 2026 zu einem Nachkaufmengenpreis von 70 Euro",
        "für das Jahr 2027 zu einem Nachkaufmengenpreis von 73 Euro",
    ]),
    ("https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/verkauf-versteigerung_node.html", [
        "in den insgesamt elf Versteigerungsterminen entsprach stets dem Höchstpreis im Preiskorridor in Höhe von 65 Euro",
    ]),
    ("https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/Kohlendioxidkostenaufteilungsgesetz/"
     "kohlendioxidkostenaufteilungsgesetz_node.html", [
        "Im Zeitraum vom 01.01.2027 bis zum 31.12.2027 beträgt daher der maßgebliche Preis je Emissionszertifikat: 65 Euro",
        # Bills issued in a year take the average of the year before; the page once writes it "202 4".
    ] + [rf"für Rechnungsstellungen im Kalenderjahr {y} .{{0,330}}Zertifikatepreis 202 ?{y - 2021} betrug {v} Euro"
         for y, v in [(2023, "80,40"), (2024, "83,68"), (2025, "65,01"), (2026, "73,86"), (2027, "80,63")]]
     + [rf"!31\.12\.{NEXT} beträgt", f"!Rechnungsstellungen im Kalenderjahr {NEXT}"]),
    (LAW + "co2kostaufg/__4.html", [
        "bis einschließlich zum Jahr 2025 dem Festpreis",
        "im Jahr 2026: Dem Mittelwert des Preiskorridors",
        "ab dem Jahr 2027: Dem Durchschnittspreis der Versteigerungen .* vom 1. Juli bis zum 30. November",
    ]),
    (LAW + "ebev_2022/anlage_1.html", [
        r"Heizöl EL\) .{0,120}?Dichte: 0,845 t/1000 l 42,8 GJ/t 0,074 t CO 2 /GJ",
        r"Flüssiggas zu Heizzwecken .{0,120}?45,7 GJ/t 0,0663 t CO 2 /GJ",
        r"Erdgas .{0,120}?3,2508 GJ/MWh 1 GJ/GJ 0,056 t CO 2 /GJ",
    ]),
    (LAW + "ebev_2030/anlage_2.html", [
        r"Heizöl EL\) .{0,120}?Dichte: 0,845 t/1000 l 42,8 GJ/t 0,074 t CO 2 /GJ",
        r"Flüssiggas zu Heizzwecken .{0,120}?46,0 GJ/t 0,0655 t CO 2 /GJ",
        r"Erdgas .{0,120}?3,2508 GJ/MWh 1 GJ/GJ 0,0558 t CO 2 /GJ",
    ]),
]

# The last amendment of each law when it was read. An amendment can change a figure elsewhere in the law: § 16 StromStG
# set the rate of 2027 while § 3 still read 20.50 EUR. Read the amendment, then write it down here.
CHECKS += [(LAW + page, patterns) for page, patterns in [
    ("stromstg/BJNR037810999.html", [r"Stand: Zuletzt geändert durch Art\. 15 G v\. 21\.12\.2026 I Nr\. 393"]),
    ("energiestg/BJNR153410006.html", [r"Stand: Zuletzt geändert durch Art\. 11 G v\. 25\.9\.2026 I Nr\. 275"]),
    ("kav/BJNR000120992.html", [r"Stand: Zuletzt geändert durch Art\. 8 G v\. 18\.12\.2025 I Nr\. 347"]),
    ("behg/BJNR272800019.html", [r"Stand: Zuletzt geändert durch Art\. 1 G v\. 30\.11\.2026 I Nr\. 359"]),
    ("behv/BJNR302600020.html", [r"Stand: Zuletzt geändert durch Art\. 2 G v\. 30\.11\.2026 I Nr\. 359"]),
    ("co2kostaufg/BJNR215400022.html", [r"Stand: Geändert durch Art\. 5 G v\. 23\.7\.2026 I Nr\. 226"]),
    ("ebev_2022/BJNR301600020.html", [r"Stand: Geändert durch Art\. 2 V v\. 20\.2\.2023 I Nr\. 47"]),
    ("ebev_2030/BJNR286800022.html", [r"Ausfertigungsdatum: 21\.12\.2022", "!Stand: "]),  # never amended
]]

# Publications the crate waits for. After the day, the full run fails until the entry is replaced by a check.
DUE = [
    (datetime.date(2027, 10, 26), "the levies for 2028", TSO),
    (datetime.date(2027, 12, 1), "the taxes for 2028: read StromStG, EnergieStG and BEHG again", LAW),
    (datetime.date(2027, 12, 18), "the CO₂ price for sharing costs in 2028, and the auction result of 2027",
     "https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/verkauf-versteigerung_node.html"),
    (datetime.date(2028, 3, 31), "the CO₂ price for network heat billed in 2028 (often out in December)",
     "https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/Kohlendioxidkostenaufteilungsgesetz/"
     "kohlendioxidkostenaufteilungsgesetz_node.html"),
]


def rates_urls(page):
    """Every address RATES.md links a figure to."""
    return set(re.findall(r"\]\((https?://[^ )]+)", page))


def unwatched(page, checks=None):
    watched = {address for address, _ in (checks or CHECKS)}
    return sorted(rates_urls(page) - watched)


def insecure(page, checks=None):
    addresses = {address for address, _ in (checks or CHECKS)} | rates_urls(page)
    return sorted(address for address in addresses if not address.startswith("https://"))


def overdue(today, due=None):
    return [(day, what, where) for day, what, where in (due or DUE) if today > day]


def read(address, attempts=3):
    """The page as plain text. Some servers drop a connection now and then: try again before giving up. An HTTP
    error is an answer: the page is gone or refused, and asking again would not help."""
    for attempt in range(attempts):
        try:
            return read_once(address)
        except urllib.error.HTTPError:
            raise
        except OSError:
            if attempt == attempts - 1:
                raise
            time.sleep(5 * (attempt + 1))


def read_once(address):
    request = urllib.request.Request(address, headers={
        "User-Agent": "Mozilla/5.0 (X11; Linux x86_64)", "Accept": "text/html", "Accept-Language": "de"})
    with urllib.request.urlopen(request, timeout=30) as response:
        final = urllib.parse.urlsplit(response.url)
        if final.scheme != "https" or final.netloc != urllib.parse.urlsplit(address).netloc:
            raise OSError(f"redirected to {response.url}")
        raw = response.read()
    return as_text(raw)


def as_text(raw):
    """HTML as plain text; a PDF as its bytes, searched as they are (tags would cut through its dictionaries)."""
    if raw.startswith(b"%PDF"):
        return raw.decode("latin-1")
    try:
        page = raw.decode("utf-8")
    except UnicodeDecodeError:
        page = raw.decode("latin-1")
    page = re.sub(r"<(script|style).*?</\1>", " ", page, flags=re.S | re.I)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", page)))


def missing(page, patterns):
    """The patterns the page does not satisfy: absent ones, or present ones marked with "!"."""
    return [p for p in patterns if (re.search(p[1:], page) is not None) == p.startswith("!")]


def host(address):
    return urllib.parse.urlsplit(address).netloc


def read_host(checks, fetch, pause):
    """The pages of one host, in order: [(address, text or OSError)]. Empty if the first page gets no answer."""
    pages = []
    for address, _ in checks:
        try:
            pages.append((address, fetch(address)))
        except OSError as error:
            if not pages and not isinstance(error, urllib.error.HTTPError):
                return []
            pages.append((address, error))
        time.sleep(pause)
    return pages


def compare(checks, fetch, pause=0.5, silent_hosts_warn=False):
    """The number of failures. Hosts are read side by side, the pages of one host one after the other."""
    hosts = {}
    for check in checks:
        hosts.setdefault(host(check[0]), []).append(check)
    with concurrent.futures.ThreadPoolExecutor(len(hosts)) as pool:
        read = dict(zip(hosts, pool.map(lambda group: read_host(group, fetch, pause), hosts.values())))
    pages = {address: page for group in read.values() for address, page in group}
    changed, unread = 0, 0
    for address, patterns in checks:
        page = pages.get(address)
        if page is None:
            continue
        if isinstance(page, OSError):
            unread += 1
            print(f"could not read  {address}: {page}")
            continue
        wrong = missing(page, patterns)
        changed += bool(wrong)
        print(("CHANGED         " if wrong else "as held         ") + address)
        for pattern in wrong:
            print(f"                {'found' if pattern.startswith('!') else 'not found'}: {pattern.lstrip('!')}")
    silent = [name for name, group in read.items() if not group]
    skipped = sum(len(hosts[name]) for name in silent)
    for name in silent:
        # The prefix makes it a warning on the run's page at GitHub.
        print(f"{'::warning::' if silent_hosts_warn else 'NO ANSWER       '}{name}: {len(hosts[name])} pages not read")
    print(f"{len(checks)} pages: {changed} changed, {unread + skipped} not read")
    return changed + unread + (0 if silent_hosts_warn else skipped)


def main(argv, fetch=read, today=None, rates=None, pause=0.5):
    rates = rates if rates is not None else (pathlib.Path(__file__).parent.parent / "RATES.md").read_text()
    failures = 0
    for address in unwatched(rates):
        failures += 1
        print(f"NOT WATCHED     {address}")
    for address in insecure(rates):
        failures += 1
        print(f"NOT HTTPS       {address}")
    if "--offline" not in argv:
        failures += compare(CHECKS, fetch, pause, "--silent-hosts-warn" in argv)
        for day, what, where in overdue(today or datetime.date.today()):
            failures += 1
            print(f"DUE since {day}: {what}\n                {where}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
