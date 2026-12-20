+++
title = "CO₂ price"
description = "The BEHG CO₂ price 2021–2027: fixed price, the 55–65 EUR corridor, auction result, § 14 and § 15 BEHV prices, and the CO2KostAufG price for landlord and tenant."
weight = 50
updated = 2026-12-20

[extra]
search_title = "BEHG CO₂ price 2026 and 2027: corridor, auction, sale, CO2KostAufG"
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
reports. The corridor for 2027 and the sale prices were set by the amendment of 30 November 2026.

```rust
use abgaben::{CarbonPrice, carbon_price};

let CarbonPrice::Auction { min, max, result, sale, later, .. } = carbon_price(2026).unwrap() else {
    unreachable!()
};
assert_eq!([min.value, max.value, sale.value, later.value].map(|p| p.to_string()), ["55", "65", "68", "70"]);
assert_eq!(result.unwrap().to_string(), "65 EUR/t");
```

Match with `..`: the variant is `#[non_exhaustive]`, so a later stage can be added without breaking your code.

## Landlord and tenant {#landlord-and-tenant}

The Kohlendioxidkostenaufteilungsgesetz (CO2KostAufG) splits the CO₂ cost of heating a rented home between
landlord and tenant, by the building's emissions per square metre. The share is left to you; the price it is
computed with is in § 4 CO2KostAufG, and it is not what a supplier paid:

| Years | Price | Law |
|---|---|---|
| 2021 to 2025 | the fixed price | § 4 Abs. 1 Nr. 1 |
| 2026 | 60 EUR/t, the middle of the corridor | § 4 Abs. 1 Nr. 2 |
| from 2027 | the average of the auctions from 1 July to 30 November of the year before, published by the Umweltbundesamt ten working days before the year begins | § 4 Abs. 1 Nr. 3 |

Every auction of 2026 ended at 65 EUR, and the Deutsche Emissionshandelsstelle in the Umweltbundesamt published
65 EUR for 2027 on 11 December 2026. abgaben cites that page.

```rust
use abgaben::carbon_price_for_cost_sharing;

let price = carbon_price_for_cost_sharing(2027).unwrap();
assert_eq!(price.to_string(), "65 EUR/t");
assert_eq!(price.reservation, None);
assert!(price.source.url.starts_with("https://www.dehst.de/"));
```

Heat from a network fed at least partly by plants in the European emissions trading system uses another price
for that part (80.63 EUR for bills in 2027, § 3 Abs. 4 Nr. 4 b CO2KostAufG). abgaben does not hold it: it covers
fuels, not heat deliveries.

## From a tonne to a bill {#per-unit}

A price per tonne becomes a price per kilowatt-hour, litre or kilogram with the standard emission factors:
see [Heating](@/docs/heating.md#carbon-cost). At 65 EUR/t a kilowatt-hour of natural gas carries
1.17906516 ct of CO₂ cost, a litre of heating oil 17.395846 ct.
