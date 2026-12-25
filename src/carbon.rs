use core::ops::RangeInclusive;

use crate::{Date, Decimal, Error, Fuel, Rate, Source, Unit, check, decimal, within};

/// What an emission certificate costs in a year of the national emissions trading system (nEHS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
#[expect(clippy::large_enum_variant, reason = "Copy and allocation-free; a few hundred bytes on the stack")]
pub enum CarbonPrice {
    /// 2021 to 2025: one price, set by law.
    Fixed(Rate),
    /// 2026 and 2027: certificates are auctioned within a corridor, then sold at two higher prices.
    ///
    /// **No law says what a supplier's customers owe:** that depends on what the supplier bought at which stage.
    #[non_exhaustive]
    Auction {
        /// The lowest price in an auction.
        min: Rate,
        /// The highest price in an auction.
        max: Rate,
        /// What the auctions of the year ended at, once all of them are over.
        result: Option<Rate>,
        /// The price after the auctions, in the same year, for any quantity.
        sale: Rate,
        /// The price of a later purchase, until 31 August of the next year, for up to 10 % of the certificates
        /// held at the end of the year.
        later: Rate,
    },
}

impl CarbonPrice {
    /// The certificate that costs `eur_per_tonne` in this year, bought from the state: the stated price with the name,
    /// law and source of its sale, or `None` if no sale has that price (§ 10 Abs. 2 BEHG, §§ 14, 15 BEHV).
    ///
    /// It tests the price of one certificate. An average over stages, such as 66.50 from half at 65 and half at 68, is
    /// none, nor is a price paid to another company.
    ///
    /// ```
    /// use abgaben::carbon_price;
    /// use rust_decimal_macros::dec;
    /// let year = carbon_price(2026)?;
    /// let bought = year.certificate(dec!(68)).unwrap();
    /// assert_eq!(format!("{bought:#}"), "CO₂-Überschussmengenpreis: 68 EUR/t (§ 14 BEHV)");
    /// assert_eq!(year.certificate(dec!(61.37)).unwrap().name, "CO₂-Zuschlagspreis"); // in an auction
    /// assert_eq!(year.certificate(dec!(66.50)), None);
    /// # Ok::<(), abgaben::Error>(())
    /// ```
    #[must_use]
    pub fn certificate(&self, eur_per_tonne: Decimal) -> Option<Rate> {
        let sold_at = |rate: &Rate| (rate.value == eur_per_tonne).then_some(*rate);
        match self {
            Self::Fixed(price) => sold_at(price),
            Self::Auction { min, max, .. } if (min.value..=max.value).contains(&eur_per_tonne) => {
                Some(Rate { name: AUCTION_RESULT, value: eur_per_tonne, ..*min })
            }
            Self::Auction { sale, later, .. } => sold_at(sale).or_else(|| sold_at(later)),
        }
    }
}

const AUCTION_RESULT: &str = "CO₂-Zuschlagspreis";

/// The years for which [`carbon_price`] has an answer: the national system began in 2021, and from 2028 most fuels
/// move to the European one.
///
/// ```
/// use abgaben::{CARBON_PRICE_YEARS, carbon_price};
/// use rust_decimal_macros::dec;
/// // The years in which a supplier may have paid 55 EUR for a certificate.
/// let years = CARBON_PRICE_YEARS.filter(|&year| carbon_price(year).is_ok_and(|price| price.certificate(dec!(55)).is_some()));
/// assert_eq!(years.collect::<Vec<_>>(), [2025, 2026, 2027]);
/// ```
pub const CARBON_PRICE_YEARS: RangeInclusive<i32> = 2021..=2027;

/// The years of delivery for which [`carbon_price_for_cost_sharing`] has an answer.
pub const COST_SHARING_YEARS: RangeInclusive<i32> = 2021..=2027;

/// The billing years for which [`carbon_price_for_network_heat`] has an answer.
pub const NETWORK_HEAT_YEARS: RangeInclusive<i32> = 2023..=2027;

/// The years for which [`emission_factor`] and [`carbon_cost`] have an answer, the same for every fuel.
pub const EMISSION_FACTOR_YEARS: RangeInclusive<i32> = 2021..=2027;

const EU_FROM_2028: &str = "from 2028 most fuels move to the European system";

