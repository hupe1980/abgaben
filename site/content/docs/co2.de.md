+++
title = "CO₂-Preis"
description = "CO₂-Preis nach BEHG 2021 bis 2027: Festpreis, Korridor von 55 bis 65 EUR, Versteigerungen und die Preise des CO2KostAufG für Vermieter, Mieter und Fernwärme."
slug = "co2-preis"
weight = 50
updated = 2026-12-25

[extra]
search_title = "CO₂-Preis 2027: BEHG, CO2KostAufG, Fernwärme"
+++

Wer in Deutschland Brenn- und Kraftstoffe in Verkehr bringt, braucht seit 2021 für jede verursachte Tonne CO₂ ein
Emissionszertifikat (Brennstoffemissionshandelsgesetz, BEHG). Die Lieferanten geben die Kosten weiter. Ab 2028 gehen die
meisten Brennstoffe in das europäische System über (EU-ETS 2); abgaben enthält die nationalen Werte bis 2027.

## Festpreis, 2021 bis 2025 {#fixed}

Bis 2025 stand der Preis in § 10 Abs. 2 BEHG:

| 2021 | 2022 | 2023 | 2024 | 2025 |
|--:|--:|--:|--:|--:|
| 25 EUR/t | 30 EUR/t | 30 EUR/t | 45 EUR/t | 55 EUR/t |

`carbon_price(year)` liefert für diese Jahre `CarbonPrice::Fixed(rate)`.

## 2026 und 2027: ein Korridor, vier Preise {#auction}

Für 2026 und 2027 werden Zertifikate in Stufen verkauft. Den einen CO₂-Preis gibt es nicht, und kein Gesetz sagt, welchen
die Kunden eines Lieferanten schulden: Das hängt davon ab, was er wann gekauft hat.

| Stufe | 2026 | 2027 | Gesetz | Feld |
|---|--:|--:|---|---|
| Versteigerung, Mindestpreis | 55 EUR/t | 55 EUR/t | § 10 Abs. 2 BEHG | `min` |
| Versteigerung, Höchstpreis | 65 EUR/t | 65 EUR/t | § 10 Abs. 2 BEHG | `max` |
| Ergebnis der Versteigerungen | 65 EUR/t | noch keins | § 10 Abs. 1 BEHG | `result` |
| Verkauf danach, jede Menge (Überschussmenge) | 68 EUR/t | 71 EUR/t | § 14 BEHV | `sale` |
| Nachkauf bis zum 31. August des Folgejahres, bis zu 10 % | 70 EUR/t | 73 EUR/t | § 15 BEHV | `later` |

Alle elf Versteigerungen 2026, von Juli bis September, endeten beim Höchstpreis des Korridors, 65 EUR, wie die
[Deutsche Emissionshandelsstelle](https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/verkauf-versteigerung_node.html)
berichtet.

```rust
use abgaben::{CarbonPrice, carbon_price};

let CarbonPrice::Auction { min, max, result, sale, later, .. } = carbon_price(2026).unwrap() else {
    unreachable!()
};
assert_eq!([min.value, max.value, sale.value, later.value].map(|p| p.to_string()), ["55", "65", "68", "70"]);
assert_eq!(result.unwrap().to_string(), "65 EUR/t");
```

## Aus welchem Verkauf stammt ein Preis? {#certificate}

`certificate` nimmt einen CO₂-Preis, den ein Lieferant, ein Preisblatt oder ein Formular nennt, und liefert ihn mit Name,
Gesetz und Quelle seines Verkaufs zurück, oder `None`, wenn kein Zertifikat des Jahres so viel kostet.

```rust
use abgaben::carbon_price;
use rust_decimal_macros::dec;

let year = carbon_price(2026).unwrap();
let bought = year.certificate(dec!(70)).unwrap();
assert_eq!(format!("{bought:#}"), "CO₂-Nachkaufmengenpreis: 70 EUR/t (§ 15 BEHV)");
assert_eq!(year.certificate(dec!(61.37)).unwrap().law, "§ 10 Abs. 2 Satz 4 BEHG"); // eine Versteigerung
assert!(year.certificate(dec!(80)).is_none());
```

