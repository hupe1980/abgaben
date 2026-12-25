+++
title = "Heizen: Energiesteuer und CO₂"
description = "Energiesteuer und CO₂ je abgerechneter kWh Erdgas, je Liter Heizöl und je kg Flüssiggas (EBeV), die Brennwert-Falle und die CO₂-Kosten zu jedem Preis."
slug = "heizen"
weight = 40
updated = 2026-12-25

[extra]
search_title = "Energiesteuer und CO₂ je kWh Gas und Liter Heizöl"
+++

Drei Brennstoffe heizen die meisten Gebäude in Deutschland, die nicht mit Strom oder Fernwärme heizen. Für jeden enthält
abgaben die Energiesteuer und das CO₂, das eine abgerechnete Einheit zählt. `Fuel` benennt sie:

| Im Code | Abgerechnet je | Energiesteuer | CO₂ ab 2023 |
|---|---|--:|--:|
| `NaturalGas` (Erdgas) | kWh Brennwert | 0,55 ct/kWh | 0,18139464 kg/kWh |
| `HeatingOil` (Heizöl EL) | Liter | 6,135 ct/l | 2,676284 kg/l |
| `LiquidGas` (Flüssiggas) | Kilogramm | 6,06 ct/kg | 3,013 kg/kg |

Fernwärme hat keinen Standardfaktor, aber einen [eigenen CO₂-Preis](@/docs/co2.de.md#network-heat).

## Energiesteuer {#energy-tax}

Das Energiesteuergesetz (EnergieStG) besteuert Brennstoffe zum Heizen weit niedriger als Kraftstoffe, in § 2 Abs. 3
Satz 1:

- Erdgas: 5,50 EUR je Megawattstunde (Nr. 4),
- leichtes Heizöl mit höchstens 50 mg/kg Schwefel: 61,35 EUR je 1.000 Liter (Nr. 1 b),
- Flüssiggas: 60,60 EUR je 1.000 Kilogramm (Nr. 5).

```rust
use abgaben::{Fuel, energy_tax};

let gas = energy_tax(2027, Fuel::NaturalGas).unwrap();
assert_eq!(gas.to_string(), "0.55 ct/kWh");
assert_eq!(gas.law, "§ 2 Abs. 3 Satz 1 Nr. 4 EnergieStG");
```

Das sind die Sätze zum Heizen. Sätze für Kraftstoffe und Entlastungen für Unternehmen (§§ 51 ff. EnergieStG) sind nicht
enthalten.

## CO₂ je abgerechneter Einheit {#emission-factor}

Der nationale Emissionshandel (BEHG) zählt das CO₂ eines Brennstoffs nach den Standardwerten der
Emissionsberichterstattungsverordnung: EBeV 2022 für 2021 und 2022, EBeV 2030 ab 2023. Jeder Wert ist ein Heizwert mal
einem Emissionsfaktor:

| Brennstoff | EBeV 2022 (2021, 2022) | EBeV 2030 (ab 2023) |
|---|---|---|
| Erdgas | 3,2508 GJ/MWh × 0,056 t/GJ = **0,1820448 kg/kWh** | 3,2508 × 0,0558 = **0,18139464 kg/kWh** |
| Heizöl | 0,845 t/1.000 l × 42,8 GJ/t × 0,074 t/GJ = **2,676284 kg/l** | ebenso |
| Flüssiggas | 45,7 GJ/t × 0,0663 t/GJ = **3,02991 kg/kg** | 46,0 × 0,0655 = **3,013 kg/kg** |

`emission_factor(year, fuel)` liefert sie, mit der Zeile der Verordnung als Gesetz.

### Die Brennwert-Falle {#brennwert}

Gas wird nach Brennwert abgerechnet, der Energie einschließlich der Wärme im Wasserdampf. Der Emissionsfaktor bezieht
sich auf den Heizwert, der etwa 10 % kleiner ist. Die Verordnung rechnet mit 3,2508 GJ je Megawattstunde Brennwert, das
ist 3,6 × 0,903. Wer wie bei jeder Megawattstunde mit 3,6 rechnet, setzt das CO₂ einer abgerechneten Kilowattstunde um
etwa 11 % zu hoch an. Der Gasfaktor in abgaben gilt schon je abgerechneter Kilowattstunde.

## CO₂-Kosten {#carbon-cost}

`carbon_cost(year, fuel, eur_per_tonne)` multipliziert den Faktor mit einem Zertifikatepreis und liefert Cent je
abgerechneter Einheit:

```rust
use abgaben::{Fuel, carbon_cost};
use rust_decimal_macros::dec;

let gas = carbon_cost(2027, Fuel::NaturalGas, dec!(65)).unwrap();
assert_eq!(gas.to_string(), "1.17906516 ct/kWh");
let liquid = carbon_cost(2027, Fuel::LiquidGas, dec!(65)).unwrap();
assert_eq!(liquid.to_string(), "19.5845 ct/kg");
```

Welcher Preis gilt, entscheiden Sie: was ein Lieferant bezahlt hat oder der Preis zwischen Vermieter und Mieter
([CO₂-Preis](@/docs/co2.de.md)). Das Ergebnis ist exakt und ohne Umsatzsteuer. Ein negativer Preis oder einer mit so
vielen Nachkommastellen, dass das Produkt nicht in eine Dezimalzahl passt, ist `Error::InvalidPrice`.
