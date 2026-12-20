+++
title = "Electricity: tax and levies"
description = "Stromsteuer 2027 (0.1 ct/kWh, § 16 StromStG) and 2026 (2.05 ct/kWh), KWKG-Umlage, Offshore-Netzumlage and Aufschlag für besondere Netznutzung (§ 19 StromNEV) by year and consumer group, with sources."
weight = 30
updated = 2026-12-20

[extra]
search_title = "Stromsteuer 2027 (0.1 ct/kWh) and Umlagen 2027: KWKG, Offshore, § 19 StromNEV"
+++

Besides the energy and the grid fees, a German electricity bill carries one tax and three levies on every
kilowatt-hour, and a [concession fee](@/docs/concession-fee.md) to the municipality. abgaben holds all of them,
net of value added tax.

## Electricity tax {#tax}

The Stromsteuer is set by § 3 of the Stromsteuergesetz (StromStG): 20.50 EUR per megawatt-hour, which is
2.05 ct/kWh, unchanged from 2003 to 2026. Two uses pay a reduced rate, each with a permit from the customs office.

**2027 only:** § 16 StromStG (Haushaltsbegleitgesetz 2027) sets the EU minimum of 1 EUR/MWh, 0.1 ct/kWh, for
every customer, rail included; shore power is unchanged. Bundestag and Bundesrat passed it in November and
December 2026 ([Drucksache 688/26](https://www.bundesrat.de/drs.html?id=688-26)); until it is promulgated the
2027 figures carry a [reservation](@/docs/answers-and-errors.md#reservation).

| Use | 2026 | 2027 | Law | In code |
|---|--:|--:|---|---|
| Ordinary | 2.05 ct/kWh | 0.1 ct/kWh | § 3, for 2027 § 16 Abs. 2 StromStG | `Ordinary` |
| Rail traction and trolley buses | 1.142 ct/kWh | 0.1 ct/kWh | § 9 Abs. 2, for 2027 § 16 Abs. 3 StromStG | `RailOrTrolleybus` |
| Shore power for commercial ships | 0.05 ct/kWh | 0.05 ct/kWh | § 9 Abs. 3 StromStG | `ShorePower` |

```rust
use abgaben::{ElectricityUse, electricity_tax};

let rail = electricity_tax(2026, ElectricityUse::RailOrTrolleybus).unwrap();
assert_eq!(rail.name, "Stromsteuer, ermäßigt (Schiene, Oberleitungsbus)");
assert_eq!(rail.to_string(), "1.142 ct/kWh");

let tax = electricity_tax(2027, ElectricityUse::Ordinary).unwrap();
assert_eq!(format!("{tax:#}"), "Stromsteuer: 0.1 ct/kWh (§ 16 Abs. 2 StromStG)");
assert!(tax.reservation.unwrap().contains("not yet promulgated"));
```

A bill spanning 2026 and 2027 shows both rates in ct/kWh; without a reading on 1 January the consumption is split
by time, weighted by season (§ 118 Abs. 55 EnWG). Ask for each year; the split is yours. 2028 is not held.

Exemptions (§ 9 Abs. 1 StromStG) and refunds that a company claims afterwards, such as for manufacturing
(§§ 9a, 9b StromStG), are not rates. abgaben leaves them to you.

## The three levies {#levies}

The four transmission system operators (50Hertz, Amprion, TenneT, TransnetBW) set three levies each year and
publish them on [netztransparenz.de](https://www.netztransparenz.de) by 25 October of the year before
(§ 12 EnFG). Since 2023 the Energiefinanzierungsgesetz (EnFG) governs all three.

| Levy | What it pays for | Law | In code |
|---|---|---|---|
| KWKG-Umlage | Payments to combined heat and power plants | § 26 KWKG | `chp_levy` |
| Offshore-Netzumlage | Connecting offshore wind farms | § 17f EnWG | `offshore_levy` |
| Aufschlag für besondere Netznutzung | Discounted grid fees for some large consumers (§ 19 Abs. 2 StromNEV), and since 2025 the relief of regions with much renewable generation (Bundesnetzagentur, BK8-24-001-A) | § 19 Abs. 2 StromNEV | `grid_use_surcharge` |

`levies(year, group)` returns all three at once, so none is forgotten:

{{ load_data(path="includes/snippet-rate.md", format="plain") }}

### Consumer groups {#consumer-groups}

The KWKG-Umlage and the Offshore-Netzumlage are the same for every kilowatt-hour without a privilege. The
Aufschlag für besondere Netznutzung depends on the group the kilowatt-hour falls into. The group belongs to a
quantity, not to a customer:

| Group | Which kilowatt-hours | In code | 2027 |
|---|---|---|--:|
| A′ | The first 1,000,000 kWh of a year at one point of consumption. Every household. | `A` | 2.027 ct/kWh |
| B′ | What goes beyond, unless C′ applies | `B` | 0.050 ct/kWh |
| C′ | What goes beyond, at manufacturers and railways whose electricity cost more than 4 % of turnover the year before | `C` | 0.025 ct/kWh |
| – | Quantities privileged under § 21 EnFG: storage, charging points that feed back, storage gas | `Storage` | 0 ct/kWh |

Reductions of the KWKG-Umlage and the Offshore-Netzumlage for energy-intensive companies (§§ 30 ff. EnFG) are
privileges, not rates, and are left to you.

### The name changes with the year {#names}

Until 2024 the surcharge was called § 19 StromNEV-Umlage; since 2025 it is the Aufschlag für besondere
Netznutzung. `Rate::name` is the name in the year you ask for, as it belongs on a bill.

```rust
use abgaben::{ConsumerGroup, grid_use_surcharge};

assert_eq!(grid_use_surcharge(2024, ConsumerGroup::A).unwrap().name, "§ 19 StromNEV-Umlage");
assert_eq!(grid_use_surcharge(2025, ConsumerGroup::A).unwrap().name, "Aufschlag für besondere Netznutzung");
```

### Which rate counts {#which-rate}

For 2024 abgaben holds 0.643 ct/kWh, the rate in force after the operators raised it in December 2023. The 2027
rate of 2.027 ct/kWh is final: the operators' grid tariffs of 7 December 2026 include the federal grant
(§ 24d EnWG) it was published under.

## Years held {#years}

The tax from 2021, the levies from 2023 to 2027. The levies for 2028 are published by 25 October 2027; until
then `levies(2028, …)` is an [error](@/docs/answers-and-errors.md#errors) that says so.
