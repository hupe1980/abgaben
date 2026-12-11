use crate::{Decimal, Error, Rate, Unit, milli, row};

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

const KWKG: [(i32, u32); 5] = [(2023, 357), (2024, 275), (2025, 277), (2026, 446), (2027, 451)];
const OFFSHORE: [(i32, u32); 5] = [(2023, 591), (2024, 656), (2025, 816), (2026, 941), (2027, 1_143)];
/// Group A′. B′ and C′ have been 0.050 and 0.025 in every year held.
const GRID_USE_A: [(i32, u32); 5] = [(2023, 417), (2024, 643), (2025, 1_558), (2026, 1_559), (2027, 2_027)];

const RESERVATION_2027: &str = "published on 2026-10-26 subject to a federal grant for the transmission grid becoming law. \
     The grant is in force (§ 24d EnWG); on 2026-12-11 the operators still showed this rate but had not confirmed it as final";

/// The CHP levy (KWKG-Umlage) for a calendar year, for consumption without a privilege.
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
pub fn chp_levy(year: i32) -> Result<Rate, Error> {
    Ok(Rate {
        value: milli(row("CHP levy", &KWKG, year)?),
        unit: Unit::CentPerKwh,
        law: "§ 12 EnFG, § 26 KWKG",
        source: "transmission system operators, netztransparenz.de, KWKG-Umlage of that year, read 2026-12-11",
        reservation: None,
    })
}

/// The offshore grid levy (Offshore-Netzumlage) for a calendar year, for consumption without a privilege.
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
pub fn offshore_levy(year: i32) -> Result<Rate, Error> {
    Ok(Rate {
        value: milli(row("offshore grid levy", &OFFSHORE, year)?),
        unit: Unit::CentPerKwh,
        law: "§ 12 EnFG, § 17f EnWG",
        source: "transmission system operators, netztransparenz.de, Offshore-Netzumlage of that year, read 2026-12-11",
        reservation: None,
    })
}

/// The surcharge for special grid use (Aufschlag für besondere Netznutzung, until 2024 § 19 StromNEV-Umlage).
///
/// The rate for 2024 is the one in force, raised in December 2023, not the one first published.
/// The rate for 2027 carries a [`reservation`](Rate::reservation).
///
/// # Errors
///
/// [`Error::NoData`] outside 2023–2027.
pub fn grid_use_surcharge(year: i32, group: ConsumerGroup) -> Result<Rate, Error> {
    let a = row("surcharge for special grid use", &GRID_USE_A, year)?;
    Ok(Rate {
        value: match group {
            ConsumerGroup::A => milli(a),
            ConsumerGroup::B => milli(50),
            ConsumerGroup::C => milli(25),
            ConsumerGroup::Storage => Decimal::ZERO,
        },
        unit: Unit::CentPerKwh,
        law: if year < 2025 { "§ 19 Abs. 2 StromNEV" } else { "§ 19 Abs. 2 StromNEV, BNetzA BK8-24-001-A" },
        source: "transmission system operators, netztransparenz.de, surcharge of that year, read 2026-12-11",
        reservation: if year == 2027 && group == ConsumerGroup::A { Some(RESERVATION_2027) } else { None },
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_have_no_gaps() {
        for table in [super::KWKG, super::OFFSHORE, super::GRID_USE_A] {
            assert!(table.windows(2).all(|w| w[0].0 + 1 == w[1].0));
        }
    }
}
