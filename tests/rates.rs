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

/// Every figure of every year held.
fn all_figures() -> Vec<(i32, Rate)> {
    use ConsumerGroup::*;
    let mut all = Vec::new();
    for year in 2003..=2027 {
        let mut add = |rate: Result<Rate, Error>| all.extend(rate.ok().map(|r| (year, r)));
        for group in [A, B, C, Storage] {
            for rate in levies(year, group).into_iter().flatten() {
                add(Ok(rate));
            }
        }
        for usage in [ElectricityUse::Ordinary, ElectricityUse::RailOrTrolleybus, ElectricityUse::ShorePower]
        {
            add(electricity_tax(year, usage));
        }
        for fuel in [Fuel::NaturalGas, Fuel::HeatingOil, Fuel::LiquidGas] {
            add(energy_tax(year, fuel));
            add(emission_factor(year, fuel));
            add(carbon_cost(year, fuel, dec!(65)));
        }
        add(carbon_price_for_cost_sharing(year));
        add(carbon_price_for_network_heat(year));
        match carbon_price(year) {
            Ok(CarbonPrice::Fixed(rate)) => add(Ok(rate)),
            Ok(CarbonPrice::Auction { min, max, result, sale, later, .. }) => {
                for rate in [Some(min), Some(max), result, Some(sale), Some(later)].into_iter().flatten() {
                    add(Ok(rate));
                }
            }
            _ => assert!(!CARBON_PRICE_YEARS.contains(&year)),
        }
    }
    all.push((2027, concession_fee_cap(ConcessionFee::ElectricityOffPeak)));
    all
}

#[test]
fn every_figure_explains_itself() {
    let all = all_figures();
    assert!(all.len() > 100);
    for (year, rate) in all {
        assert!(!rate.name.is_empty() && rate.law.contains(['§', 'A']), "{year} {rate:#}");
        assert!(!rate.source.title.is_empty() && rate.source.url.starts_with("https://"), "{year} {rate:#}");
        assert!(
            rate.source.url.is_ascii() && !rate.source.url.contains(' '),
            "ready to open: {year} {rate:#}"
        );
        let Date { year: read, month, day } = rate.source.read;
        assert!(read >= 2026 && (1..=12).contains(&month) && (1..=31).contains(&day), "{year} {rate:#}");
    }
}

#[test]
fn no_figure_carries_a_reservation() {
    let open: Vec<_> = all_figures().into_iter().filter(|(_, rate)| rate.reservation.is_some()).collect();
    assert_eq!(open, []);
}

#[test]
fn names_follow_the_year() {
    let name = |year| grid_use_surcharge(year, ConsumerGroup::B).unwrap().name;
    assert_eq!([name(2023), name(2024)], ["§ 19 StromNEV-Umlage"; 2]);
    assert_eq!([name(2025), name(2027)], ["Aufschlag für besondere Netznutzung"; 2]);
    let url = grid_use_surcharge(2024, ConsumerGroup::A).unwrap().source.url;
    assert!(url.ends_with("/-19-StromNEV-Umlage-2024"), "{url}");
}

#[test]
fn levies_returns_the_three_in_one_go() {
    for group in [ConsumerGroup::A, ConsumerGroup::C] {
        let each = [chp_levy(2026), offshore_levy(2026), grid_use_surcharge(2026, group)].map(Result::unwrap);
        assert_eq!(levies(2026, group).unwrap(), each);
    }
}

