# abgaben

[![crates.io](https://img.shields.io/crates/v/abgaben.svg)](https://crates.io/crates/abgaben)
[![docs.rs](https://img.shields.io/docsrs/abgaben)](https://docs.rs/abgaben)
[![CI](https://github.com/hupe1980/abgaben/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/abgaben/actions/workflows/ci.yml)

German energy levies and taxes by year, in Rust. Every figure carries its official name, its law, a link to the page
it was read from and the day it was read.

For anyone who quotes, compares or bills electricity, gas or heating oil in Germany, or calculates what a kilowatt-hour
costs a household, a heat pump or a car.

**[Website](https://hupe1980.github.io/abgaben/)** ·
**[All figures on one page](RATES.md)** ·
**[API reference](https://docs.rs/abgaben)**

```sh
cargo add abgaben
```

```rust
use abgaben::{ConsumerGroup, ElectricityUse, Fuel, carbon_cost, electricity_tax, levies};
use rust_decimal_macros::dec;

fn main() -> Result<(), abgaben::Error> {
    // Name, figure, unit and law in one line.
    let tax = electricity_tax(2027, ElectricityUse::Ordinary)?;
    assert_eq!(format!("{tax:#}"), "Stromsteuer: 0.1 ct/kWh (§ 16 Abs. 2 StromStG)");

    // The three levies on a household's kilowatt-hour, each with its source.
    for levy in levies(2027, ConsumerGroup::A)? {
        println!("{levy:#}  {}", levy.source.url);
    }

    // The CO₂ in a billed kilowatt-hour of natural gas, at 65 EUR per tonne. Exact, or an error.
    let co2 = carbon_cost(2026, Fuel::NaturalGas, dec!(65))?;
    assert_eq!(co2.to_string(), "1.17906516 ct/kWh");

    // A year nobody has published yet is an error that says when to expect it.
    let error = levies(2028, ConsumerGroup::A).unwrap_err();
    assert!(error.to_string().ends_with("the operators publish a year by 25 October of the year before"));
    Ok(())
}
```

## What it holds

| | Electricity | Natural gas, heating oil, liquid gas |
|---|---|---|
| Tax | Stromsteuer 2003–2027, with the reduced rates for rail (from 2004) and shore power (from 2012) | Energiesteuer for heating 2021–2027 |
| Levies | KWKG-Umlage, Offshore-Netzumlage and the Aufschlag für besondere Netznutzung (§ 19 StromNEV) by consumer group, 2023–2027 | – |
| Concession fee | ceilings by size of municipality | the same, for gas |
| CO₂ | – | BEHG price 2021–2027 with every stage of the 2026 and 2027 sales, and a check whether a stated price is one of them; the prices landlords and tenants share by, 2021–2027, and for district heating, 2023–2027; CO₂ per billed kWh, litre or kilogram, and what it costs at your price |

## What you can rely on

- **A missing year is an error,** never last year's rate. The error says which years are held and when the next one
  is published, with the day where the law sets one (`Error::NoData::due`). `LEVY_YEARS`, `CARBON_PRICE_YEARS` and
  `ElectricityUse::years` hold the years, to ask before you call.
- **Every figure explains itself:** `{:#}` prints name, figure and law; `rate.source` has the link and the reading
  date; `rate.reservation` says why a figure may still change.
- **Exact.** Decimals only, net of value added tax. A product that would have to be rounded is an error, not a
  silently rounded number.
- **Checked against the source.** The tests hold every figure a second time, typed from the publication, and
  [a script](tools/check_sources.py) compares them with the official pages before every release. It fails if a law was
  amended or a publication is due.
- **Small.** `no_std`, no allocation, no I/O, one dependency (`rust_decimal`). Optional `serde`.

## Four traps it keeps you out of

- **Gas is billed by gross calorific value, but the CO₂ factor refers to the net one.** Converting with 3.6 instead
  of 3.2508 GJ/MWh overstates the CO₂ cost by about 11 %. `emission_factor` and `carbon_cost` work per billed
  kilowatt-hour.
- **There is more than one CO₂ price in 2026 and 2027.** Certificates are auctioned within a corridor (55 to 65 EUR;
  every auction of 2026 ended at 65), then sold at 68 or 71 EUR, then for a limited time at 70 or 73 EUR. What a
  supplier passes on depends on what it bought when. `carbon_price` returns every stage, and
  `CarbonPrice::admits` tells whether a price someone states is one of them.
- **Landlords and tenants share by prices of their own.** 65 EUR for fuel delivered in 2027
  (`carbon_price_for_cost_sharing`), but 80.63 EUR on bills issued in 2027 for district heating from plants in the
  European trading system (`carbon_price_for_network_heat`).
- **The Stromsteuer of 2027 is a one-year rate.** 0.1 ct/kWh instead of 2.05, and rail loses its reduction. A bill
  spanning 2026 and 2027 shows both rates; ask `electricity_tax` for each year.

## What it leaves to you

Exemptions and refunds (§§ 9, 9a, 9b StromStG, §§ 21 ff. EnFG), the concession fee a municipality has actually agreed,
grid fees, value added tax and the bill itself. Not tax or legal advice: the law and the publication decide.

## Status

Before 1.0 the API may change. A new year is added when it is published: the levies by 25 October, the taxes when the
law is read again, the CO₂ price for sharing costs in December.

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
