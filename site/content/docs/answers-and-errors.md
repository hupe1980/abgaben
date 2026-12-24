+++
title = "Answers and errors"
description = "What abgaben returns: Rate with name, value, unit, law, source and reservation; the two errors and the day a missing year is due; JSON with serde."
weight = 70
updated = 2026-12-24

[extra]
search_title = "Rate, Source and Error: the abgaben API"
+++

## Rate {#rate}

Every figure is a `Rate`, net of value added tax:

| Field | Type | Example |
|---|---|---|
| `name` | `&'static str` | `"KWKG-Umlage"`, the official German name in that year |
| `value` | `Decimal` | `0.451`, exact |
| `unit` | `Unit` | `CentPerKwh`, shown as `ct/kWh` |
| `law` | `&'static str` | `"§ 12 EnFG, § 26 KWKG"` |
| `source` | `Source` | where and when it was read, below |
| `reservation` | `Option<&'static str>` | why it may still change, if it may |

`{}` prints `0.451 ct/kWh`; `{:#}` prints `KWKG-Umlage: 0.451 ct/kWh (§ 12 EnFG, § 26 KWKG)`.

The units are `ct/kWh`, `ct/l`, `ct/kg` for what is billed, `EUR/t` for CO₂ prices, and `kg/kWh`, `kg/l`, `kg/kg`
for emission factors. A kilowatt-hour of natural gas is one of gross calorific value, as billed.

## Source {#source}

| Field | Example |
|---|---|
| `title` | `"netztransparenz.de, transmission system operators"`, or the law with its last amendment |
| `url` | the page that shows the figure, ready to open |
| `read` | `"2026-12-11"`, the day it was read |

Put `source.url` next to the figure in your own interface, and a reader can check it in one click.

## Reservation {#reservation}

`reservation` is `None` for a figure that is published and final. It is `Some(why)` for a figure that may still
change: calculated ahead of its publication, or taken from a law that is passed but not in the Federal Law Gazette.
No figure in this version carries one.

Decide what your program does with it: show it, ask for confirmation, or refuse to bill. A test of your own that
fails when a reservation appears is one line:

```rust
use abgaben::{ConsumerGroup, levies};

assert!(levies(2027, ConsumerGroup::A).unwrap().iter().all(|levy| levy.reservation.is_none()));
```

## CarbonPrice {#carbon-price}

`carbon_price(year)` returns a `CarbonPrice`: `Fixed(rate)` up to 2025, `Auction { min, max, result, sale, later }`
for 2026 and 2027. See [CO₂ price](@/docs/co2.md#auction). `admits(price)` tells whether the year's law
[admits a stated price](@/docs/co2.md#admits).

## Errors {#errors}

`Error` implements `core::error::Error` and `Display`.

| Variant | When | Message |
|---|---|---|
| `NoData { what, year, first, last, next, due, .. }` | the year is not held | `no CHP levy for 2028: this version holds 2023 to 2027; the operators publish a year by 25 October of the year before` |
| `InvalidPrice` | `carbon_cost` got a negative price, or one whose exact product does not fit a decimal | `the price is negative or has too many digits for an exact result` |

The `next` hint appears only for a year after the last one held. For a year before the first, there is
nothing to wait for. Where the law names a day for the publication, `due` holds it as a `Date`: the levies by
25 October of the year before (§ 11 EnFG), the price for network heat by 31 March (§ 4 Abs. 3 CO2KostAufG).

```rust
use abgaben::{ConsumerGroup, Date, Error, levies};

let Err(Error::NoData { due, .. }) = levies(2028, ConsumerGroup::A) else { unreachable!() };
assert_eq!(due, Some(Date { year: 2027, month: 10, day: 25 }));
assert_eq!(due.unwrap().to_string(), "2027-10-25");
```

To know the years before asking: `LEVY_YEARS`, `CARBON_PRICE_YEARS` and `ElectricityUse::years()`.

```rust
use abgaben::{Error, Fuel, carbon_cost};
use rust_decimal_macros::dec;

assert_eq!(carbon_cost(2026, Fuel::NaturalGas, dec!(-1)), Err(Error::InvalidPrice));
assert!(matches!(carbon_cost(2020, Fuel::NaturalGas, dec!(25)), Err(Error::NoData { first: 2021, .. })));
```

## JSON {#json}

With the `serde` feature every answer serializes, with decimals as strings so that nothing is lost:

```json
{
  "name": "KWKG-Umlage",
  "value": "0.451",
  "unit": "cent_per_kwh",
  "law": "§ 12 EnFG, § 26 KWKG",
  "source": {
    "title": "netztransparenz.de, transmission system operators",
    "url": "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/KWKG/KWKG-Umlage/KWKG-Umlagen-%C3%9Cbersicht/KWKG-Umlage-2027",
    "read": "2026-12-11"
  },
  "reservation": null
}
```

The inputs (`ConsumerGroup`, `ElectricityUse`, `Fuel`, `Municipality`, `ConcessionFee`) also deserialize, in
`snake_case`: `"heating_oil"`, `"rail_or_trolleybus"`.
