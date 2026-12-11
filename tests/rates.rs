//! Every figure, typed a second time from the publication, against the library.

use abgaben::*;
use rust_decimal_macros::dec;

#[test]
fn levies_as_published() {
    // netztransparenz.de: year, KWKG, offshore, surcharge A′, B′, C′
    let published = [
        (2023, dec!(0.357), dec!(0.591), dec!(0.417)),
        (2024, dec!(0.275), dec!(0.656), dec!(0.643)),
        (2025, dec!(0.277), dec!(0.816), dec!(1.558)),
        (2026, dec!(0.446), dec!(0.941), dec!(1.559)),
        (2027, dec!(0.451), dec!(1.143), dec!(2.027)),
    ];
    for (year, kwkg, offshore, a) in published {
        assert_eq!(chp_levy(year).unwrap().value, kwkg, "{year}");
        assert_eq!(offshore_levy(year).unwrap().value, offshore, "{year}");
        assert_eq!(grid_use_surcharge(year, ConsumerGroup::A).unwrap().value, a, "{year}");
        assert_eq!(grid_use_surcharge(year, ConsumerGroup::B).unwrap().value, dec!(0.050), "{year}");
        assert_eq!(grid_use_surcharge(year, ConsumerGroup::C).unwrap().value, dec!(0.025), "{year}");
        assert_eq!(grid_use_surcharge(year, ConsumerGroup::Storage).unwrap().value, dec!(0), "{year}");
    }
}

/// enet and others report 3.621 ct/kWh for 2027, 0.675 more than 2026: an outside check of the three levies.
#[test]
fn sum_of_the_levies_matches_the_trade_press() {
    let sum = |y| {
        chp_levy(y).unwrap().value
            + offshore_levy(y).unwrap().value
            + grid_use_surcharge(y, ConsumerGroup::A).unwrap().value
    };
    assert_eq!(sum(2027), dec!(3.621));
    assert_eq!(sum(2027) - sum(2026), dec!(0.675));
}

#[test]
fn only_the_open_rate_carries_a_reservation() {
    for year in 2023..=2027 {
        assert!(chp_levy(year).unwrap().reservation.is_none());
        assert!(offshore_levy(year).unwrap().reservation.is_none());
        assert_eq!(grid_use_surcharge(year, ConsumerGroup::A).unwrap().reservation.is_some(), year == 2027);
        assert!(grid_use_surcharge(year, ConsumerGroup::B).unwrap().reservation.is_none());
    }
}

#[test]
fn taxes_as_in_the_law() {
    for year in 2021..=2027 {
        // EUR/MWh in the law, ct/kWh here: one tenth.
        assert_eq!(electricity_tax(year, ElectricityUse::Ordinary).unwrap().value, dec!(20.50) / dec!(10));
        assert_eq!(
            electricity_tax(year, ElectricityUse::RailOrTrolleybus).unwrap().value,
            dec!(11.42) / dec!(10)
        );
        assert_eq!(electricity_tax(year, ElectricityUse::ShorePower).unwrap().value, dec!(0.50) / dec!(10));
        assert_eq!(gas_tax(year).unwrap().value, dec!(5.50) / dec!(10));
    }
}

#[test]
fn concession_fee_caps_as_in_the_law() {
    use ConcessionFee::*;
    use Municipality::*;
    let cap = |fee| concession_fee_cap(fee).value;
    let sizes = [UpTo25k, UpTo100k, UpTo500k, Over500k];
    assert_eq!(sizes.map(|s| cap(Electricity(s))), [dec!(1.32), dec!(1.59), dec!(1.99), dec!(2.39)]);
    assert_eq!(
        sizes.map(|s| cap(GasCookingAndHotWater(s))),
        [dec!(0.51), dec!(0.61), dec!(0.77), dec!(0.93)]
    );
    assert_eq!(sizes.map(|s| cap(Gas(s))), [dec!(0.22), dec!(0.27), dec!(0.33), dec!(0.40)]);
    assert_eq!(cap(ElectricityOffPeak), dec!(0.61));
    assert_eq!(cap(ElectricitySpecialContract), dec!(0.11));
    assert_eq!(cap(GasSpecialContract), dec!(0.03));
    let edges = [0, 25_000, 25_001, 100_000, 100_001, 500_000, 500_001, u32::MAX];
    assert_eq!(
        edges.map(Municipality::with_population),
        [UpTo25k, UpTo25k, UpTo100k, UpTo100k, UpTo500k, UpTo500k, Over500k, Over500k]
    );
}

