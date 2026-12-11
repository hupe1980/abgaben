//! The website's figures are the library's.

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Municipality, concession_fee_cap, electricity_tax,
    levies,
};

const LANDING: &str = include_str!("../site/content/_index.md");

/// The `key = "value"` lines of the landing page's front matter, in order.
fn values(key: &str) -> Vec<&'static str> {
    let prefix = format!("{key} = \"");
    LANDING.lines().filter_map(|line| line.strip_prefix(prefix.as_str())?.strip_suffix('"')).collect()
}

#[test]
fn the_hero_shows_a_households_kilowatt_hour_as_the_library_computes_it() {
    assert!(LANDING.contains("year = 2027\n"));
    let town = Municipality::with_population(80_000);
    let mut rates = vec![electricity_tax(2027, ElectricityUse::Ordinary).unwrap()];
    rates.extend(levies(2027, ConsumerGroup::A).unwrap());
    rates.push(concession_fee_cap(ConcessionFee::Electricity(town)));

    let (names, laws, figures) = (values("name"), values("law"), values("value"));
    assert_eq!(names, rates.iter().map(|rate| rate.name).collect::<Vec<_>>());
    for (rate, (law, figure)) in rates.iter().zip(laws.iter().zip(&figures)) {
        assert!(rate.law.contains(law), "{}: {law} is not in {}", rate.name, rate.law);
        assert_eq!(rate.value.to_string(), *figure, "{}", rate.name);
    }
    let sum: Decimal = rates.iter().map(|rate| rate.value).sum();
    assert_eq!(values("sum"), [sum.to_string()]);
}

#[test]
fn the_frequently_asked_questions_quote_the_library() {
    let levies = levies(2027, ConsumerGroup::A).unwrap();
    for levy in &levies {
        assert!(LANDING.contains(&format!("{} {} ct/kWh", levy.name, levy.value)), "{}", levy.name);
    }
    let together: Decimal = levies.iter().map(|levy| levy.value).sum();
    assert!(LANDING.contains(&format!("{together} ct/kWh together")));
}
