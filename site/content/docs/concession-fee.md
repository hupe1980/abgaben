+++
title = "Concession fee"
description = "Konzessionsabgabe ceilings for electricity and gas under § 2 KAV, by municipality size and kind of supply, in ct/kWh."
weight = 60
updated = 2026-12-11

[extra]
search_title = "Konzessionsabgabe ceilings for electricity and gas (§ 2 KAV)"
+++

The grid operator pays the municipality for the right to run its lines under public roads, and passes the fee
on in the grid charges. The Konzessionsabgabenverordnung (KAV) caps it. The fee actually charged is agreed
between the municipality and the operator and stands in the operator's price sheet; abgaben holds the ceilings,
which apply in every year.

## Ceilings {#ceilings}

In ct/kWh, net, by the number of inhabitants of the municipality (§ 2 Abs. 2 and 3 KAV):

| Supply | In code | up to 25,000 | up to 100,000 | up to 500,000 | more |
|---|---|--:|--:|--:|--:|
| Electricity, tariff customers | `Electricity(size)` | 1.32 | 1.59 | 1.99 | 2.39 |
| Electricity, off-peak (Schwachlast) | `ElectricityOffPeak` | 0.61 | 0.61 | 0.61 | 0.61 |
| Electricity, special contracts | `ElectricitySpecialContract` | 0.11 | 0.11 | 0.11 | 0.11 |
| Gas, cooking and hot water only | `GasCookingAndHotWater(size)` | 0.51 | 0.61 | 0.77 | 0.93 |
| Gas, other tariff customers | `Gas(size)` | 0.22 | 0.27 | 0.33 | 0.40 |
| Gas, special contracts | `GasSpecialContract` | 0.03 | 0.03 | 0.03 | 0.03 |

The population is the figure the state's statistical office publishes. `Municipality::with_population` sorts a
number into its class:

```rust
use abgaben::{ConcessionFee, Municipality, concession_fee_cap};

let town = Municipality::with_population(80_000);
let cap = concession_fee_cap(ConcessionFee::Electricity(town));
assert_eq!(format!("{cap:#}"), "Konzessionsabgabe, Höchstbetrag: 1.59 ct/kWh (§ 2 Abs. 2 Nr. 1 b KAV)");
```

`concession_fee_cap` takes no year and cannot fail: the ceilings have no year, and these are the ones in force
when the ordinance was last read.

## Tariff customer or special contract {#tariff-customer}

A customer on low voltage counts as a tariff customer unless the measured power exceeds 30 kW in at least two
months and the consumption exceeds 30,000 kWh in the year (§ 2 Abs. 7 KAV). For some special-contract
customers no fee may be charged at all (§ 2 Abs. 4 and 5 KAV); that test is left to you.
