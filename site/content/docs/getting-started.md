+++
title = "Getting started"
description = "Install abgaben and read the electricity tax, the levies, a household's kilowatt-hour and the CO₂ cost of heating, each with its law and source."
weight = 10
updated = 2026-12-24

[extra]
search_title = "Getting started: German energy levies and taxes in Rust"
+++

## Install

```sh
cargo add abgaben
cargo add rust_decimal_macros   # for dec!(…) literals
```

abgaben needs Rust 1.85 or newer, builds without `std` and allocates nothing. Its one dependency,
`rust_decimal`, is re-exported as `abgaben::Decimal`. For JSON, turn on the `serde` feature:

```sh
cargo add abgaben --features serde
```

## One figure

Every function takes the calendar year and returns a [`Rate`](@/docs/answers-and-errors.md): the figure with
its official name, unit, law and source.

```rust
use abgaben::{ElectricityUse, Error, electricity_tax};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let tax = electricity_tax(2026, ElectricityUse::Ordinary)?;
    assert_eq!(tax.value, dec!(2.05));
    assert_eq!(tax.to_string(), "2.05 ct/kWh");
    assert_eq!(format!("{tax:#}"), "Stromsteuer: 2.05 ct/kWh (§ 3 StromStG)");
    assert_eq!(tax.source.url, "https://www.gesetze-im-internet.de/stromstg/__3.html");
    Ok(())
}
```

`{}` prints figure and unit, `{:#}` adds name and law. Every figure is net of value added tax.

## A household's kilowatt-hour

What the state and the grid levies add to a kilowatt-hour of electricity: the tax, the three levies of
[consumer group A′](@/docs/electricity.md#consumer-groups), and the ceiling of the
[concession fee](@/docs/concession-fee.md) in a town of 80,000.

```rust
use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Error, Municipality, concession_fee_cap,
    electricity_tax, levies,
};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let town = Municipality::with_population(80_000);
    let mut rates = vec![electricity_tax(2027, ElectricityUse::Ordinary)?];
    rates.extend(levies(2027, ConsumerGroup::A)?);
    rates.push(concession_fee_cap(ConcessionFee::Electricity(town)));

    for rate in &rates {
        println!("{rate:#}");
        if let Some(why) = rate.reservation {
            println!("  may change: {why}");
        }
    }
    let sum: Decimal = rates.iter().map(|rate| rate.value).sum();
    assert_eq!(sum, dec!(5.311)); // ct/kWh, net
    Ok(())
}
```

The same program is in the repository: `cargo run --example household -- 2027`.

## The CO₂ cost of heating

The CO₂ price is per tonne; a bill is per kilowatt-hour, litre or kilogram. `carbon_cost` converts with the
standard values of the ordinance, per *billed* unit, at the price you state: a supplier's own cost, or the
[price landlords and tenants share by](@/docs/co2.md#landlord-and-tenant).

```rust
use abgaben::{Error, Fuel, carbon_cost, carbon_price_for_cost_sharing, energy_tax};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let price = carbon_price_for_cost_sharing(2026)?.value; // 60 EUR/t
    let gas = carbon_cost(2026, Fuel::NaturalGas, price)?;
    assert_eq!(gas.to_string(), "1.08836784 ct/kWh");

    let oil = carbon_cost(2026, Fuel::HeatingOil, dec!(65))?;
    assert_eq!(oil.to_string(), "17.395846 ct/l");

    let tax = energy_tax(2026, Fuel::HeatingOil)?;
    assert_eq!(tax.to_string(), "6.135 ct/l");
    Ok(())
}
```

The result is exact. A price with so many decimal places that the product would have to be rounded is an
[error](@/docs/answers-and-errors.md#errors), never a silently shortened number.

## When a year is missing

A year that has not been published is an error, never the year before:

{{ load_data(path="includes/snippet-error.md", format="plain") }}

Ask for the next year in your code and fall back deliberately, or update the crate. Where the law sets a day
for the publication, the error carries it in [`due`](@/docs/answers-and-errors.md#errors). When each year's figures
are published is on [Verification](@/docs/verification.md#calendar).

## What next

- [All figures](@/docs/figures.md): every figure of every year held on one page.
- [Electricity](@/docs/electricity.md), [Heating](@/docs/heating.md), [CO₂ price](@/docs/co2.md) and
  [Concession fee](@/docs/concession-fee.md): the law behind each figure.
- [Answers and errors](@/docs/answers-and-errors.md): `Rate`, `Source`, reservations, JSON.
