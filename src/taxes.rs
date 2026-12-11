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
    /// Trolleybuses and rail traction, § 9 Abs. 2 StromStG. Needs a permit.
    RailOrTrolleybus,
    /// Shore power for commercial shipping, § 9 Abs. 3 StromStG. Needs a permit.
    ShorePower,
}

const NEXT: &str = "the law has not been read for later years";

/// The electricity tax (Stromsteuer) for a calendar year.
///
/// ```
/// use abgaben::{ElectricityUse, electricity_tax};
/// assert_eq!(electricity_tax(2026, ElectricityUse::Ordinary)?.to_string(), "2.05 ct/kWh");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
#[doc(alias = "Stromsteuer")]
pub fn electricity_tax(year: i32, usage: ElectricityUse) -> Result<Rate, Error> {
    within("electricity tax", year, 2021, 2027, NEXT)?;
    let (name, thousandths, law, url) = match usage {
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