const BEHG: Source = Source {
    title: "BEHG, as amended by BGBl. 2026 I Nr. 359 of 2026-11-30",
    url: "https://www.gesetze-im-internet.de/behg/__10.html",
    read: Date::new(2026, 12, 11),
};
const DEHST: Source = Source {
    title: "Deutsche Emissionshandelsstelle (DEHSt) im Umweltbundesamt, nEHS Verkauf und Versteigerung",
    url: "https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/verkauf-versteigerung_node.html",
    read: Date::new(2026, 12, 11),
};

const fn behv(url: &'static str) -> Source {
    Source {
        title: "BEHV, as amended by BGBl. 2026 I Nr. 359 of 2026-11-30",
        url,
        read: Date::new(2026, 12, 11),
    }
}

const fn euro(name: &'static str, value: u32, law: &'static str, source: Source) -> Rate {
    Rate { name, value: decimal(value, 0), unit: Unit::EuroPerTonne, law, source, reservation: None }
}

const fn fixed(year: i32) -> Option<u32> {
    match year {
        2021 => Some(25),
        2022 | 2023 => Some(30),
        2024 => Some(45),
        2025 => Some(55),
        _ => None,
    }
}

/// The national CO₂ price for heating and motor fuels (BEHG) in a calendar year.
///
/// ```
/// use abgaben::{CarbonPrice, carbon_price};
/// let CarbonPrice::Auction { result, sale, later, .. } = carbon_price(2026)? else { unreachable!() };
/// assert_eq!(result.unwrap().to_string(), "65 EUR/t"); // every auction of 2026
/// assert_eq!([sale.to_string(), later.to_string()], ["68 EUR/t", "70 EUR/t"]);
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027. The system began in 2021; from 2028 most fuels move to the European one.
#[doc(alias = "BEHG")]
#[doc(alias = "nEHS")]
pub const fn carbon_price(year: i32) -> Result<CarbonPrice, Error> {
    check!(within("CO₂ price", year, &CARBON_PRICE_YEARS, EU_FROM_2028, None));
    if let Some(price) = fixed(year) {
        return Ok(CarbonPrice::Fixed(euro("CO₂-Festpreis", price, "§ 10 Abs. 2 Satz 2 BEHG", BEHG)));
    }
    let (sale, later) = if year == 2026 { (68, 70) } else { (71, 73) };
    let corridor = "§ 10 Abs. 2 Satz 4 BEHG";
    Ok(CarbonPrice::Auction {
        min: euro("CO₂-Mindestpreis", 55, corridor, BEHG),
        max: euro("CO₂-Höchstpreis", 65, corridor, BEHG),
        result: if year == 2026 { Some(euro(AUCTION_RESULT, 65, "§ 10 Abs. 1 BEHG", DEHST)) } else { None },
        sale: euro(
            "CO₂-Überschussmengenpreis",
            sale,
            "§ 14 BEHV",
            behv("https://www.gesetze-im-internet.de/behv/__14.html"),
        ),
        later: euro(
            "CO₂-Nachkaufmengenpreis",
            later,
            "§ 15 BEHV",
            behv("https://www.gesetze-im-internet.de/behv/__15.html"),
        ),
    })
}

/// The authority's page with both prices for sharing costs.
const COST_SHARING: Source = Source {
    title: "Deutsche Emissionshandelsstelle (DEHSt) im Umweltbundesamt, maßgebliche Preise nach dem \
            CO2KostAufG, published 2026-12-11",
    url: "https://www.dehst.de/DE/Themen/nEHS/Verkauf-Versteigerung/Kohlendioxidkostenaufteilungsgesetz/\
          kohlendioxidkostenaufteilungsgesetz_node.html",
    read: Date::new(2026, 12, 24),
};

