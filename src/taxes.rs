use crate::{Error, Rate, Unit, centi, milli, within};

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
pub fn electricity_tax(year: i32, usage: ElectricityUse) -> Result<Rate, Error> {
    within("electricity tax", year, 2021, 2027)?;
    let (value, law) = match usage {
        ElectricityUse::Ordinary => (centi(205), "§ 3 StromStG"),
        ElectricityUse::RailOrTrolleybus => (milli(1_142), "§ 9 Abs. 2 StromStG"),
        ElectricityUse::ShorePower => (centi(5), "§ 9 Abs. 3 StromStG"),
    };
    Ok(Rate {
        value,
        unit: Unit::CentPerKwh,
        law,
        source: "gesetze-im-internet.de/stromstg, as last amended 2025-12-22, read 2026-12-11",
        reservation: None,
    })
}

/// The energy tax (Energiesteuer) on natural gas for heating, for a calendar year.
///
/// Per kilowatt-hour of gross calorific value, as billed. Not the rate for gas as a motor fuel.
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
pub fn gas_tax(year: i32) -> Result<Rate, Error> {
    within("energy tax on natural gas", year, 2021, 2027)?;
    Ok(Rate {
        value: centi(55),
        unit: Unit::CentPerKwh,
        law: "§ 2 Abs. 3 Satz 1 Nr. 4 EnergieStG",
        source: "gesetze-im-internet.de/energiestg, as last amended 2026-09-25, read 2026-12-11",
        reservation: None,
    })
}
