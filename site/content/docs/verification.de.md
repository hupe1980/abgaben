+++
title = "Prüfung"
description = "Wie die Werte aus der Veröffentlichung gelesen, doppelt erfasst, mit den amtlichen Seiten verglichen und überwacht werden, und wann neue erscheinen."
slug = "pruefung"
weight = 80
updated = 2026-12-25

[extra]
search_title = "Wie abgaben Steuern und Umlagen auf Energie prüft"
+++

Jeder Wert wird aus der Veröffentlichung gelesen, doppelt erfasst und vor jeder neuen Version mit der amtlichen Seite
verglichen.

## Aus der Veröffentlichung gelesen {#publication}

Jeder Wert stammt aus dem Gesetz auf [gesetze-im-internet.de](https://www.gesetze-im-internet.de), dem
[Bundesgesetzblatt](https://www.recht.bund.de), der Seite der Übertragungsnetzbetreiber auf
[netztransparenz.de](https://www.netztransparenz.de) oder von der
[Deutschen Emissionshandelsstelle](https://www.dehst.de). Nie aus einer anderen Tabelle: Fachpresse und Vergleichsportale
dürfen einen Wert bestätigen, nie liefern. Jeder `Rate` nennt seine Seite und den Tag des Lesens.

## Doppelt erfasst {#tests}

Die Tabellen der Bibliothek und die Tests enthalten jeden Wert getrennt, jeweils abgetippt von der Veröffentlichung. Ein
Tippfehler müsste zweimal gleich passieren, um unbemerkt zu bleiben.

## Noch einmal gelesen {#sources}

Ein Skript, `tools/check_sources.py`, öffnet die 38 amtlichen Seiten und sucht jeden Wert im Wortlaut der Seite:
`Höhe von 0,451 ct/kWh`, `20,50 Euro für eine Megawattstunde`. Es schlägt an, wenn

- eine Seite etwas anderes zeigt oder sich nicht lesen lässt,
- ein Gesetz seit dem Lesen geändert wurde, auch wenn der Paragraf mit dem Wert gleich blieb,
- die Netzbetreiber oder das Umweltbundesamt einen Wert für das nächste Jahr zeigen,
- eine Seite, auf die [Alle Werte](@/docs/figures.de.md) verweist, nicht überwacht oder nicht über `https` erreichbar ist.

Es läuft vollständig vor jeder neuen Version. Auf GitHub läuft es jeden Montag und Ende Oktober und im Dezember täglich,
wenn neue Werte fällig sind; gesetze-im-internet.de antwortet den Rechnern von GitHub nicht, deshalb warnen diese Läufe bei
seinen Seiten nur.

## Wann neue Werte erscheinen {#calendar}

| Wert | Veröffentlicht von | Wann |
|---|---|---|
| KWKG-Umlage, Offshore-Netzumlage, Aufschlag für besondere Netznutzung | den Übertragungsnetzbetreibern | bis zum 25. Oktober des Vorjahres (§ 11 EnFG) |
| CO₂-Preis zur Kostenaufteilung (CO2KostAufG) | dem Umweltbundesamt | zehn Werktage vor Jahresbeginn |
| CO₂-Preis für Wärme aus Netzen (CO2KostAufG) | dem Umweltbundesamt | bis zum 31. März des Jahres der Rechnung |
| Ergebnis der CO₂-Versteigerungen des Jahres | der Deutschen Emissionshandelsstelle | nach der letzten Versteigerung, im Herbst |
| Stromsteuer, Energiesteuer, Preise des BEHG, Höchstbeträge der KAV | dem Gesetzgeber | wenn sich das Gesetz ändert |

Das Skript schlägt auch an, wenn ein solcher Tag verstrichen ist und der Wert in der Bibliothek fehlt. Ab 2028 gehen die
meisten Brennstoffe in den europäischen Emissionshandel über (EU-ETS 2); die nationalen CO₂-Werte enden deshalb mit 2027.

## Exakt {#exact}

Kein Wert ist eine Gleitkommazahl. Dezimalzahlen tragen die veröffentlichten Stellen, und kein Ergebnis wird gerundet:
CO₂-Kosten, die gerundet werden müssten, sind ein Fehler. Die CI weist jedes `f32` und `f64` in der Bibliothek ab.

## Sicherheit {#security}

abgaben macht kein I/O, hat keinen `unsafe`-Code und eine Abhängigkeit, `rust_decimal`, die `cargo deny` auf
Sicherheitshinweise und Lizenzen prüft. Ein Panic bei irgendeiner Eingabe ist ein Fehler. Melden Sie Sicherheitslücken
vertraulich über [GitHub Security Advisories](https://github.com/hupe1980/abgaben/security/advisories/new), einen falschen
oder veralteten Wert als [öffentliches Issue](https://github.com/hupe1980/abgaben/issues) mit einem Link zur
Veröffentlichung.