#[test]
fn electricity_tax_as_in_the_law() {
    use ElectricityUse::*;
    // EUR/MWh in the law, ct/kWh here: one tenth.
    let per_mwh = |year, usage| electricity_tax(year, usage).unwrap().value * dec!(10);
    // § 3 as recast from 2003-01-01 (BGBl. I 2002 S. 4602): "20,50 Euro für eine Megawattstunde".
    for year in 2003..=2026 {
        assert_eq!(per_mwh(year, Ordinary), dec!(20.50), "{year}");
    }
    // § 9 Abs. 2 from 2004-01-01 (BGBl. I 2003 S. 3076): "11,42 Euro"; in 2003 it was 10,20 Euro.
    for year in 2004..=2026 {
        assert_eq!(per_mwh(year, RailOrTrolleybus), dec!(11.42), "{year}");
    }
    // § 9 Abs. 3 from 2011-07-23 (BGBl. I 2011 S. 282, 1726): "0,50 Euro"; 2012 is its first full year.
    for year in 2012..=2027 {
        assert_eq!(per_mwh(year, ShorePower), dec!(0.50), "{year}");
    }
    // Each use from its own first year, and nothing before it.
    for (usage, first, message) in [
        (Ordinary, 2003, "no electricity tax for 2002: this version holds 2003 to 2027"),
        (
            RailOrTrolleybus,
            2004,
            "no electricity tax for rail and trolleybuses for 2003: this version holds 2004 to 2027",
        ),
        (ShorePower, 2012, "no electricity tax for shore power for 2011: this version holds 2012 to 2027"),
    ] {
        assert_eq!(usage.years(), first..=2027);
        assert_eq!(electricity_tax(first - 1, usage).unwrap_err().to_string(), message);
        for year in 1995..=2032 {
            assert_eq!(electricity_tax(year, usage).is_ok(), usage.years().contains(&year), "{year}");
        }
        let source = electricity_tax(first, usage).unwrap().source;
        assert!(source.title.contains(&format!("in force since {first}-01-01")) || usage == ShorePower);
        assert!(source.title.contains("BGBl. I 20"), "{}", source.title);
    }
    // § 16 StromStG (BGBl. 2026 I Nr. 393): Abs. 2 "1,00 Euro für eine Megawattstunde"; Abs. 3: the rate of
    // § 9 Abs. 2 does not apply, permits allow only electricity taxed under § 3. § 9 Abs. 3 is not touched.
    assert_eq!(per_mwh(2027, Ordinary), dec!(1));
    assert_eq!(per_mwh(2027, RailOrTrolleybus), dec!(1));
    assert_eq!(per_mwh(2027, ShorePower), dec!(0.50));

    let ordinary = electricity_tax(2027, Ordinary).unwrap();
    assert_eq!(format!("{ordinary:#}"), "Stromsteuer: 0.1 ct/kWh (§ 16 Abs. 2 StromStG)");
    let rail = electricity_tax(2027, RailOrTrolleybus).unwrap();
    assert_eq!(format!("{rail:#}"), "Stromsteuer: 0.1 ct/kWh (§ 16 Abs. 3 StromStG)");
    for rate in [ordinary, rail] {
        assert!(rate.source.title.contains("BGBl. 2026 I Nr. 393"), "{}", rate.source.title);
        assert!(
            rate.source.url.starts_with("https://www.recht.bund.de/bgbl/1/2026/393/"),
            "{}",
            rate.source.url
        );
    }
    assert_eq!(electricity_tax(2026, Ordinary).unwrap().law, "§ 3 StromStG");
    assert_eq!(electricity_tax(2027, ShorePower).unwrap().law, "§ 9 Abs. 3 StromStG");
    assert_eq!(
        electricity_tax(2028, Ordinary).unwrap_err().to_string(),
        "no electricity tax for 2028: this version holds 2003 to 2027; \
         the rate of 2027 is limited to that year, and the law has not been read for 2028"
    );
}

