#!/usr/bin/env python3
"""Read the official pages again and compare them with the figures in this crate.

    python3 -I tools/check_sources.py

Exit code 1 means a page no longer shows a figure the crate holds: read the page, then change the crate.
Standard library only.
"""
import html
import re
import sys
import time
import urllib.parse
import urllib.request

TSO = "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/"
LAW = "https://www.gesetze-im-internet.de/"
KWKG = TSO + "KWKG/KWKG-Umlage/KWKG-Umlagen-Übersicht/KWKG-Umlage-{}"
OFFSHORE = TSO + "Sonstige-Umlagen/Offshore-Netzumlage/Offshore-Netzumlagen-Übersicht/Offshore-Netzumlage-{}"
GRID_USE = (
    TSO
    + "Sonstige-Umlagen/Aufschlag-für-besondere-Netznutzung-19-StromNEV-Umlage/"
    + "Übersicht-Aufschlag-für-besondere-Netznutzung/{}"
)


def grid_use(year):
    return GRID_USE.format(f"-19-StromNEV-Umlage-{year}" if year < 2025 else f"Aufschlag-für-besondere-Netznutzung-{year}")


CHECKS = [(KWKG.format(y), [rf"Höhe von {v} ct/kWh"]) for y, v in
          [(2023, "0,357"), (2024, "0,275"), (2025, "0,277"), (2026, "0,446"), (2027, "0,451")]]
CHECKS += [(OFFSHORE.format(y), [rf"Höhe von {v} ct/kWh"]) for y, v in
           [(2023, "0,591"), (2024, "0,656"), (2025, "0,816"), (2026, "0,941"), (2027, "1,143")]]
CHECKS += [(grid_use(y), [rf"{y} {v} ct/kWh 0,050 ct/kWh 0,025 ct/kWh 0,000 ct/kWh"]) for y, v in
           [(2023, "0,417"), (2024, "0,643"), (2025, "1,558"), (2026, "1,559"), (2027, "2,027")]]
CHECKS += [
    (LAW + "stromstg/__3.html", ["20,50 Euro für eine Megawattstunde"]),
    (LAW + "stromstg/__9.html", ["11,42 Euro für eine Megawattstunde", "0,50 Euro für eine Megawattstunde"]),
    (LAW + "energiestg/__2.html", ["1 MWh Erdgas und 1 MWh gasförmige Kohlenwasserstoffe 5,50 EUR"]),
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
    (LAW + "behv/BJNR302600020.html", [
        "im Jahr 2026 zu einem Überschussmengenpreis von 68 Euro",
        "im Jahr 2027 zu einem Überschussmengenpreis von 71 Euro",
    ]),
    (LAW + "co2kostaufg/__4.html", ["im Jahr 2026: Dem Mittelwert des Preiskorridors"]),
    (LAW + "ebev_2030/anlage_2.html", ["Erdgas 2711 11 2711 21 3,2508 GJ/MWh 1 GJ/GJ 0,0558 t"]),
]


def text(url):
    request = urllib.request.Request(urllib.parse.quote(url, safe=":/"), headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(request, timeout=60) as response:
        raw = response.read()
    try:
        page = raw.decode("utf-8")
    except UnicodeDecodeError:
        page = raw.decode("latin-1")
    page = re.sub(r"<(script|style).*?</\1>", " ", page, flags=re.S | re.I)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", page)))


changed, unread = 0, 0
for url, patterns in CHECKS:
    try:
        page = text(url)
    except OSError as error:
        unread += 1
        print(f"could not read  {url}: {error}")
        continue
    missing = [p for p in patterns if not re.search(p, page)]
    changed += bool(missing)
    print(("CHANGED         " if missing else "as held         ") + url)
    for pattern in missing:
        print(f"                not found: {pattern}")
    time.sleep(0.5)
print(f"{len(CHECKS)} pages: {changed} changed, {unread} not read")
sys.exit(1 if changed or unread else 0)
