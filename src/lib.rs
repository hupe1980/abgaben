//! German energy levies and taxes by calendar year, each with its law and its source.
//!
//! | What | Function | Years |
//! |---|---|---|
//! | Electricity tax (Stromsteuer) | [`electricity_tax`] | 2021–2027 |
//! | Energy tax on natural gas for heating (Energiesteuer) | [`gas_tax`] | 2021–2027 |
//! | CHP levy (KWKG-Umlage) | [`chp_levy`] | 2023–2027 |
//! | Offshore grid levy (Offshore-Netzumlage) | [`offshore_levy`] | 2023–2027 |
//! | Surcharge for special grid use (§ 19 StromNEV-Umlage) | [`grid_use_surcharge`] | 2023–2027 |
//! | Ceiling of the concession fee (Konzessionsabgabe) | [`concession_fee_cap`] | as in force |
//! | National CO₂ price (BEHG) | [`carbon_price`] | 2021–2027 |
//! | CO₂ price for sharing costs between landlord and tenant | [`carbon_price_for_cost_sharing`] | 2021–2026 |
//! | CO₂ per kilowatt-hour of natural gas | [`gas_emission_factor`] | 2021–2027 |
//!
//! ```
//! use abgaben::{ConsumerGroup, Error, chp_levy, grid_use_surcharge};
//! use rust_decimal_macros::dec;
//!
//! let levy = chp_levy(2026)?;
//! assert_eq!(levy.value, dec!(0.446));
//! assert_eq!(levy.to_string(), "0.446 ct/kWh");
//!
//! // Published under a condition: the rate says so.
//! assert!(grid_use_surcharge(2027, ConsumerGroup::A)?.reservation.is_some());
//!
//! // Nobody has published 2028 yet, so there is no answer.
//! assert!(matches!(chp_levy(2028), Err(Error::NoData { .. })));
//! # Ok::<(), Error>(())
//! ```
//!
//! # Principles
//!
//! - **A missing year is an error,** never the neighbouring year's rate.
//! - **Every rate names its law and its source,** and the reservation it was published under.
//! - **Exact.** Decimals only, unrounded.
//! - **Net.** No value contains value added tax.
//! - **Small.** `no_std`, no allocation, no I/O, one dependency (`rust_decimal`).
//!
//! # What it leaves to you
//!
//! Whether a customer is exempt or gets money back (§§ 9, 9a, 9b StromStG, §§ 21 ff. EnFG), the fee a municipality has
//! actually agreed, grid fees, value added tax and the bill itself. This is not tax or legal advice: the law
//! and the publication decide.
//!
//! # Features
//!
//! - `serde`: `Serialize` for answers, with decimals as strings; `Serialize` and `Deserialize` for inputs.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod carbon;
mod concession;
mod levies;
mod taxes;

use core::fmt;

pub use carbon::{
    CarbonPrice, carbon_cost_of_gas, carbon_price, carbon_price_for_cost_sharing, gas_emission_factor,
};
pub use concession::{ConcessionFee, Municipality, concession_fee_cap};
pub use levies::{ConsumerGroup, chp_levy, grid_use_surcharge, offshore_levy};
pub use rust_decimal::Decimal;
pub use taxes::{ElectricityUse, electricity_tax, gas_tax};

/// The unit of a [`Rate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Unit {
    /// Cents per kilowatt-hour. For natural gas: of gross calorific value (Brennwert), as billed.
    CentPerKwh,
    /// Euros per tonne of CO₂, the same as per emission certificate.
    EuroPerTonne,
    /// Kilograms of CO₂ per kilowatt-hour of gross calorific value (Brennwert).
    KilogramPerKwh,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::CentPerKwh => "ct/kWh",
            Self::EuroPerTonne => "EUR/t",
            Self::KilogramPerKwh => "kg/kWh",
        })
    }
}

/// One published figure, with where it comes from. Net of value added tax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Rate {
    /// The figure, exact.
    pub value: Decimal,
    /// What the figure is counted in.
    pub unit: Unit,
    /// The provision it rests on.
    pub law: &'static str,
    /// The text or publication it was read from, and when.
    pub source: &'static str,
    /// The condition it was published under, if it may still change.
    pub reservation: Option<&'static str>,
}

impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
    }
}

/// Why there is no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The crate holds no figure for this year. Update the crate, or supply the figure yourself.
    NoData {
        /// What was asked for.
        what: &'static str,
        /// The year asked for.
        year: i32,
        /// The first year held.
        first: i32,
        /// The last year held.
        last: i32,
    },
    /// The price is negative or too large to calculate with.
    InvalidPrice,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoData { what, year, first, last } => {
                write!(f, "no {what} for {year}: this version holds {first} to {last}")
            }
            Self::InvalidPrice => f.write_str("the price is negative or too large"),
        }
    }
}

impl core::error::Error for Error {}

/// `thousandths` of the unit, so a table reads like the publication.
const fn milli(thousandths: u32) -> Decimal {
    Decimal::from_parts(thousandths, 0, 0, false, 3)
}

/// `hundredths` of the unit.
const fn centi(hundredths: u32) -> Decimal {
    Decimal::from_parts(hundredths, 0, 0, false, 2)
}

/// `[first, last]` as a check that names both ends.
fn within(what: &'static str, year: i32, first: i32, last: i32) -> Result<(), Error> {
    if (first..=last).contains(&year) { Ok(()) } else { Err(Error::NoData { what, year, first, last }) }
}

/// The row of `table` for `year`. Tables are sorted and without gaps; a test checks it.
fn row<T: Copy>(what: &'static str, table: &[(i32, T)], year: i32) -> Result<T, Error> {
    let first = table.first().map_or(0, |r| r.0);
    let last = table.last().map_or(0, |r| r.0);
    table.iter().find(|r| r.0 == year).map(|r| r.1).ok_or(Error::NoData { what, year, first, last })
}