/// The CO₂ price for sharing heating costs between landlord and tenant (§ 4 CO2KostAufG), by the year the fuel or
/// heat is **delivered**.
///
/// This is **not** what a supplier paid. Up to 2025 it is the fixed price, for 2026 the middle of the corridor,
/// and from 2027 the average of the auctions from July to November of the year before.
///
/// Heat from a network has another price for the part that comes from plants in the European emissions trading
/// system: [`carbon_price_for_network_heat`].
///
/// ```
/// use abgaben::carbon_price_for_cost_sharing;
/// let price = carbon_price_for_cost_sharing(2027)?;
/// assert_eq!(price.to_string(), "65 EUR/t");
/// assert_eq!(price.reservation, None);
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
#[doc(alias = "CO2KostAufG")]
pub const fn carbon_price_for_cost_sharing(year: i32) -> Result<Rate, Error> {
    const ACT: Source = Source {
        title: "CO2KostAufG, last amended 2026-07-23",
        url: "https://www.gesetze-im-internet.de/co2kostaufg/__4.html",
        read: Date::new(2026, 12, 11),
    };
    let next = "the Umweltbundesamt publishes a year at the latest ten working days before it begins";
    check!(within("CO₂ price for cost sharing", year, &COST_SHARING_YEARS, next, None));
    let name = "Maßgeblicher Zertifikatepreis (CO2KostAufG)";
    Ok(match (fixed(year), year) {
        (Some(price), _) => euro(name, price, "§ 4 Abs. 1 Nr. 1 CO2KostAufG", ACT),
        (None, 2026) => euro(name, 60, "§ 4 Abs. 1 Nr. 2 CO2KostAufG", ACT),
        _ => euro(name, 65, "§ 4 Abs. 1 Nr. 3 CO2KostAufG", COST_SHARING),
    })
}

/// The CO₂ price for sharing the cost of heat from a network, for the part of the heat that comes from plants in the
/// European emissions trading system (EU ETS 1), by the year the **bill is issued**.
///
/// It is the average of the German auctions in the calendar year before the bill (§ 3 Abs. 4 Nr. 4 b CO2KostAufG),
/// whatever year the heat was delivered in. The rest of the heat takes [`carbon_price_for_cost_sharing`]. The
/// supplier's bill states the emissions; a network has no standard factor.
///
/// ```
/// use abgaben::{carbon_price_for_cost_sharing, carbon_price_for_network_heat};
/// // Heat delivered in 2026, billed in 2027:
/// assert_eq!(carbon_price_for_network_heat(2027)?.to_string(), "80.63 EUR/t");
/// assert_eq!(carbon_price_for_cost_sharing(2026)?.to_string(), "60 EUR/t");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
#[doc(alias = "Fernwärme")]
#[doc(alias = "Wärmenetz")]
#[doc(alias = "CO2KostAufG")]
pub const fn carbon_price_for_network_heat(billing_year: i32) -> Result<Rate, Error> {
    let next = "the Umweltbundesamt publishes the average of a year's auctions by 31 March of the next";
    let due = Some((0, 3, 31)); // § 4 Abs. 3 CO2KostAufG
    check!(within("CO₂ price for network heat", billing_year, &NETWORK_HEAT_YEARS, next, due));
    let hundredths = match billing_year {
        2023 => 80_40,
        2024 => 83_68,
        2025 => 65_01,
        2026 => 73_86,
        _ => 80_63,
    };
    Ok(Rate {
        name: "Maßgeblicher Zertifikatepreis, Wärme aus EU-ETS-1-Anlagen (CO2KostAufG)",
        value: decimal(hundredths, 2),
        unit: Unit::EuroPerTonne,
        law: "§ 3 Abs. 4 Nr. 4 b CO2KostAufG",
        source: COST_SHARING,
        reservation: None,
    })
}

/// The factor as digits and scale, so that [`carbon_cost`] can shift it to cents without a division.
const fn factor(year: i32, fuel: Fuel) -> (u32, u32) {
    match fuel {
        // 3.2508 GJ/MWh × 0.056 or 0.0558 t/GJ; t/MWh is kg/kWh.
        Fuel::NaturalGas if year < 2023 => (1_820_448, 7),
        Fuel::NaturalGas => (18_139_464, 8),
        // 0.845 t/1000 l × 42.8 GJ/t × 0.074 t/GJ; t/1000 l is kg/l.
        Fuel::HeatingOil => (2_676_284, 6),
        // 45.7 GJ/t × 0.0663 t/GJ, then 46.0 × 0.0655.
        Fuel::LiquidGas if year < 2023 => (302_991, 5),
        Fuel::LiquidGas => (3_013, 3),
    }
}