#[test]
fn carbon_prices_as_in_the_law() {
    for (year, price) in [(2021, 25), (2022, 30), (2023, 30), (2024, 45), (2025, 55)] {
        let CarbonPrice::Fixed(rate) = carbon_price(year).unwrap() else { panic!("{year} is fixed") };
        assert_eq!(rate.value, price.into());
        assert_eq!(carbon_price_for_cost_sharing(year).unwrap().value, price.into());
    }
    for (year, after) in [(2026, 68), (2027, 71)] {
        let CarbonPrice::Auction { min, max, sale } = carbon_price(year).unwrap() else { panic!("{year}") };
        assert_eq!([min.value, max.value, sale.value], [dec!(55), dec!(65), after.into()]);
    }
    assert_eq!(carbon_price_for_cost_sharing(2026).unwrap().value, (dec!(55) + dec!(65)) / dec!(2));
}

#[test]
fn gas_emissions_follow_the_ordinance() {
    for year in 2021..=2027 {
        let per_gj = if year < 2023 { dec!(0.056) } else { dec!(0.0558) };
        assert_eq!(gas_emission_factor(year).unwrap().value, dec!(3.6) * dec!(0.903) * per_gj, "{year}");
    }
    assert_eq!(carbon_cost_of_gas(dec!(45), 2024).unwrap().round_dp(4), dec!(0.8163));
    assert_eq!(carbon_cost_of_gas(dec!(0), 2024).unwrap(), dec!(0));
    assert_eq!(carbon_cost_of_gas(dec!(-1), 2024), Err(Error::InvalidPrice));
    // No panic at the edge of the number type; the answer is an error or a number.
    let _ = carbon_cost_of_gas(Decimal::MAX, 2024);
}

#[test]
fn a_missing_year_is_an_error_that_names_the_years_held() {
    for year in [i32::MIN, 0, 2020, 2028, i32::MAX] {
        assert!(electricity_tax(year, ElectricityUse::Ordinary).is_err());
        assert!(gas_tax(year).is_err());
        assert!(chp_levy(year).is_err());
        assert!(offshore_levy(year).is_err());
        assert!(grid_use_surcharge(year, ConsumerGroup::Storage).is_err());
        assert!(carbon_price(year).is_err());
        assert!(carbon_price_for_cost_sharing(year).is_err());
        assert!(gas_emission_factor(year).is_err());
        assert!(carbon_cost_of_gas(dec!(55), year).is_err());
    }
    assert_eq!(
        chp_levy(2028).unwrap_err().to_string(),
        "no CHP levy for 2028: this version holds 2023 to 2027"
    );
    assert!(carbon_price_for_cost_sharing(2027).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn json_keeps_decimals_exact() {
    let json = serde_json::to_value(chp_levy(2026).unwrap()).unwrap();
    assert_eq!(json["value"], "0.446");
    assert_eq!(json["unit"], "cent_per_kwh");
    let fee = ConcessionFee::Gas(Municipality::UpTo25k);
    let text = serde_json::to_string(&fee).unwrap();
    assert_eq!(text, r#"{"gas":"up_to_25000"}"#);
    assert_eq!(serde_json::from_str::<ConcessionFee>(&text).unwrap(), fee);
}
