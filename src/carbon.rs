use crate::{Decimal, Error, Rate, Unit, row, within};

const BEHG: &str = "gesetze-im-internet.de/behg, as last amended 2026-11-30, read 2026-12-11";
const BEHV: &str = "gesetze-im-internet.de/behv, as last amended 2026-11-30, read 2026-12-11";

const FIXED: [(i32, u32); 5] = [(2021, 25), (2022, 30), (2023, 30), (2024, 45), (2025, 55)];

/// What an emission certificate costs in a year of the national emissions trading system (nEHS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum CarbonPrice {
    /// 2021 to 2025: one price, set by law.
    Fixed(Rate),
    /// 2026 and 2027: certificates are auctioned within a corridor, then sold at a fixed higher price.
    ///
    /// What a supplier paid lies between `min` and `sale`. **No law says what its customers owe:** that is the
    /// supplier's own cost.
    Auction {
        /// The lowest price in an auction.
        min: Rate,
        /// The highest price in an auction.
        max: Rate,
        /// The price of certificates sold after the auctions. Above `max`.
        sale: Rate,
    },
}

const fn euro(value: u32, law: &'static str, source: &'static str) -> Rate {
    Rate {
        value: Decimal::from_parts(value, 0, 0, false, 0),
        unit: Unit::EuroPerTonne,
        law,
        source,
        reservation: None,
    }
}

/// The national CO₂ price for heating and motor fuels (BEHG) in a calendar year.
///
/// ```
/// use abgaben::{CarbonPrice, carbon_price};
/// let CarbonPrice::Auction { min, max, sale } = carbon_price(2027)? else { unreachable!() };
/// assert_eq!([min.to_string(), max.to_string(), sale.to_string()], ["55 EUR/t", "65 EUR/t", "71 EUR/t"]);
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027. The system began in 2021.
pub fn carbon_price(year: i32) -> Result<CarbonPrice, Error> {
    within("CO₂ price", year, 2021, 2027)?;
    let sale = match year {
        2026 => 68,
        2027 => 71,
        _ => return Ok(CarbonPrice::Fixed(fixed(year)?)),
    };
    let corridor = "§ 10 Abs. 2 Satz 4 BEHG";
    Ok(CarbonPrice::Auction {
        min: euro(55, corridor, BEHG),
        max: euro(65, corridor, BEHG),
        sale: euro(sale, "§ 14 BEHV", BEHV),
    })
}

fn fixed(year: i32) -> Result<Rate, Error> {
    Ok(euro(row("CO₂ price", &FIXED, year)?, "§ 10 Abs. 2 Satz 2 BEHG", BEHG))
}

/// The CO₂ price for sharing heating costs between landlord and tenant (§ 4 CO2KostAufG).
///
/// This is **not** what a supplier paid. Up to 2025 it is the fixed price; for 2026 the middle of the corridor.
/// From 2027 the Umweltbundesamt publishes an average of auctions, at the latest ten working days before the
/// year begins.
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2026: the figure for 2027 was not found when this version was made.
pub fn carbon_price_for_cost_sharing(year: i32) -> Result<Rate, Error> {
    within("CO₂ price for cost sharing", year, 2021, 2026)?;
    let source = "gesetze-im-internet.de/co2kostaufg, as last amended 2026-07-23, read 2026-12-11";
    if year == 2026 {
        return Ok(euro(60, "§ 4 Abs. 1 Nr. 2 CO2KostAufG", source));
    }
    Ok(euro(row("CO₂ price", &FIXED, year)?, "§ 4 Abs. 1 Nr. 1 CO2KostAufG", source))
}

/// The CO₂ that burning one billed kilowatt-hour of natural gas counts for, by the standard values.
///
/// Gas is billed by gross calorific value, while the emission factor refers to the net calorific value. The
/// ordinance's own conversion (3.2508 GJ per MWh = 3.6 × 0.903) is already applied here. **Using 3.6 instead
/// overstates the CO₂ cost by about 11 %.**
///
/// ```
/// use abgaben::gas_emission_factor;
/// assert_eq!(gas_emission_factor(2026)?.to_string(), "0.18139464 kg/kWh");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
pub fn gas_emission_factor(year: i32) -> Result<Rate, Error> {
    within("emission factor of natural gas", year, 2021, 2027)?;
    // 3.2508 GJ/MWh × 0.056 or 0.0558 t/GJ; t/MWh is kg/kWh.
    let (value, law, source) = if year < 2023 {
        (
            Decimal::from_parts(18_204_480, 0, 0, false, 8),
            "Anlage 1 Teil 4 Nr. 6 EBeV 2022",
            "gesetze-im-internet.de/ebev_2022, read 2026-12-11",
        )
    } else {
        (
            Decimal::from_parts(18_139_464, 0, 0, false, 8),
            "Anlage 2 Nr. 6 EBeV 2030",
            "gesetze-im-internet.de/ebev_2030, read 2026-12-11",
        )
    };
    Ok(Rate { value: value.normalize(), unit: Unit::KilogramPerKwh, law, source, reservation: None })
}

/// The CO₂ cost in one billed kilowatt-hour of natural gas, in ct/kWh, at a certificate price in EUR/t.
///
/// You state the price: a supplier's own cost, or [`carbon_price_for_cost_sharing`].
///
/// ```
/// use abgaben::{carbon_cost_of_gas, carbon_price_for_cost_sharing};
/// use rust_decimal_macros::dec;
/// let price = carbon_price_for_cost_sharing(2026)?.value;
/// assert_eq!(carbon_cost_of_gas(price, 2026)?, dec!(1.08836784));
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027, [`Error::InvalidPrice`] for a negative or absurdly large price.
pub fn carbon_cost_of_gas(eur_per_tonne: Decimal, year: i32) -> Result<Decimal, Error> {
    let factor = gas_emission_factor(year)?.value;
    if eur_per_tonne < Decimal::ZERO {
        return Err(Error::InvalidPrice);
    }
    // EUR/t × kg/kWh = EUR/1000 kWh; in ct/kWh that is one tenth.
    eur_per_tonne
        .checked_mul(factor)
        .and_then(|x| x.checked_div(Decimal::TEN))
        .map(|x| x.normalize())
        .ok_or(Error::InvalidPrice)
}