/// The CO₂ that burning one billed unit of a fuel counts for, by the ordinance's standard values.
///
/// **Natural gas** is billed by gross calorific value, while the standard value refers to the net one. The
/// ordinance's own conversion (3.2508 GJ per MWh = 3.6 × 0.903) is already applied here. Using 3.6 instead
/// overstates the CO₂ cost by about 11 %.
///
/// ```
/// use abgaben::{Fuel, emission_factor};
/// assert_eq!(emission_factor(2026, Fuel::NaturalGas)?.to_string(), "0.18139464 kg/kWh");
/// assert_eq!(emission_factor(2026, Fuel::HeatingOil)?.to_string(), "2.676284 kg/l");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027.
#[doc(alias = "Emissionsfaktor")]
#[doc(alias = "EBeV")]
pub const fn emission_factor(year: i32, fuel: Fuel) -> Result<Rate, Error> {
    check!(within("emission factor", year, &EMISSION_FACTOR_YEARS, EU_FROM_2028, None));
    let (name, unit, law_2022, law_2030) = match fuel {
        Fuel::NaturalGas => (
            "CO₂-Emissionsfaktor Erdgas",
            Unit::KilogramPerKwh,
            "Anlage 1 Teil 4 Nr. 6 EBeV 2022",
            "Anlage 2 Teil 4 Nr. 6 EBeV 2030",
        ),
        Fuel::HeatingOil => (
            "CO₂-Emissionsfaktor Heizöl",
            Unit::KilogramPerLitre,
            "Anlage 1 Teil 4 Nr. 3b EBeV 2022",
            "Anlage 2 Teil 4 Nr. 3b EBeV 2030",
        ),
        Fuel::LiquidGas => (
            "CO₂-Emissionsfaktor Flüssiggas",
            Unit::KilogramPerKilogram,
            "Anlage 1 Teil 4 Nr. 5b EBeV 2022",
            "Anlage 2 Teil 4 Nr. 5b EBeV 2030",
        ),
    };
    let (law, title, url) = if year < 2023 {
        (law_2022, "EBeV 2022", "https://www.gesetze-im-internet.de/ebev_2022/anlage_1.html")
    } else {
        (law_2030, "EBeV 2030", "https://www.gesetze-im-internet.de/ebev_2030/anlage_2.html")
    };
    let (digits, scale) = factor(year, fuel);
    Ok(Rate {
        name,
        value: decimal(digits, scale),
        unit,
        law,
        source: Source { title, url, read: Date::new(2026, 12, 11) },
        reservation: None,
    })
}

/// The CO₂ cost in one billed unit of a fuel, in cents, at a certificate price in EUR/t.
///
/// You state the price: a supplier's own cost, or [`carbon_price_for_cost_sharing`]. Law and source are those of
/// the [`emission_factor`].
///
/// ```
/// use abgaben::{Fuel, carbon_cost, carbon_price_for_cost_sharing};
/// let price = carbon_price_for_cost_sharing(2026)?.value;
/// assert_eq!(carbon_cost(2026, Fuel::NaturalGas, price)?.to_string(), "1.08836784 ct/kWh");
/// # Ok::<(), abgaben::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::NoData`] outside 2021–2027. [`Error::InvalidPrice`] for a price that is negative or has so many digits
/// that the exact cost does not fit a [`Decimal`]; it is never rounded.
pub fn carbon_cost(year: i32, fuel: Fuel, eur_per_tonne: Decimal) -> Result<Rate, Error> {
    let factor_rate = emission_factor(year, fuel)?;
    let price = eur_per_tonne.normalize();
    if price < Decimal::ZERO {
        return Err(Error::InvalidPrice);
    }
    // EUR/t × kg/unit is EUR per 1000 units, one tenth of that is cents per unit: one more decimal place.
    let (digits, scale) = factor(year, fuel);
    let cents = decimal(digits, scale + 1);
    let value = price.checked_mul(cents).ok_or(Error::InvalidPrice)?;
    // `checked_mul` drops digits that do not fit without saying so; then the scales no longer add up.
    if !price.is_zero() && value.scale() != price.scale() + cents.scale() {
        return Err(Error::InvalidPrice);
    }
    let (name, unit) = match fuel {
        Fuel::NaturalGas => ("CO₂-Kosten Erdgas", Unit::CentPerKwh),
        Fuel::HeatingOil => ("CO₂-Kosten Heizöl", Unit::CentPerLitre),
        Fuel::LiquidGas => ("CO₂-Kosten Flüssiggas", Unit::CentPerKilogram),
    };
    Ok(Rate { name, value: value.normalize(), unit, ..factor_rate })
}
