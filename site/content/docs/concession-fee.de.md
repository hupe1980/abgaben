+++
title = "Konzessionsabgabe"
description = "Höchstbeträge der Konzessionsabgabe für Strom und Gas nach § 2 KAV, nach Gemeindegröße und Art der Lieferung, in ct/kWh."
slug = "konzessionsabgabe"
weight = 60
updated = 2026-12-25

[extra]
search_title = "Konzessionsabgabe: Höchstbeträge nach § 2 KAV"
+++

Der Netzbetreiber zahlt der Gemeinde für das Recht, seine Leitungen unter öffentlichen Wegen zu betreiben, und gibt die
Abgabe mit den Netzentgelten weiter. Die Konzessionsabgabenverordnung (KAV) begrenzt sie. Die tatsächliche Abgabe
vereinbaren Gemeinde und Netzbetreiber; sie steht im Preisblatt des Netzbetreibers. abgaben enthält die Höchstbeträge,
die in jedem Jahr gelten.

## Höchstbeträge {#ceilings}

In ct/kWh, netto, nach der Einwohnerzahl der Gemeinde (§ 2 Abs. 2 und 3 KAV):

| Lieferung | Im Code | bis 25.000 | bis 100.000 | bis 500.000 | mehr |
|---|---|--:|--:|--:|--:|
| Strom, Tarifkunden | `Electricity(size)` | 1,32 | 1,59 | 1,99 | 2,39 |
| Strom, Schwachlast | `ElectricityOffPeak` | 0,61 | 0,61 | 0,61 | 0,61 |
| Strom, Sondervertragskunden | `ElectricitySpecialContract` | 0,11 | 0,11 | 0,11 | 0,11 |
| Gas, nur Kochen und Warmwasser | `GasCookingAndHotWater(size)` | 0,51 | 0,61 | 0,77 | 0,93 |
| Gas, sonstige Tarifkunden | `Gas(size)` | 0,22 | 0,27 | 0,33 | 0,40 |
| Gas, Sondervertragskunden | `GasSpecialContract` | 0,03 | 0,03 | 0,03 | 0,03 |

Maßgeblich ist die Einwohnerzahl des statistischen Landesamts. `Municipality::with_population` ordnet sie ein:

```rust
use abgaben::{ConcessionFee, Municipality, concession_fee_cap};

let town = Municipality::with_population(80_000);
let cap = concession_fee_cap(ConcessionFee::Electricity(town));
assert_eq!(format!("{cap:#}"), "Konzessionsabgabe, Höchstbetrag: 1.59 ct/kWh (§ 2 Abs. 2 Nr. 1 b KAV)");
```

`concession_fee_cap` nimmt kein Jahr und kann nicht fehlschlagen: Die Höchstbeträge haben kein Jahr; es sind die, die beim
letzten Lesen der Verordnung galten.

## Tarifkunde oder Sondervertrag {#tariff-customer}

Ein Kunde in Niederspannung gilt als Tarifkunde, außer die gemessene Leistung übersteigt in mindestens zwei Monaten 30 kW
und der Jahresverbrauch 30.000 kWh (§ 2 Abs. 7 KAV). Bei manchen Sondervertragskunden darf gar keine Abgabe erhoben werden
(§ 2 Abs. 4 und 5 KAV); diese Prüfung bleibt Ihnen überlassen.
