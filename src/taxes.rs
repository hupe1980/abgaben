use crate::{Error, Fuel, Rate, Source, Unit, milli, within};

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

const NEXT: &str = "the law has not been read for later years";

/// The Haushaltsbegleitgesetz 2027 as the Bundestag passed it and the Bundesrat let it pass, until it is in the
/// Federal Law Gazette.
const PASSED_2027: Source = Source {
    title: "Haushaltsbegleitgesetz 2027, Art. 15 (§ 16 StromStG), Gesetzesbeschluss, BR-Drucksache 688/26",
    url: "https://www.bundesrat.de/drs.html?id=688-26",
    read: "2026-12-20",
};
const NOT_PROMULGATED: &str = "passed by the Bundestag on 2026-11-27 and by the Bundesrat on 2026-12-18 \
    (Drucksache 688/26), not yet promulgated; in force from 2027-01-01 for 2027 only";

/// The electricity tax (Stromsteuer) for a calendar year.
///
/// For 2027 only, § 16 StromStG lowers the ordinary rate to the EU minimum of 1 EUR/MWh and suspends the reduced
/// rate for rail and trolleybuses, which then pay the same. Until the law is in the Federal Law Gazette these two
/// figures carry a [`reservation`](Rate::reservation). A bill that spans 2026 and 2027 shows both rates (§ 118
/// Abs. 55 EnWG as passed).
///
/// ```
/// use abgaben::{ElectricityUse, electricity_tax};
/// assert_eq!(electricity_tax(2026, ElectricityUse::Ordinary)?.to_string(), "2.05 ct/kWh");
/// let tax = electricity_tax(2027, ElectricityUse::Ordinary)?;
/// assert_eq!(tax.to_string(), "0.1 ct/kWh");
/// assert!(tax.reservation.is_some()); // passed, not yet promulgated
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
#[doc(alias = "Stromsteuer")]
pub fn electricity_tax(year: i32, usage: ElectricityUse) -> Result<Rate, Error> {
    within(
        "electricity tax",
        year,
        2021,
        2027,
        "the rate of 2027 is limited to that year, and the law has not been read for 2028",
    )?;
    let passed = |law| Rate {
        name: "Stromsteuer",
        value: milli(100).normalize(),
        unit: Unit::CentPerKwh,
        law,
        source: PASSED_2027,
        reservation: Some(NOT_PROMULGATED),
    };
    let (name, thousandths, law, url) = match usage {
        ElectricityUse::Ordinary if year == 2027 => return Ok(passed("§ 16 Abs. 2 StromStG")),
        ElectricityUse::RailOrTrolleybus if year == 2027 => return Ok(passed("§ 16 Abs. 3 StromStG")),
        ElectricityUse::Ordinary => {
            ("Stromsteuer", 2_050, "§ 3 StromStG", "https://www.gesetze-im-internet.de/stromstg/__3.html")
        }
        ElectricityUse::RailOrTrolleybus => (
            "Stromsteuer, ermäßigt (Schiene, Oberleitungsbus)",
            1_142,
            "§ 9 Abs. 2 StromStG",
            "https://www.gesetze-im-internet.de/stromstg/__9.html",
        ),
        ElectricityUse::ShorePower => (
            "Stromsteuer, ermäßigt (Landstrom)",
            50,
            "§ 9 Abs. 3 StromStG",
            "https://www.gesetze-im-internet.de/stromstg/__9.html",
        ),
    };
    Ok(Rate {
        name,
        value: milli(thousandths).normalize(),
        unit: Unit::CentPerKwh,
        law,
        source: Source { title: "StromStG, last amended 2025-12-22", url, read: "2026-12-11" },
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
/// [`Error::NoData`] outside 2021–2027.
#[doc(alias = "Energiesteuer")]
pub fn energy_tax(year: i32, fuel: Fuel) -> Result<Rate, Error> {
    within("energy tax", year, 2021, 2027, NEXT)?;
    let (name, thousandths, unit, law) = match fuel {
        Fuel::NaturalGas => {
            ("Energiesteuer Erdgas", 550, Unit::CentPerKwh, "§ 2 Abs. 3 Satz 1 Nr. 4 EnergieStG")
        }
        Fuel::HeatingOil => {
            ("Energiesteuer Heizöl", 6_135, Unit::CentPerLitre, "§ 2 Abs. 3 Satz 1 Nr. 1 b EnergieStG")
        }
        Fuel::LiquidGas => {
            ("Energiesteuer Flüssiggas", 6_060, Unit::CentPerKilogram, "§ 2 Abs. 3 Satz 1 Nr. 5 EnergieStG")
        }
    };
    Ok(Rate {
        name,
        value: milli(thousandths).normalize(),
        unit,
        law,
        source: Source {
            title: "EnergieStG, last amended 2026-09-25",
            url: "https://www.gesetze-im-internet.de/energiestg/__2.html",
            read: "2026-12-11",
        },
        reservation: None,
    })
}
