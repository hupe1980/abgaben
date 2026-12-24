+++
title = "CO₂ price"
description = "BEHG CO₂ price 2021–2027: fixed price, the 55–65 EUR corridor, auction result, and the CO2KostAufG prices for landlord, tenant and district heating."
weight = 50
updated = 2026-12-24

[extra]
search_title = "CO₂ price 2027: BEHG, CO2KostAufG, district heating"
+++

Since 2021 whoever puts heating and motor fuels on the German market must hold an emission certificate for each
tonne of CO₂ they cause (Brennstoffemissionshandelsgesetz, BEHG). Suppliers pass the cost on. From 2028 most
fuels move to the European system (EU ETS 2), and abgaben holds the national figures up to 2027.

## Fixed price, 2021 to 2025 {#fixed}

Up to 2025 the price was fixed by § 10 Abs. 2 BEHG:

| 2021 | 2022 | 2023 | 2024 | 2025 |
|--:|--:|--:|--:|--:|
| 25 EUR/t | 30 EUR/t | 30 EUR/t | 45 EUR/t | 55 EUR/t |

`carbon_price(year)` returns `CarbonPrice::Fixed(rate)` for these years.

## 2026 and 2027: one corridor, four prices {#auction}

For 2026 and 2027, certificates are sold in stages. There is no single CO₂ price, and no law says which one a
supplier's customers owe: that depends on what the supplier bought when.

| Stage | 2026 | 2027 | Law | Field |
|---|--:|--:|---|---|
| Auctions, lowest price | 55 EUR/t | 55 EUR/t | § 10 Abs. 2 BEHG | `min` |
| Auctions, highest price | 65 EUR/t | 65 EUR/t | § 10 Abs. 2 BEHG | `max` |
| What the auctions ended at | 65 EUR/t | not yet | § 10 Abs. 1 BEHG | `result` |
| Sale after the auctions, any quantity | 68 EUR/t | 71 EUR/t | § 14 BEHV | `sale` |
| Later purchase, until 31 August of the next year, up to 10 % | 70 EUR/t | 73 EUR/t | § 15 BEHV | `later` |

All eleven auctions of 2026, from July to September, ended at the highest price of the corridor, 65 EUR, as the
[Deutsche Emissionshandelsstelle](https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/verkauf-versteigerung_node.html)
reports.

```rust
use abgaben::{CarbonPrice, carbon_price};

let CarbonPrice::Auction { min, max, result, sale, later, .. } = carbon_price(2026).unwrap() else {
    unreachable!()
};
assert_eq!([min.value, max.value, sale.value, later.value].map(|p| p.to_string()), ["55", "65", "68", "70"]);
assert_eq!(result.unwrap().to_string(), "65 EUR/t");
```

Match with `..`: the variant is `#[non_exhaustive]`, so a later stage can be added without breaking your code.

## Is a stated price possible? {#admits}

A CO₂ price that a supplier, a tariff sheet or a form states can be tested against the year: `admits` is true for
the fixed price of a fixed year, and in 2026 and 2027 for any price in the corridor, the sale price and the later
price (§ 10 Abs. 2 BEHG, §§ 14, 15 BEHV).

```rust
use abgaben::{CARBON_PRICE_YEARS, carbon_price};
use rust_decimal_macros::dec;

assert!(carbon_price(2024).unwrap().admits(dec!(45)));
assert!(!carbon_price(2024).unwrap().admits(dec!(55))); // the price of 2025

let law = carbon_price(2026).unwrap();
assert!(law.admits(dec!(61.37)) && law.admits(dec!(68)) && law.admits(dec!(70)));
assert!(!law.admits(dec!(66.50)) && !law.admits(dec!(80)));

assert_eq!(CARBON_PRICE_YEARS, 2021..=2027);
```

It tests the price of one certificate bought from the state. An average over stages, such as 66.50 EUR from half at
65 and half at 68, is not admitted, nor is a price paid to another company: judge those yourself.

## Landlord and tenant {#landlord-and-tenant}

The Kohlendioxidkostenaufteilungsgesetz (CO2KostAufG) splits the CO₂ cost of heating a rented home between
landlord and tenant, by the building's emissions per square metre. The share is left to you; the price it is
computed with is in § 4 CO2KostAufG. It is not what a supplier paid, and it goes by the year of delivery:

| Years | Price | Law |
|---|---|---|
| 2021 to 2025 | the fixed price | § 4 Abs. 1 Nr. 1 |
| 2026 | 60 EUR/t, the middle of the corridor | § 4 Abs. 1 Nr. 2 |
| 2027 | 65 EUR/t | § 4 Abs. 1 Nr. 3 |

From 2027 it is the average of the auctions from 1 July to 30 November of the year before, which the
Umweltbundesamt publishes ten working days before the year begins.

```rust
use abgaben::carbon_price_for_cost_sharing;

let price = carbon_price_for_cost_sharing(2027).unwrap();
assert_eq!(price.to_string(), "65 EUR/t");
assert!(price.source.url.starts_with("https://www.dehst.de/"));
```

## District heating {#network-heat}

Heat from a network takes another price for the part that comes from plants in the European emissions trading system
(EU ETS 1): the average of the German auctions in the calendar year before the bill (§ 3 Abs. 4 Nr. 4 b CO2KostAufG).

| Bill issued in | 2023 | 2024 | 2025 | 2026 | 2027 |
|---|--:|--:|--:|--:|--:|
| EUR/t | 80.40 | 83.68 | 65.01 | 73.86 | 80.63 |

It goes by **the year of the bill**, whatever year the heat was delivered in. The rest of the heat takes the
[price above](#landlord-and-tenant), by the year of delivery.

```rust
use abgaben::{carbon_price_for_cost_sharing, carbon_price_for_network_heat};

// Heat delivered in 2026, billed in 2027:
let from_ets_plants = carbon_price_for_network_heat(2027).unwrap();
let the_rest = carbon_price_for_cost_sharing(2026).unwrap();
assert_eq!([from_ets_plants, the_rest].map(|price| price.to_string()), ["80.63 EUR/t", "60 EUR/t"]);
```

The emissions and the share of such plants are on the heat supplier's bill; a network has no standard factor.

## From a tonne to a bill {#per-unit}

A price per tonne becomes a price per kilowatt-hour, litre or kilogram with the standard emission factors:
see [Heating](@/docs/heating.md#carbon-cost). At 65 EUR/t a kilowatt-hour of natural gas carries
1.17906516 ct of CO₂ cost, a litre of heating oil 17.395846 ct.
