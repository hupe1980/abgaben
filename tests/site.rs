//! The website's figures are the library's.

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Municipality, carbon_price_for_network_heat,
    concession_fee_cap, electricity_tax, levies,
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
    assert!(rates.iter().all(|rate| rate.reservation.is_none()), "say so on the landing page");
}

#[test]
fn no_page_calls_a_final_figure_pending() {
    for (name, page) in [
        ("README.md", include_str!("../README.md")),
        ("RATES.md", include_str!("../RATES.md")),
        ("llms.txt", include_str!("../site/static/llms.txt")),
        ("_index.md", LANDING),
        ("electricity.md", include_str!("../site/content/docs/electricity.md")),
        ("answers-and-errors.md", include_str!("../site/content/docs/answers-and-errors.md")),
    ] {
        assert!(!page.contains("not yet promulgated") && !page.contains("688/26"), "{name}");
    }
}

#[test]
fn the_carbon_page_shows_the_prices_for_network_heat() {
    let prices = [2023, 2024, 2025, 2026, 2027]
        .map(|year| carbon_price_for_network_heat(year).unwrap().value.to_string());
    let page = include_str!("../site/content/docs/co2.md");
    assert!(page.contains(&format!("| EUR/t | {} |", prices.join(" | "))));
    assert!(LANDING.contains(&format!("{} EUR per tonne on bills issued in 2027", prices[4])));
}

#[test]
fn the_figures_page_states_every_reservation() {
    let page = include_str!("../RATES.md");
    for year in 2021..=2027 {
        for usage in [ElectricityUse::Ordinary, ElectricityUse::RailOrTrolleybus, ElectricityUse::ShorePower]
        {
            let rate = electricity_tax(year, usage).unwrap();
            if let Some(why) = rate.reservation {
                assert!(page.contains(&format!("{why}.")), "{year} {rate:#}");
                assert!(page.contains(&format!(
                    "[{}]({} \"{}, read {}\") \\*",
                    rate.value, rate.source.url, rate.law, rate.source.read
                )));
            }
        }
    }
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
