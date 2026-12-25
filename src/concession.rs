use crate::{Date, Rate, Source, Unit, decimal};

/// The size of a municipality, by the population figure its state's statistical office publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Municipality {
    /// Up to 25,000 inhabitants.
    #[cfg_attr(feature = "serde", serde(rename = "up_to_25000"))]
    UpTo25k,
    /// Up to 100,000 inhabitants.
    #[cfg_attr(feature = "serde", serde(rename = "up_to_100000"))]
    UpTo100k,
    /// Up to 500,000 inhabitants.
    #[cfg_attr(feature = "serde", serde(rename = "up_to_500000"))]
    UpTo500k,
    /// More than 500,000 inhabitants.
    #[cfg_attr(feature = "serde", serde(rename = "over_500000"))]
    Over500k,
}

impl Municipality {
    /// The size class for a number of inhabitants.
    ///
    /// ```
    /// use abgaben::Municipality;
    /// assert_eq!(Municipality::with_population(25_000), Municipality::UpTo25k);
    /// assert_eq!(Municipality::with_population(25_001), Municipality::UpTo100k);
    /// ```
    #[must_use]
    pub const fn with_population(inhabitants: u32) -> Self {
        match inhabitants {
            0..=25_000 => Self::UpTo25k,
            25_001..=100_000 => Self::UpTo100k,
            100_001..=500_000 => Self::UpTo500k,
            _ => Self::Over500k,
        }
    }
}

/// The kind of supply a concession fee is charged on (§ 2 Abs. 2 and 3 KAV).
///
/// A low-voltage customer counts as a tariff customer unless the measured power exceeds 30 kW in at least two
/// months and the consumption 30,000 kWh in the year (§ 2 Abs. 7 KAV).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum ConcessionFee {
    /// Electricity to tariff customers.
    Electricity(Municipality),
    /// Electricity to tariff customers at off-peak times (Schwachlast).
    ElectricityOffPeak,
    /// Electricity to special-contract customers (Sondervertragskunden).
    ElectricitySpecialContract,
    /// Gas to tariff customers for cooking and hot water only.
    GasCookingAndHotWater(Municipality),
    /// Gas to other tariff customers, such as for heating.
    Gas(Municipality),
    /// Gas to special-contract customers.
    GasSpecialContract,
}

/// The ceiling of the concession fee (Konzessionsabgabe): what may be charged at most, not what is charged.
///
/// The fee itself is agreed between the municipality and the grid operator and stands in the operator's price
/// sheet. The ceilings carry no year; these are the ones in force when the text was read. For some special
/// contracts no fee may be charged at all (§ 2 Abs. 4 and 5 KAV).
///
/// ```
/// use abgaben::{ConcessionFee, Municipality, concession_fee_cap};
/// let cap = concession_fee_cap(ConcessionFee::Electricity(Municipality::with_population(80_000)));
/// assert_eq!(cap.to_string(), "1.59 ct/kWh");
/// ```
#[doc(alias = "Konzessionsabgabe")]
#[must_use]
pub const fn concession_fee_cap(fee: ConcessionFee) -> Rate {
    use ConcessionFee as F;
    use Municipality as M;
    let (hundredths, law) = match fee {
        F::ElectricityOffPeak => (61, "§ 2 Abs. 2 Nr. 1 a KAV"),
        F::Electricity(size) => (
            match size {
                M::UpTo25k => 132,
                M::UpTo100k => 159,
                M::UpTo500k => 199,
                M::Over500k => 239,
            },
            "§ 2 Abs. 2 Nr. 1 b KAV",
        ),
        F::GasCookingAndHotWater(size) => (
            match size {
                M::UpTo25k => 51,
                M::UpTo100k => 61,
                M::UpTo500k => 77,
                M::Over500k => 93,
            },
            "§ 2 Abs. 2 Nr. 2 a KAV",
        ),
        F::Gas(size) => (
            match size {
                M::UpTo25k => 22,
                M::UpTo100k => 27,
                M::UpTo500k => 33,
                M::Over500k => 40,
            },
            "§ 2 Abs. 2 Nr. 2 b KAV",
        ),
        F::ElectricitySpecialContract => (11, "§ 2 Abs. 3 Nr. 1 KAV"),
        F::GasSpecialContract => (3, "§ 2 Abs. 3 Nr. 2 KAV"),
    };
    Rate {
        name: "Konzessionsabgabe, Höchstbetrag",
        value: decimal(hundredths, 2),
        unit: Unit::CentPerKwh,
        law,
        source: Source {
            title: "KAV, last amended 2025-12-18",
            url: "https://www.gesetze-im-internet.de/kav/__2.html",
            read: Date::new(2026, 12, 11),
        },
        reservation: None,
    }
}
