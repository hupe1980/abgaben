//! German energy levies and taxes by calendar year, each with its name, its law and a link to its source.
//!
//! | What | Function | Years |
//! |---|---|---|
//! | The three levies on electricity together | [`levies`] | 2023–2027 |
//! | CHP levy (KWKG-Umlage) | [`chp_levy`] | 2023–2027 |
//! | Offshore grid levy (Offshore-Netzumlage) | [`offshore_levy`] | 2023–2027 |
//! | Surcharge for special grid use (§ 19 StromNEV-Umlage) | [`grid_use_surcharge`] | 2023–2027 |
//! | Electricity tax (Stromsteuer) | [`electricity_tax`] | 2003–2027, rail from 2004, shore power from 2012 |
//! | Energy tax (Energiesteuer) on gas, heating oil, liquid gas | [`energy_tax`] | 2021–2027 |
//! | Ceiling of the concession fee (Konzessionsabgabe) | [`concession_fee_cap`] | as in force |
//! | National CO₂ price (BEHG) | [`carbon_price`] | 2021–2027 |
//! | Which sale and provision a stated CO₂ price stems from | [`CarbonPrice::certificate`] | 2021–2027 |
//! | CO₂ price for sharing costs between landlord and tenant | [`carbon_price_for_cost_sharing`] | 2021–2027 |
//! | The same for heat from a network with EU ETS 1 plants, by the year of the bill | [`carbon_price_for_network_heat`] | 2023–2027 |
//! | CO₂ per kilowatt-hour, litre or kilogram of fuel | [`emission_factor`] | 2021–2027 |
//! | CO₂ cost of the same at your certificate price | [`carbon_cost`] | 2021–2027 |
//!
//! The years held are values too: [`LEVY_YEARS`], [`ENERGY_TAX_YEARS`], [`CARBON_PRICE_YEARS`], [`COST_SHARING_YEARS`],
//! [`NETWORK_HEAT_YEARS`], [`EMISSION_FACTOR_YEARS`] and [`ElectricityUse::years`].
//!
//! All figures on one page: [RATES.md](https://github.com/hupe1980/abgaben/blob/main/RATES.md). The law behind
//! each, explained: <https://hupe1980.github.io/abgaben/>.
//!
//! ```
//! use abgaben::{ConsumerGroup, Error, chp_levy, levies};
//! use rust_decimal_macros::dec;
//!
//! for levy in levies(2026, ConsumerGroup::A)? {
//!     println!("{}: {levy}, {}", levy.name, levy.source.url);
//! }
//!
//! let levy = chp_levy(2026)?;
//! assert_eq!(levy.value, dec!(0.446));
//! assert_eq!(levy.to_string(), "0.446 ct/kWh");
//! assert_eq!(format!("{levy:#}"), "KWKG-Umlage: 0.446 ct/kWh (§ 12 EnFG, § 26 KWKG)");
//!
//! // Nobody has published 2028 yet, so there is no answer, but a hint.
//! assert_eq!(
//!     chp_levy(2028).unwrap_err().to_string(),
//!     "no CHP levy for 2028: this version holds 2023 to 2027; \
//!      the operators publish a year by 25 October of the year before"
//! );
//! # Ok::<(), Error>(())
//! ```
//!
//! # At compile time
//!
//! Every lookup is a `const fn`. A figure in a `const` costs nothing at run time, and a missing year stops the build:
//!
//! ```
//! use abgaben::{ElectricityUse, Rate, electricity_tax};
//!
//! const TAX: Rate = match electricity_tax(2027, ElectricityUse::Ordinary) {
//!     Ok(rate) => rate,
//!     Err(_) => panic!("no electricity tax for this year"),
//! };
//! assert_eq!(TAX.to_string(), "0.1 ct/kWh");
//! ```
//!
//! ```compile_fail,E0080
//! const LEVY: abgaben::Rate = match abgaben::chp_levy(2028) {
//!     Ok(rate) => rate,
//!     Err(_) => panic!("no CHP levy for this year"),
//! };
//! ```
//!
//! # Principles
//!
//! - **A missing year is an error,** never the neighbouring year's rate.
//! - **Every rate explains itself:** official name, law, a link to the source and the day it was read.
//! - **What may still change says so** in [`Rate::reservation`].
//! - **Exact.** Decimals only. A result that would have to be rounded is an error.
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
mod fuel;
mod levies;
mod taxes;

use core::fmt;
use core::ops::RangeInclusive;

pub use carbon::{
    CARBON_PRICE_YEARS, COST_SHARING_YEARS, CarbonPrice, EMISSION_FACTOR_YEARS, NETWORK_HEAT_YEARS,
    carbon_cost, carbon_price, carbon_price_for_cost_sharing, carbon_price_for_network_heat, emission_factor,
};
pub use concession::{ConcessionFee, Municipality, concession_fee_cap};
pub use fuel::Fuel;
pub use levies::{ConsumerGroup, LEVY_YEARS, chp_levy, grid_use_surcharge, levies, offshore_levy};
pub use rust_decimal::Decimal;
pub use taxes::{ENERGY_TAX_YEARS, ElectricityUse, electricity_tax, energy_tax};

