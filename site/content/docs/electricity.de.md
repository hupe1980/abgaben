+++
title = "Strom: Steuer und Umlagen"
description = "Stromsteuer 2027 (0,1 ct/kWh) und 2003 bis 2026 (2,05 ct/kWh), KWKG-Umlage, Offshore-Netzumlage und § 19 StromNEV nach Jahr und Gruppe, mit Quellen."
slug = "strom"
weight = 30
updated = 2026-12-25

[extra]
search_title = "Stromsteuer 2027 und Umlagen 2027: KWKG, Offshore, § 19"
+++

Neben Energie und Netzentgelten trägt jede Kilowattstunde auf einer Stromrechnung eine Steuer, drei Umlagen und eine
[Konzessionsabgabe](@/docs/concession-fee.de.md) an die Gemeinde. abgaben enthält sie alle, ohne Umsatzsteuer.

## Stromsteuer {#tax}

§ 3 des Stromsteuergesetzes (StromStG) setzt die Stromsteuer fest: 20,50 EUR je Megawattstunde, also 2,05 ct/kWh,
unverändert von 2003 bis 2026. Zwei Verwendungen zahlen einen ermäßigten Satz, jeweils mit einer Erlaubnis des
Hauptzollamts.

**Nur 2027:** § 16 StromStG (Haushaltsbegleitgesetz 2027) senkt sie auf den EU-Mindestsatz von 1 EUR/MWh, 0,1 ct/kWh,
für alle Kunden, auch für die Schiene; Landstrom bleibt unverändert
([BGBl. 2026 I Nr. 393](https://www.recht.bund.de/bgbl/1/2026/393/VO.html)).

| Verwendung | Enthalten ab | bis 2026 | 2027 | Gesetz | Im Code |
|---|--:|--:|--:|---|---|
| Regelsatz | 2003 | 2,05 ct/kWh | 0,1 ct/kWh | § 3, für 2027 § 16 Abs. 2 StromStG | `Ordinary` |
| Schienenbahnen und Oberleitungsbusse | 2004 | 1,142 ct/kWh | 0,1 ct/kWh | § 9 Abs. 2, für 2027 § 16 Abs. 3 StromStG | `RailOrTrolleybus` |
| Landstrom für die gewerbliche Schifffahrt | 2012 | 0,05 ct/kWh | 0,05 ct/kWh | § 9 Abs. 3 StromStG | `ShorePower` |

Jede Verwendung ist ab dem ersten vollen Kalenderjahr ihres Satzes enthalten. Vor 2003 stieg die Steuer in Stufen; die
Schiene zahlte 2003 1,02 ct/kWh; Landstrom ist seit dem 23. Juli 2011 ermäßigt.

```rust
use abgaben::{ElectricityUse, electricity_tax};

let rail = electricity_tax(2026, ElectricityUse::RailOrTrolleybus).unwrap();
assert_eq!(rail.name, "Stromsteuer, ermäßigt (Schiene, Oberleitungsbus)");
assert_eq!(rail.to_string(), "1.142 ct/kWh");

let tax = electricity_tax(2027, ElectricityUse::Ordinary).unwrap();
assert_eq!(format!("{tax:#}"), "Stromsteuer: 0.1 ct/kWh (§ 16 Abs. 2 StromStG)");
```

Eine Rechnung über 2026 und 2027 weist beide Sätze in ct/kWh aus; ohne Ablesung am 1. Januar wird der Verbrauch
zeitanteilig und jahreszeitlich gewichtet aufgeteilt (§ 118 Abs. 55 EnWG). Fragen Sie jedes Jahr ab; die Aufteilung
liegt bei Ihnen.

Befreiungen (§ 9 Abs. 1 StromStG) und Entlastungen, die ein Unternehmen nachträglich beantragt, etwa für das
Produzierende Gewerbe (§§ 9a, 9b StromStG), sind keine Steuersätze. abgaben überlässt sie Ihnen.

## Die drei Umlagen {#levies}

Die vier Übertragungsnetzbetreiber (50Hertz, Amprion, TenneT, TransnetBW) legen jedes Jahr drei Umlagen fest und
veröffentlichen sie bis zum 25. Oktober des Vorjahres auf [netztransparenz.de](https://www.netztransparenz.de)
(§ 11 EnFG). Seit 2023 regelt das Energiefinanzierungsgesetz (EnFG) alle drei.

| Umlage | Wofür | Gesetz | Im Code |
|---|---|---|---|
| KWKG-Umlage | Förderung von Kraft-Wärme-Kopplung | § 26 KWKG | `chp_levy` |
| Offshore-Netzumlage | Anbindung von Windparks auf See | § 17f EnWG | `offshore_levy` |
| Aufschlag für besondere Netznutzung | verringerte Netzentgelte einiger Großverbraucher (§ 19 Abs. 2 StromNEV) und seit 2025 die Entlastung von Regionen mit viel erneuerbarer Erzeugung (Bundesnetzagentur, BK8-24-001-A) | § 19 Abs. 2 StromNEV | `grid_use_surcharge` |

`levies(year, group)` liefert alle drei auf einmal, damit keine vergessen wird:

{{ load_data(path="includes/snippet-rate.md", format="plain") }}

### Letztverbrauchergruppen {#consumer-groups}

KWKG-Umlage und Offshore-Netzumlage sind für jede nicht privilegierte Kilowattstunde gleich. Der Aufschlag für besondere
Netznutzung hängt von der Gruppe ab, in die die Kilowattstunde fällt. Die Gruppe gehört zu einer Menge, nicht zu einem
Kunden:

| Gruppe | Welche Kilowattstunden | Im Code | 2027 |
|---|---|---|--:|
| A′ | Die ersten 1.000.000 kWh eines Jahres an einer Abnahmestelle. Jeder Haushalt. | `A` | 2,027 ct/kWh |
| B′ | Was darüber hinausgeht, sofern nicht C′ gilt | `B` | 0,050 ct/kWh |
| C′ | Was darüber hinausgeht, bei Unternehmen des Produzierenden Gewerbes und Schienenbahnen, deren Stromkosten im Vorjahr 4 % des Umsatzes überstiegen | `C` | 0,025 ct/kWh |
| – | Nach § 21 EnFG privilegierte Mengen: Speicher, rückspeisende Ladepunkte, Speichergas | `Storage` | 0 ct/kWh |

Ermäßigungen der KWKG-Umlage und der Offshore-Netzumlage für stromkostenintensive Unternehmen (§§ 30 ff. EnFG) sind
Privilegien, keine Sätze, und bleiben Ihnen überlassen.

### Der Name wechselt mit dem Jahr {#names}

Bis 2024 hieß der Aufschlag § 19 StromNEV-Umlage, seit 2025 Aufschlag für besondere Netznutzung. `Rate::name` ist der
Name im abgefragten Jahr, wie er auf eine Rechnung gehört.

```rust
use abgaben::{ConsumerGroup, grid_use_surcharge};

assert_eq!(grid_use_surcharge(2024, ConsumerGroup::A).unwrap().name, "§ 19 StromNEV-Umlage");
assert_eq!(grid_use_surcharge(2025, ConsumerGroup::A).unwrap().name, "Aufschlag für besondere Netznutzung");
```

Für 2024 haben die Netzbetreiber zwei Sätze veröffentlicht; in Kraft ist 0,643 ct/kWh.

## Enthaltene Jahre {#years}

Die Umlagen von 2023 bis 2027, die Steuer vom ersten Jahr jeder Verwendung bis 2027. Jedes andere Jahr ist ein
[Fehler](@/docs/answers-and-errors.de.md#errors).

```rust
use abgaben::{ConsumerGroup, ElectricityUse, LEVY_YEARS, electricity_tax, levies};

assert_eq!(LEVY_YEARS, 2023..=2027);
assert!(LEVY_YEARS.all(|year| levies(year, ConsumerGroup::A).is_ok()));

assert_eq!(ElectricityUse::Ordinary.years(), 2003..=2027);
assert_eq!(electricity_tax(2019, ElectricityUse::Ordinary).unwrap().to_string(), "2.05 ct/kWh");
assert!(electricity_tax(2002, ElectricityUse::Ordinary).is_err());
```
