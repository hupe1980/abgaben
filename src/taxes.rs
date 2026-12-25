use core::ops::RangeInclusive;

use crate::{Date, Error, Fuel, Rate, Source, Unit, check, decimal, within};

/// What the electricity is used for, as far as it changes the rate on the bill.
///
/// Exemptions (§ 9 Abs. 1 StromStG) and refunds (§ 9b StromStG, which the customer claims from the customs
/// office) are not rates and are left to the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum ElectricityUse {
    /// The ordinary rate, § 3 StromStG.
    Ordinary,
    /// Trolleybuses and rail traction, § 9 Abs. 2 StromStG. Needs a permit. Not reduced in 2027 (§ 16 Abs. 3).
    RailOrTrolleybus,
    /// Shore power for commercial shipping, § 9 Abs. 3 StromStG. Needs a permit.
    ShorePower,
}

impl ElectricityUse {
    /// The years for which [`electricity_tax`] has an answer for this use, from the first full calendar year of
    /// its present rate: 2003 for the ordinary rate, 2004 for rail, 2012 for shore power.
    ///
    /// ```
    /// use abgaben::{ElectricityUse, electricity_tax};
    /// assert_eq!(ElectricityUse::Ordinary.years(), 2003..=2027);
    /// for year in ElectricityUse::ShorePower.years() {
    ///     assert_eq!(electricity_tax(year, ElectricityUse::ShorePower)?.to_string(), "0.05 ct/kWh");
    /// }
    /// # Ok::<(), abgaben::Error>(())
    /// ```
    #[must_use]
    pub const fn years(self) -> RangeInclusive<i32> {
        match self {
            Self::Ordinary => 2003..=LAST,
            Self::RailOrTrolleybus => 2004..=LAST,
            Self::ShorePower => 2012..=LAST,
        }
    }
}

/// The last year both taxes are held for.
const LAST: i32 = 2027;

/// The years for which [`energy_tax`] has an answer, the same for every fuel.
pub const ENERGY_TAX_YEARS: RangeInclusive<i32> = 2021..=LAST;

/// § 16 StromStG, which replaces § 3 and § 9 Abs. 2 in 2027.
const GAZETTE_2027: Source = Source {
    title: "Haushaltsbegleitgesetz 2027, Art. 15 (§ 16 StromStG), BGBl. 2026 I Nr. 393 of 2026-12-21",
    url: "https://www.recht.bund.de/bgbl/1/2026/393/regelungstext.pdf?__blob=publicationFile",
    read: Date::new(2026, 12, 24),
};

const fn in_2027(law: &'static str) -> Rate {
    Rate {
        name: "Stromsteuer",
        value: decimal(1, 1),
        unit: Unit::CentPerKwh,
        law,
        source: GAZETTE_2027,
        reservation: None,
    }
}