/// The unit of a [`Rate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Unit {
    /// Cents per kilowatt-hour. For natural gas: of gross calorific value (Brennwert), as billed.
    CentPerKwh,
    /// Cents per litre.
    CentPerLitre,
    /// Cents per kilogram.
    CentPerKilogram,
    /// Euros per tonne of CO₂, the same as per emission certificate.
    EuroPerTonne,
    /// Kilograms of CO₂ per kilowatt-hour of gross calorific value (Brennwert).
    KilogramPerKwh,
    /// Kilograms of CO₂ per litre.
    KilogramPerLitre,
    /// Kilograms of CO₂ per kilogram of fuel.
    KilogramPerKilogram,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::CentPerKwh => "ct/kWh",
            Self::CentPerLitre => "ct/l",
            Self::CentPerKilogram => "ct/kg",
            Self::EuroPerTonne => "EUR/t",
            Self::KilogramPerKwh => "kg/kWh",
            Self::KilogramPerLitre => "kg/l",
            Self::KilogramPerKilogram => "kg/kg",
        })
    }
}

/// Where a figure was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Source {
    /// The law with its last amendment, or the publisher.
    pub title: &'static str,
    /// The page that shows the figure, ready to open.
    pub url: &'static str,
    /// The day it was read.
    pub read: Date,
}

/// One figure that explains itself. Net of value added tax.
///
/// `{}` shows the figure with its unit, `{:#}` adds name and law.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Rate {
    /// The official German name in that year, as it belongs on a bill.
    pub name: &'static str,
    /// The figure, exact.
    pub value: Decimal,
    /// What the figure is counted in.
    pub unit: Unit,
    /// The provision it rests on.
    pub law: &'static str,
    /// Where it was read, and when.
    pub source: Source,
    /// Why it may still change, if it may.
    pub reservation: Option<&'static str>,
}

impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "{}: {} {} ({})", self.name, self.value, self.unit, self.law)
        } else {
            write!(f, "{} {}", self.value, self.unit)
        }
    }
}

/// A calendar day. `{}` shows it as `YYYY-MM-DD`, and so does `serde`.
///
/// ```
/// use abgaben::{ConsumerGroup, Date, Error, levies};
/// let Err(Error::NoData { due, .. }) = levies(2028, ConsumerGroup::A) else { unreachable!() };
/// assert_eq!(due, Some(Date { year: 2027, month: 10, day: 25 }));
/// assert_eq!(due.unwrap().to_string(), "2027-10-25");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The year.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month.
    pub day: u8,
}

impl Date {
    const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Date {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Why there is no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The crate holds no figure for this year. Update the crate, or supply the figure yourself.
    #[non_exhaustive]
    NoData {
        /// What was asked for.
        what: &'static str,
        /// The year asked for.
        year: i32,
        /// The first year held.
        first: i32,
        /// The last year held.
        last: i32,
        /// When later years are published, or why there are none.
        next: &'static str,
        /// The day by which the law wants this year published, where it names one and the year is a later one:
        /// the levies by 25 October of the year before, the price for network heat by 31 March.
        due: Option<Date>,
    },
    /// The price is negative, or has too many digits for an exact result.
    InvalidPrice,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoData { what, year, first, last, next, .. } => {
                write!(f, "no {what} for {year}: this version holds {first} to {last}")?;
                if year > last { write!(f, "; {next}") } else { Ok(()) }
            }
            Self::InvalidPrice => {
                f.write_str("the price is negative or has too many digits for an exact result")
            }
        }
    }
}

impl core::error::Error for Error {}

/// `digits` with `scale` decimal places, so a table reads like the publication: `decimal(446, 3)` is 0.446.
const fn decimal(digits: u32, scale: u32) -> Decimal {
    Decimal::from_parts(digits, 0, 0, false, scale)
}

/// Refuses a year outside `years`, naming both ends. `due` is the month and day the law names for a later year, and how
/// many years before that year it falls.
const fn within(
    what: &'static str,
    year: i32,
    years: &RangeInclusive<i32>,
    next: &'static str,
    due: Option<(i32, u8, u8)>,
) -> Result<(), Error> {
    let (first, last) = (*years.start(), *years.end());
    if first <= year && year <= last {
        return Ok(());
    }
    let due = match due {
        Some((years_before, month, day)) if year > last => Some(Date::new(year - years_before, month, day)),
        _ => None,
    };
    Err(Error::NoData { what, year, first, last, next, due })
}

/// `?` for a `const fn`.
macro_rules! check {
    ($result:expr) => {
        if let Err(error) = $result {
            return Err(error);
        }
    };
}
use check;

/// The Rust examples in README.md and on the website, compiled and run by `cargo test`.
#[cfg(doctest)]
mod examples {
    macro_rules! pages {
        ($($name:ident = $path:literal),+ $(,)?) => { $(#[doc = include_str!($path)] struct $name;)+ };
    }
    pages! {
        Readme = "../README.md",
        GettingStarted = "../site/content/docs/getting-started.md",
        Electricity = "../site/content/docs/electricity.md",
        Heating = "../site/content/docs/heating.md",
        Co2 = "../site/content/docs/co2.md",
        ConcessionFee = "../site/content/docs/concession-fee.md",
        AnswersAndErrors = "../site/content/docs/answers-and-errors.md",
        GettingStartedDe = "../site/content/docs/getting-started.de.md",
        ElectricityDe = "../site/content/docs/electricity.de.md",
        HeatingDe = "../site/content/docs/heating.de.md",
        Co2De = "../site/content/docs/co2.de.md",
        ConcessionFeeDe = "../site/content/docs/concession-fee.de.md",
        AnswersAndErrorsDe = "../site/content/docs/answers-and-errors.de.md",
        SnippetRate = "../site/includes/snippet-rate.md",
        SnippetError = "../site/includes/snippet-error.md",
    }
}
