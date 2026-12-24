use core::ops::RangeInclusive;

use crate::{Decimal, Error, Rate, Source, Unit, milli, within};

/// The group a kilowatt-hour falls into for the [`grid_use_surcharge`].
///
/// The group belongs to a quantity, not to a customer: the first 1,000,000 kWh of a year at one point of
/// consumption are always group A′.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum ConsumerGroup {
    /// A′: the first 1,000,000 kWh of the year at a point of consumption. Every household.
    A,
    /// B′: what goes beyond 1,000,000 kWh, unless group C′ applies.
    B,
    /// C′: what goes beyond 1,000,000 kWh at manufacturers and railways whose electricity cost more than 4 % of
    /// turnover in the year before.
    C,
    /// Quantities privileged under § 21 EnFG: storage, charging points that feed back, storage gas.
    Storage,
}

/// One year of a levy as the transmission system operators published it.
struct Published {
    year: i32,
    thousandths: u32,
    name: &'static str,
    url: &'static str,
}

/// Rows of `year = thousandths of a cent`, under the name and page address the levy had in those years.
macro_rules! published {
    ($($name:literal at $page:literal { $($year:literal = $value:literal),+ })+) => {
        &[$($(Published {
            year: $year,
            thousandths: $value,
            name: $name,
            url: concat!(
                "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/", $page, $year
            ),
        }),+),+]
    };
}

const CHP: &[Published] = published! {
    "KWKG-Umlage" at "KWKG/KWKG-Umlage/KWKG-Umlagen-%C3%9Cbersicht/KWKG-Umlage-" {
        2023 = 357, 2024 = 275, 2025 = 277, 2026 = 446, 2027 = 451
    }
};

const OFFSHORE: &[Published] = published! {
    "Offshore-Netzumlage" at
    "Sonstige-Umlagen/Offshore-Netzumlage/Offshore-Netzumlagen-%C3%9Cbersicht/Offshore-Netzumlage-" {
        2023 = 591, 2024 = 656, 2025 = 816, 2026 = 941, 2027 = 1_143
    }
};

/// Group A′. B′ and C′ have been 0.050 and 0.025 in every year held.
const GRID_USE_A: &[Published] = published! {
    "§ 19 StromNEV-Umlage" at
    "Sonstige-Umlagen/Aufschlag-f%C3%BCr-besondere-Netznutzung-19-StromNEV-Umlage/%C3%9Cbersicht-Aufschlag-f%C3%BCr-besondere-Netznutzung/-19-StromNEV-Umlage-" {
        2023 = 417, 2024 = 643
    }
    "Aufschlag für besondere Netznutzung" at
    "Sonstige-Umlagen/Aufschlag-f%C3%BCr-besondere-Netznutzung-19-StromNEV-Umlage/%C3%9Cbersicht-Aufschlag-f%C3%BCr-besondere-Netznutzung/Aufschlag-f%C3%BCr-besondere-Netznutzung-" {
        2025 = 1_558, 2026 = 1_559, 2027 = 2_027
    }
};

/// The years for which the levies on electricity are held.
///
/// ```
/// use abgaben::{ConsumerGroup, LEVY_YEARS, levies};
/// for year in LEVY_YEARS {
///     let [chp, offshore, grid_use] = levies(year, ConsumerGroup::A)?;
///     println!("{year}: {chp}, {offshore}, {grid_use}");
/// }
/// # Ok::<(), abgaben::Error>(())
/// ```
pub const LEVY_YEARS: RangeInclusive<i32> = CHP[0].year..=CHP[CHP.len() - 1].year;

fn published(what: &'static str, table: &[Published], year: i32, law: &'static str) -> Result<Rate, Error> {
    // § 11 EnFG: by 25 October of the year before.
    let next = "the operators publish a year by 25 October of the year before";
    let (first, last) = (*LEVY_YEARS.start(), *LEVY_YEARS.end());
    within(what, year, (first, last), next, Some((1, 10, 25)))?;
    // Every table holds every year of `LEVY_YEARS`, as the test below checks.
    let row = table.iter().find(|row| row.year == year).ok_or(Error::NoData {
        what,
        year,
        first,
        last,
        next,
        due: None,
    })?;
    Ok(Rate {
        name: row.name,
        value: milli(row.thousandths),
        unit: Unit::CentPerKwh,
        law,
        source: Source {
            title: "netztransparenz.de, transmission system operators",
            url: row.url,
            read: "2026-12-11",
        },
        reservation: None,
    })
}

/// The three levies on a kilowatt-hour of electricity in a calendar year, so that none is forgotten:
/// [`chp_levy`], [`offshore_levy`] and [`grid_use_surcharge`].
///
/// ```
/// use abgaben::{ConsumerGroup, Decimal, levies};
/// use rust_decimal_macros::dec;
/// let levies = levies(2027, ConsumerGroup::A)?;
/// assert_eq!(levies.iter().map(|levy| levy.value).sum::<Decimal>(), dec!(3.621));
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
#[doc(alias = "Umlagen")]
pub fn levies(year: i32, group: ConsumerGroup) -> Result<[Rate; 3], Error> {
    Ok([chp_levy(year)?, offshore_levy(year)?, grid_use_surcharge(year, group)?])
}

/// The CHP levy (KWKG-Umlage) for a calendar year, for consumption without a privilege.
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
#[doc(alias = "KWKG-Umlage")]
pub fn chp_levy(year: i32) -> Result<Rate, Error> {
    published("CHP levy", CHP, year, "§ 12 EnFG, § 26 KWKG")
}

/// The offshore grid levy (Offshore-Netzumlage) for a calendar year, for consumption without a privilege.
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
#[doc(alias = "Offshore-Netzumlage")]
pub fn offshore_levy(year: i32) -> Result<Rate, Error> {
    published("offshore grid levy", OFFSHORE, year, "§ 12 EnFG, § 17f EnWG")
}

/// The surcharge for special grid use (Aufschlag für besondere Netznutzung, until 2024 § 19 StromNEV-Umlage).
///
/// The rate for 2024 is the one in force, raised in December 2023, not the one first published. The rate for
/// 2027 was first published under a condition, the federal grant for the transmission grid. The operators'
/// final tariffs of 2026-12-07 include the grant, so it stands.
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
#[doc(alias = "Aufschlag für besondere Netznutzung")]
#[doc(alias = "StromNEV-Umlage")]
pub fn grid_use_surcharge(year: i32, group: ConsumerGroup) -> Result<Rate, Error> {
    let law =
        if year < 2025 { "§ 19 Abs. 2 StromNEV" } else { "§ 19 Abs. 2 StromNEV, BNetzA BK8-24-001-A" };
    let a = published("surcharge for special grid use", GRID_USE_A, year, law)?;
    Ok(Rate {
        value: match group {
            ConsumerGroup::A => a.value,
            ConsumerGroup::B => milli(50),
            ConsumerGroup::C => milli(25),
            ConsumerGroup::Storage => Decimal::ZERO,
        },
        ..a
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_table_holds_every_year() {
        for table in [super::CHP, super::OFFSHORE, super::GRID_USE_A] {
            assert!(table.iter().map(|row| row.year).eq(super::LEVY_YEARS));
        }
    }
}
