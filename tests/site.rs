//! The website's figures are the library's.

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Error, Fuel, Municipality, Rate,
    carbon_price_for_network_heat, concession_fee_cap, electricity_tax, emission_factor, energy_tax, levies,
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

/// The columns of the table that holds `row`, as spans of years, and the row's cells under them.
fn row_of(page: &str, row: &str) -> Vec<((i32, i32), String)> {
    let lines: Vec<&str> = page.lines().collect();
    let at = lines.iter().position(|line| line.starts_with(&format!("| {row} |"))).expect(row);
    let head = lines[..at].iter().rev().find(|line| line.starts_with("| | Unit |")).unwrap();
    let cells = |line: &str| line.split(" | ").skip(2).map(str::to_owned).collect::<Vec<_>>();
    let spans = cells(head).into_iter().filter_map(|span| {
        let mut years = span.split('–').map(|year| year.trim_matches([' ', '|']).parse::<i32>());
        let first = years.next()?.ok()?;
        Some((first, years.next().unwrap_or(Ok(first)).ok()?))
    });
    spans.zip(cells(lines[at])).collect()
}

#[test]
fn the_figures_page_shows_every_year_of_a_merged_table_under_its_column() {
    type Figure = fn(i32) -> Result<Rate, Error>;
    let page = include_str!("../RATES.md");
    let rows: [(&str, Figure); 9] = [
        ("Stromsteuer", |y| electricity_tax(y, ElectricityUse::Ordinary)),
        ("Stromsteuer, rail and trolleybuses", |y| electricity_tax(y, ElectricityUse::RailOrTrolleybus)),
        ("Stromsteuer, ermäßigt (Landstrom)", |y| electricity_tax(y, ElectricityUse::ShorePower)),
        ("Energiesteuer Erdgas", |y| energy_tax(y, Fuel::NaturalGas)),
        ("Energiesteuer Heizöl", |y| energy_tax(y, Fuel::HeatingOil)),
        ("Energiesteuer Flüssiggas", |y| energy_tax(y, Fuel::LiquidGas)),
        ("CO₂-Emissionsfaktor Erdgas", |y| emission_factor(y, Fuel::NaturalGas)),
        ("CO₂-Emissionsfaktor Heizöl", |y| emission_factor(y, Fuel::HeatingOil)),
        ("CO₂-Emissionsfaktor Flüssiggas", |y| emission_factor(y, Fuel::LiquidGas)),
    ];
    for (row, figure) in rows {
        let columns = row_of(page, row);
        for year in 1999..=2030 {
            let cell = columns.iter().find(|((first, last), _)| (*first..=*last).contains(&year));
            match (figure(year), cell) {
                (Ok(rate), Some((_, cell))) => {
                    let shown = format!("[{}]({} \"{}, read ", rate.value, rate.source.url, rate.law);
                    assert!(cell.starts_with(&shown), "{row} {year}");
                }
                (Err(_), Some((_, cell))) => assert_eq!(cell, "–", "{row} {year}"),
                (held, None) => assert!(held.is_err(), "{row} {year} is not on the page"),
            }
        }
    }
}

#[test]
fn no_page_gives_the_electricity_tax_a_later_first_year() {
    for (name, page) in [
        ("README.md", include_str!("../README.md")),
        ("llms.txt", include_str!("../site/static/llms.txt")),
        ("_index.md", LANDING),
        ("electricity.md", include_str!("../site/content/docs/electricity.md")),
        ("lib.rs", include_str!("../src/lib.rs")),
    ] {
        assert!(!page.contains("Stromsteuer 2021") && !page.contains("tax from 2021"), "{name}");
        assert!(page.contains("2003"), "{name}");
    }
}

#[test]
fn the_frequently_asked_questions_quote_the_library() {
    let since_2003 = electricity_tax(2003, ElectricityUse::Ordinary).unwrap();
    assert!(LANDING.contains(&format!("Since when is the Stromsteuer {since_2003}?")));
    let rail = electricity_tax(2004, ElectricityUse::RailOrTrolleybus).unwrap();
    assert!(LANDING.contains(&format!("has been {rail} since 2004")));
    let levies = levies(2027, ConsumerGroup::A).unwrap();
    for levy in &levies {
        assert!(LANDING.contains(&format!("{} {} ct/kWh", levy.name, levy.value)), "{}", levy.name);
    }
    let together: Decimal = levies.iter().map(|levy| levy.value).sum();
    assert!(LANDING.contains(&format!("{together} ct/kWh together")));
}
