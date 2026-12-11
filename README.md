# abgaben

[![crates.io](https://img.shields.io/crates/v/abgaben.svg)](https://crates.io/crates/abgaben)
[![docs.rs](https://img.shields.io/docsrs/abgaben)](https://docs.rs/abgaben)
[![CI](https://github.com/hupe1980/abgaben/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/abgaben/actions/workflows/ci.yml)

German energy levies and taxes by year, in Rust, each with its law and its source.

For anyone who quotes, compares or bills electricity and gas in Germany, or calculates what a kilowatt-hour costs a
household, a heat pump or a car.

```sh
cargo add abgaben
```

```rust
use abgaben::{ConsumerGroup, ElectricityUse, chp_levy, electricity_tax, grid_use_surcharge};

fn main() -> Result<(), abgaben::Error> {
    println!("{}", electricity_tax(2026, ElectricityUse::Ordinary)?); // 2.05 ct/kWh
    println!("{}", chp_levy(2026)?);                                  // 0.446 ct/kWh

    let surcharge = grid_use_surcharge(2027, ConsumerGroup::A)?;
    println!("{surcharge}, {}", surcharge.law);                       // 2.027 ct/kWh, § 19 Abs. 2 StromNEV, …
    println!("{:?}", surcharge.reservation);                          // published under a condition: says which

    println!("{}", chp_levy(2028).unwrap_err()); // no CHP levy for 2028: this version holds 2023 to 2027
    Ok(())
}
```

## What it holds

| | Electricity | Gas |
|---|---|---|
| Tax | Stromsteuer 2021–2027, with the reduced rates for rail and shore power | Energiesteuer for heating 2021–2027 |
| Levies | KWKG-Umlage, Offshore-Netzumlage, § 19 StromNEV surcharge by consumer group, 2023–2027 | – |
| Concession fee | ceilings by size of municipality | the same |
| CO₂ | – | BEHG price 2021–2027, the price for sharing costs with tenants 2021–2026, emission factor per billed kWh |

## What you can rely on

- **A missing year is an error,** never last year's rate.
- **Every rate says where it comes from,** and whether it was published under a condition.
- **Exact decimals,** net of value added tax, `no_std`, one dependency.
- **Checked against the source.** The tests hold every figure a second time, and
  [a script](tools/check_sources.py) reads the operators' pages and the laws again every week.

## Two traps it helps you avoid

- **Gas is billed by gross calorific value, but the CO₂ factor refers to the net one.** Multiplying by 3.6 instead of
  3.2508 GJ/MWh overstates the CO₂ cost by about 11 %. `gas_emission_factor` has the conversion in it.
- **There is more than one CO₂ price.** What a supplier paid in 2026 and 2027 lies between the auction's lowest price and
  the higher price of the sale afterwards; what landlords and tenants share follows a figure of its own.

## What it leaves to you

Exemptions and refunds, the concession fee a municipality has actually agreed, grid fees, value added tax and the bill
itself. Not tax or legal advice: the law and the publication decide.

## Status

Early: the API can change before 1.0. A new year is added when it is published.

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