#[test]
fn energy_tax_as_in_the_law() {
    for year in 2021..=2027 {
        let heating = |fuel| energy_tax(year, fuel).unwrap().to_string();
        assert_eq!(heating(Fuel::NaturalGas), "0.55 ct/kWh"); // 5,50 EUR je MWh
        assert_eq!(heating(Fuel::HeatingOil), "6.135 ct/l"); // 61,35 EUR je 1 000 l
        assert_eq!(heating(Fuel::LiquidGas), "6.06 ct/kg"); // 60,60 EUR je 1 000 kg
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
    // DEHSt: all eleven auctions of 2026 ended at 65 EUR; those of 2027 have not begun.
    for (year, cleared, after, next_year) in [(2026, Some(dec!(65)), 68, 70), (2027, None, 71, 73)] {
        let CarbonPrice::Auction { min, max, result, sale, later, .. } = carbon_price(year).unwrap() else {
            panic!("{year}")
        };
        assert_eq!([min.value, max.value], [dec!(55), dec!(65)]);
        assert_eq!([sale.value, later.value], [after.into(), next_year.into()]);
        assert_eq!(result.map(|rate| rate.value), cleared);
    }
    // DEHSt im Umweltbundesamt, 11.12.2026: "beträgt daher der maßgebliche Preis je Emissionszertifikat: 65 Euro".
    let sharing = carbon_price_for_cost_sharing(2027).unwrap();
    assert_eq!((sharing.value, sharing.reservation), (dec!(65), None));
    assert!(sharing.source.url.starts_with("https://www.dehst.de/"), "{}", sharing.source.url);
    assert_eq!(sharing.law, "§ 4 Abs. 1 Nr. 3 CO2KostAufG");
    // The corridor and the later prices name the law that set them for 2027.
    let CarbonPrice::Auction { max, sale, .. } = carbon_price(2027).unwrap() else { panic!("2027") };
    for rate in [max, sale] {
        assert!(rate.source.title.contains("BGBl. 2026 I Nr. 359"), "{}", rate.source.title);
    }
    assert_eq!(carbon_price_for_cost_sharing(2026).unwrap().value, (dec!(55) + dec!(65)) / dec!(2));
}

/// § 10 Abs. 2 BEHG, §§ 14, 15 BEHV: what the state sells a certificate at, one test per kind of year.
#[test]
fn a_certificate_of_a_fixed_year_has_its_price_alone() {
    for (year, price) in
        [(2021, dec!(25)), (2022, dec!(30)), (2023, dec!(30)), (2024, dec!(45)), (2025, dec!(55))]
    {
        let law = carbon_price(year).unwrap();
        let bought = law.certificate(price).unwrap();
        assert_eq!((bought.value, bought.unit), (price, Unit::EuroPerTonne), "{year}");
        assert_eq!((bought.name, bought.law), ("CO₂-Festpreis", "§ 10 Abs. 2 Satz 2 BEHG"), "{year}");
        assert_eq!(law.certificate(price + dec!(0.00)), Some(bought), "{year}");
        for other in [price - dec!(0.01), price + dec!(0.01), dec!(0), -price, Decimal::MAX, Decimal::MIN] {
            assert_eq!(law.certificate(other), None, "{year} {other}");
        }
    }
    // 30 EUR was the price of 2022 and 2023, 55 EUR is in the corridor of 2026 and 2027.
    let years = |price| {
        CARBON_PRICE_YEARS
            .filter(|&year| carbon_price(year).unwrap().certificate(price).is_some())
            .collect::<Vec<_>>()
    };
    assert_eq!(years(dec!(30)), [2022, 2023]);
    assert_eq!(years(dec!(55)), [2025, 2026, 2027]);
}

#[test]
fn a_certificate_of_an_auction_year_names_its_sale() {
    const AUCTION: (&str, &str) = ("CO₂-Zuschlagspreis", "§ 10 Abs. 2 Satz 4 BEHG");
    for (year, sale, later) in [(2026, dec!(68), dec!(70)), (2027, dec!(71), dec!(73))] {
        let law = carbon_price(year).unwrap();
        for (price, (name, provision), page) in [
            (dec!(55), AUCTION, "/behg/__10.html"),
            (dec!(55.01), AUCTION, "/behg/__10.html"),
            (dec!(61.37), AUCTION, "/behg/__10.html"),
            (dec!(64.99), AUCTION, "/behg/__10.html"),
            (dec!(65.000), AUCTION, "/behg/__10.html"),
            (sale, ("CO₂-Überschussmengenpreis", "§ 14 BEHV"), "/behv/__14.html"),
            (later, ("CO₂-Nachkaufmengenpreis", "§ 15 BEHV"), "/behv/__15.html"),
        ] {
            let bought = law.certificate(price).unwrap();
            assert_eq!((bought.value, bought.name, bought.law), (price, name, provision), "{year}");
            assert!(bought.source.url.ends_with(page), "{year} {price}");
        }
        let between = (sale + later) / dec!(2);
        for price in [dec!(54.99), dec!(65.01), dec!(66.50), sale - dec!(0.01), between, later + dec!(0.01)] {
            assert_eq!(law.certificate(price), None, "{year} {price}");
        }
        for price in [dec!(0), dec!(-60), Decimal::MAX, Decimal::MIN] {
            assert_eq!(law.certificate(price), None, "{year} {price}");
        }
    }
    // Each year's later prices are its own.
    assert_eq!(carbon_price(2026).unwrap().certificate(dec!(71)), None);
    assert_eq!(carbon_price(2027).unwrap().certificate(dec!(68)), None);
}

#[test]
fn the_years_of_a_figure_are_the_years_with_an_answer() {
    type Asks = fn(i32) -> bool;
    let figures: [(_, _, Asks); 6] = [
        (LEVY_YEARS, 2023..=2027, |year| levies(year, ConsumerGroup::A).is_ok()),
        (ENERGY_TAX_YEARS, 2021..=2027, |year| energy_tax(year, Fuel::LiquidGas).is_ok()),
        (CARBON_PRICE_YEARS, 2021..=2027, |year| carbon_price(year).is_ok()),
        (COST_SHARING_YEARS, 2021..=2027, |year| carbon_price_for_cost_sharing(year).is_ok()),
        (NETWORK_HEAT_YEARS, 2023..=2027, |year| carbon_price_for_network_heat(year).is_ok()),
        (EMISSION_FACTOR_YEARS, 2021..=2027, |year| emission_factor(year, Fuel::HeatingOil).is_ok()),
    ];
    for (years, typed, answers) in figures {
        assert_eq!(years, typed);
        for year in 2000..=2035 {
            assert_eq!(answers(year), typed.contains(&year), "{year}");
        }
    }
}

/// Fixes a figure when the test is built, asks for it again when it runs, and compares.
macro_rules! assert_fixed_at_build_time {
    ($($type:ty = $lookup:expr),+ $(,)?) => {$({
        const FIXED: $type = match $lookup {
            Ok(figure) => figure,
            Err(_) => panic!("no figure for this year"),
        };
        assert_eq!($lookup, Ok(FIXED), stringify!($lookup));
    })+};
}

#[test]
fn every_lookup_works_at_build_time() {
    assert_fixed_at_build_time! {
        [Rate; 3] = levies(2027, ConsumerGroup::B),
        Rate = chp_levy(2023),
        Rate = offshore_levy(2025),
        Rate = grid_use_surcharge(2024, ConsumerGroup::C),
        Rate = electricity_tax(2003, ElectricityUse::Ordinary),
        Rate = electricity_tax(2027, ElectricityUse::RailOrTrolleybus),
        Rate = energy_tax(2021, Fuel::HeatingOil),
        CarbonPrice = carbon_price(2025),
        CarbonPrice = carbon_price(2026),
        Rate = carbon_price_for_cost_sharing(2027),
        Rate = carbon_price_for_network_heat(2023),
        Rate = emission_factor(2022, Fuel::NaturalGas),
    }
    const CAP: Rate = concession_fee_cap(ConcessionFee::GasSpecialContract);
    assert_eq!(CAP.value, dec!(0.03));
}

#[test]
fn network_heat_goes_by_the_year_of_the_bill() {
    // DEHSt im Umweltbundesamt: "für Rechnungsstellungen im Kalenderjahr …", the average of the year before.
    let published = [
        (2023, dec!(80.40)),
        (2024, dec!(83.68)),
        (2025, dec!(65.01)),
        (2026, dec!(73.86)),
        (2027, dec!(80.63)),
    ];
    for (billing_year, price) in published {
        let heat = carbon_price_for_network_heat(billing_year).unwrap();
        assert_eq!((heat.value, heat.unit), (price, Unit::EuroPerTonne), "{billing_year}");
        assert_eq!(heat.law, "§ 3 Abs. 4 Nr. 4 b CO2KostAufG");
        // Nobody mistakes it for the price by the year of delivery.
        let delivery = carbon_price_for_cost_sharing(billing_year).unwrap();
        assert!(heat.name != delivery.name && heat.law != delivery.law && heat.value != delivery.value);
    }
    assert!(carbon_price_for_network_heat(2022).is_err());
    assert_eq!(
        carbon_price_for_network_heat(2028).unwrap_err().to_string(),
        "no CO₂ price for network heat for 2028: this version holds 2023 to 2027; \
         the Umweltbundesamt publishes the average of a year's auctions by 31 March of the next"
    );
}

#[test]
fn emissions_follow_the_ordinances() {
    for year in 2021..=2027 {
        // The ordinances' table: conversion × calorific value × emission value.
        let (gas, liquid) = if year < 2023 {
            (dec!(3.2508) * dec!(0.056), dec!(45.7) * dec!(0.0663))
        } else {
            (dec!(3.2508) * dec!(0.0558), dec!(46.0) * dec!(0.0655))
        };
        let oil = dec!(0.845) * dec!(42.8) * dec!(0.074);
        for (fuel, factor, unit, cost_unit) in [
            (Fuel::NaturalGas, gas, "kg/kWh", "ct/kWh"),
            (Fuel::HeatingOil, oil, "kg/l", "ct/l"),
            (Fuel::LiquidGas, liquid, "kg/kg", "ct/kg"),
        ] {
            let held = emission_factor(year, fuel).unwrap();
            assert_eq!((held.value, held.unit.to_string().as_str()), (factor, unit), "{year}");
            let cost = carbon_cost(year, fuel, dec!(45)).unwrap();
            assert_eq!(
                (cost.value, cost.unit.to_string().as_str()),
                (dec!(4.5) * factor, cost_unit),
                "{year}"
            );
        }
    }
    assert_eq!(dec!(3.6) * dec!(0.903), dec!(3.2508));
}

#[test]
fn a_cost_is_exact_or_an_error() {
    let cost = |price| carbon_cost(2026, Fuel::NaturalGas, price).map(|rate| rate.value);
    assert_eq!(cost(dec!(65)), Ok(dec!(1.17906516)));
    assert_eq!(cost(dec!(64.987654321)), Ok(dec!(1.178841216000223944)));
    assert_eq!(cost(dec!(0)), Ok(dec!(0)));
    assert_eq!(cost(dec!(0.00)), Ok(dec!(0)));
    // Trailing zeros are not digits.
    assert_eq!(cost(dec!(65.00000000000000000000000000)), Ok(dec!(1.17906516)));
    for price in [
        dec!(-0.01),
        Decimal::MIN,
        Decimal::MAX,
        dec!(65.1234567890123456789012345),
        dec!(0.0000000000000000000000000001),
    ] {
        assert_eq!(cost(price), Err(Error::InvalidPrice), "{price}");
    }
}

#[test]
fn a_missing_year_is_an_error_that_names_the_years_held() {
    for year in [i32::MIN, 0, 2002, 2028, i32::MAX] {
        assert!(electricity_tax(year, ElectricityUse::Ordinary).is_err());
        assert!(levies(year, ConsumerGroup::A).is_err());
        assert!(chp_levy(year).is_err());
        assert!(offshore_levy(year).is_err());
        assert!(grid_use_surcharge(year, ConsumerGroup::Storage).is_err());
        assert!(carbon_price(year).is_err());
        assert!(carbon_price_for_cost_sharing(year).is_err());
        assert!(carbon_price_for_network_heat(year).is_err());
        for fuel in [Fuel::NaturalGas, Fuel::HeatingOil, Fuel::LiquidGas] {
            assert!(energy_tax(year, fuel).is_err());
            assert!(emission_factor(year, fuel).is_err());
            assert!(carbon_cost(year, fuel, dec!(55)).is_err());
        }
    }
    // § 11 EnFG and § 4 Abs. 3 CO2KostAufG name a day; no other law does.
    let due = |error: Error| match error {
        Error::NoData { due, .. } => due,
        _ => panic!("{error}"),
    };
    let day = |year, month, day| Some(Date { year, month, day });
    assert_eq!(due(chp_levy(2028).unwrap_err()), day(2027, 10, 25));
    assert_eq!(due(offshore_levy(2030).unwrap_err()), day(2029, 10, 25));
    assert_eq!(due(grid_use_surcharge(2028, ConsumerGroup::C).unwrap_err()), day(2027, 10, 25));
    assert_eq!(due(levies(i32::MAX, ConsumerGroup::A).unwrap_err()), day(i32::MAX - 1, 10, 25));
    assert_eq!(due(carbon_price_for_network_heat(2028).unwrap_err()), day(2028, 3, 31));
    assert_eq!(day(2027, 10, 25).unwrap().to_string(), "2027-10-25");
    assert!(day(2027, 10, 25) < day(2028, 3, 31));
    for early in [chp_levy(2022), chp_levy(i32::MIN), carbon_price_for_network_heat(2022)] {
        assert_eq!(due(early.unwrap_err()), None);
    }
    for unscheduled in [
        electricity_tax(2028, ElectricityUse::Ordinary),
        energy_tax(2028, Fuel::NaturalGas),
        carbon_price_for_cost_sharing(2028),
        emission_factor(2028, Fuel::NaturalGas),
        carbon_price(2028).map(|_| unreachable!()),
    ] {
        assert_eq!(due(unscheduled.unwrap_err()), None);
    }
    // Before the first year a hint about the next publication would not help.
    assert_eq!(
        chp_levy(2022).unwrap_err().to_string(),
        "no CHP levy for 2022: this version holds 2023 to 2027"
    );
    assert_eq!(
        carbon_price_for_cost_sharing(2028).unwrap_err().to_string(),
        "no CO₂ price for cost sharing for 2028: this version holds 2021 to 2027; \
         the Umweltbundesamt publishes a year at the latest ten working days before it begins"
    );
}

#[cfg(feature = "serde")]
#[test]
fn json_keeps_decimals_exact() {
    let json = serde_json::to_value(chp_levy(2026).unwrap()).unwrap();
    assert_eq!(json["value"], "0.446");
    assert_eq!(json["unit"], "cent_per_kwh");
    assert_eq!(json["name"], "KWKG-Umlage");
    assert_eq!(json["source"]["read"], "2026-12-11");
    assert_eq!(serde_json::to_string(&Fuel::HeatingOil).unwrap(), r#""heating_oil""#);
    let fee = ConcessionFee::Gas(Municipality::UpTo25k);
    let text = serde_json::to_string(&fee).unwrap();
    assert_eq!(text, r#"{"gas":"up_to_25000"}"#);
    assert_eq!(serde_json::from_str::<ConcessionFee>(&text).unwrap(), fee);
}