/// The electricity tax (Stromsteuer) for a calendar year.
///
/// The ordinary rate has been 20.50 EUR/MWh since 2003. For 2027 only, § 16 StromStG lowers it to the EU minimum
/// of 1 EUR/MWh and suspends the reduced rate for rail and trolleybuses, which then pay the same. A bill that
/// spans 2026 and 2027 shows both rates (§ 118 Abs. 55 EnWG).
///
/// ```
/// use abgaben::{ElectricityUse, electricity_tax};
/// assert_eq!(electricity_tax(2003, ElectricityUse::Ordinary)?.to_string(), "2.05 ct/kWh");
/// assert_eq!(electricity_tax(2026, ElectricityUse::Ordinary)?.to_string(), "2.05 ct/kWh");
/// assert_eq!(electricity_tax(2027, ElectricityUse::Ordinary)?.to_string(), "0.1 ct/kWh");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside [`ElectricityUse::years`]: the earlier rates were stages, some for part of a year.
#[doc(alias = "Stromsteuer")]
pub const fn electricity_tax(year: i32, usage: ElectricityUse) -> Result<Rate, Error> {
    let what = match usage {
        ElectricityUse::Ordinary => "electricity tax",
        ElectricityUse::RailOrTrolleybus => "electricity tax for rail and trolleybuses",
        ElectricityUse::ShorePower => "electricity tax for shore power",
    };
    let next = "the rate of 2027 is limited to that year, and the law has not been read for 2028";
    check!(within(what, year, &usage.years(), next, None));
    // The title names the law that set the figure, and the last amendment the text was read with.
    let (name, value, law, title, url) = match usage {
        ElectricityUse::Ordinary if year == 2027 => return Ok(in_2027("§ 16 Abs. 2 StromStG")),
        ElectricityUse::RailOrTrolleybus if year == 2027 => return Ok(in_2027("§ 16 Abs. 3 StromStG")),
        ElectricityUse::Ordinary => (
            "Stromsteuer",
            decimal(205, 2),
            "§ 3 StromStG",
            "StromStG § 3, in force since 2003-01-01 (BGBl. I 2002 S. 4602), as amended by BGBl. 2026 I Nr. 393 \
             of 2026-12-21",
            "https://www.gesetze-im-internet.de/stromstg/__3.html",
        ),
        ElectricityUse::RailOrTrolleybus => (
            "Stromsteuer, ermäßigt (Schiene, Oberleitungsbus)",
            decimal(1_142, 3),
            "§ 9 Abs. 2 StromStG",
            "StromStG § 9 Abs. 2, rate in force since 2004-01-01 (BGBl. I 2003 S. 3076), as amended by \
             BGBl. 2026 I Nr. 393 of 2026-12-21",
            "https://www.gesetze-im-internet.de/stromstg/__9.html",
        ),
        ElectricityUse::ShorePower => (
            "Stromsteuer, ermäßigt (Landstrom)",
            decimal(5, 2),
            "§ 9 Abs. 3 StromStG",
            "StromStG § 9 Abs. 3, in force since 2011-07-23 (BGBl. I 2011 S. 282, 1726), as amended by \
             BGBl. 2026 I Nr. 393 of 2026-12-21",
            "https://www.gesetze-im-internet.de/stromstg/__9.html",
        ),
    };
    Ok(Rate {
        name,
        value,
        unit: Unit::CentPerKwh,
        law,
        source: Source { title, url, read: Date::new(2026, 12, 24) },
        reservation: None,
    })
}

/// The energy tax (Energiesteuer) on a fuel for heating, for a calendar year, per unit billed.
///
/// Not the rate for motor fuels.
///
/// ```
/// use abgaben::{Fuel, energy_tax};
/// assert_eq!(energy_tax(2026, Fuel::NaturalGas)?.to_string(), "0.55 ct/kWh");
/// assert_eq!(energy_tax(2026, Fuel::HeatingOil)?.to_string(), "6.135 ct/l");
/// assert_eq!(energy_tax(2026, Fuel::LiquidGas)?.to_string(), "6.06 ct/kg");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside [`ENERGY_TAX_YEARS`], 2021–2027.
#[doc(alias = "Energiesteuer")]
pub const fn energy_tax(year: i32, fuel: Fuel) -> Result<Rate, Error> {
    let next = "the law has not been read for later years";
    check!(within("energy tax", year, &ENERGY_TAX_YEARS, next, None));
    let (name, value, unit, law) = match fuel {
        Fuel::NaturalGas => {
            ("Energiesteuer Erdgas", decimal(55, 2), Unit::CentPerKwh, "§ 2 Abs. 3 Satz 1 Nr. 4 EnergieStG")
        }
        Fuel::HeatingOil => (
            "Energiesteuer Heizöl",
            decimal(6_135, 3),
            Unit::CentPerLitre,
            "§ 2 Abs. 3 Satz 1 Nr. 1 b EnergieStG",
        ),
        Fuel::LiquidGas => (
            "Energiesteuer Flüssiggas",
            decimal(606, 2),
            Unit::CentPerKilogram,
            "§ 2 Abs. 3 Satz 1 Nr. 5 EnergieStG",
        ),
    };
    Ok(Rate {
        name,
        value,
        unit,
        law,
        source: Source {
            title: "EnergieStG, last amended 2026-09-25",
            url: "https://www.gesetze-im-internet.de/energiestg/__2.html",
            read: Date::new(2026, 12, 11),
        },
        reservation: None,
    })
}