Geprüft wird der Preis eines einzelnen Zertifikats vom Staat. Ein Durchschnitt über Stufen, etwa 66,50 EUR aus einer
Hälfte zu 65 und einer zu 68, ist keiner, ebenso wenig ein Preis zwischen Unternehmen: Das beurteilen Sie selbst.

## Vermieter und Mieter {#landlord-and-tenant}

Das Kohlendioxidkostenaufteilungsgesetz (CO2KostAufG) teilt die CO₂-Kosten des Heizens einer Mietwohnung zwischen
Vermieter und Mieter auf, nach dem CO₂-Ausstoß des Gebäudes je Quadratmeter. Der Anteil bleibt Ihnen überlassen; der Preis,
mit dem gerechnet wird, steht in § 4 CO2KostAufG. Er ist nicht, was ein Lieferant bezahlt hat, und richtet sich nach dem
Jahr der Lieferung:

| Jahre | Preis | Gesetz |
|---|---|---|
| 2021 bis 2025 | der Festpreis | § 4 Abs. 1 Nr. 1 |
| 2026 | 60 EUR/t, die Mitte des Korridors | § 4 Abs. 1 Nr. 2 |
| 2027 | 65 EUR/t | § 4 Abs. 1 Nr. 3 |

Ab 2027 ist es der Durchschnitt der Versteigerungen vom 1. Juli bis zum 30. November des Vorjahres, den das
Umweltbundesamt zehn Werktage vor Jahresbeginn veröffentlicht.

```rust
use abgaben::carbon_price_for_cost_sharing;

let price = carbon_price_for_cost_sharing(2027).unwrap();
assert_eq!(price.to_string(), "65 EUR/t");
assert!(price.source.url.starts_with("https://www.dehst.de/"));
```

## Fernwärme {#network-heat}

Für den Teil der Wärme aus einem Netz, der aus Anlagen im europäischen Emissionshandel (EU-ETS 1) stammt, gilt ein anderer
Preis: der Durchschnitt der deutschen Versteigerungen im Kalenderjahr vor der Rechnung (§ 3 Abs. 4 Nr. 4 b CO2KostAufG).

| Rechnung aus | 2023 | 2024 | 2025 | 2026 | 2027 |
|---|--:|--:|--:|--:|--:|
| EUR/t | 80,40 | 83,68 | 65,01 | 73,86 | 80,63 |

Es zählt **das Jahr der Rechnung**, gleich in welchem Jahr die Wärme geliefert wurde. Für die übrige Wärme gilt der
[Preis von oben](#landlord-and-tenant), nach dem Jahr der Lieferung.

```rust
use abgaben::{carbon_price_for_cost_sharing, carbon_price_for_network_heat};

// Wärme von 2026, Rechnung von 2027:
let from_ets_plants = carbon_price_for_network_heat(2027).unwrap();
let the_rest = carbon_price_for_cost_sharing(2026).unwrap();
assert_eq!([from_ets_plants, the_rest].map(|price| price.to_string()), ["80.63 EUR/t", "60 EUR/t"]);
```

Emissionen und Anteil solcher Anlagen stehen auf der Rechnung des Wärmelieferanten; einen Standardfaktor hat ein Netz
nicht.

## Von der Tonne zur Rechnung {#per-unit}

Aus einem Preis je Tonne wird mit den Standardfaktoren ein Preis je Kilowattstunde, Liter oder Kilogramm: siehe
[Heizen](@/docs/heating.de.md#carbon-cost). Bei 65 EUR/t trägt eine Kilowattstunde Erdgas 1,17906516 ct CO₂-Kosten, ein
Liter Heizöl 17,395846 ct.
