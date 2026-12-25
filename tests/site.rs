//! The website's figures are the library's.

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Error, Fuel, Municipality, Rate,
    carbon_price_for_cost_sharing, carbon_price_for_network_heat, concession_fee_cap, electricity_tax,
    emission_factor, energy_tax, levies,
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
    let in_2027 = electricity_tax(2027, ElectricityUse::Ordinary).unwrap();
    assert!(LANDING.contains(&format!("a = \"{in_2027} (1 EUR per MWh")));

    // The key figures an answer engine reads.
    let llms = include_str!("../site/static/llms.txt");
    let [chp, offshore, grid_use] = levies.map(|levy| levy.value);
    for figure in [
        format!("{since_2003} from 2003 to 2026"),
        format!("{in_2027} in 2027 only"),
        format!("KWKG-Umlage {chp}, Offshore-Netzumlage {offshore}"),
        format!("(§ 19 StromNEV) {grid_use}, together {together} ct/kWh"),
        format!("natural gas {}", energy_tax(2027, Fuel::NaturalGas).unwrap()),
        format!("heating oil {}", energy_tax(2027, Fuel::HeatingOil).unwrap()),
        format!("liquid gas {}", energy_tax(2027, Fuel::LiquidGas).unwrap()),
        format!("{} for 2026", carbon_price_for_cost_sharing(2026).unwrap()),
        format!("{} for 2027", carbon_price_for_cost_sharing(2027).unwrap()),
        format!("{} on bills of 2027", carbon_price_for_network_heat(2027).unwrap()),
        format!("natural gas: {} kg", emission_factor(2027, Fuel::NaturalGas).unwrap().value),
    ] {
        assert!(llms.contains(&figure), "{figure}");
    }
}

/// The numbers in the text of a page, without code, links and the hero, which only the English page holds.
fn numbers(page: &str, german: bool) -> std::collections::BTreeSet<String> {
    let page = page.split_once("[[extra.stats]]").map_or(page, |(_, rest)| rest).replace("Rust 1.85", "");
    let page = page.lines().filter(|line| !line.starts_with("updated =")).collect::<Vec<_>>().join("\n");
    let prose = page.split("```").step_by(2).collect::<String>();
    let prose = prose.split('`').step_by(2).collect::<String>();
    let prose = prose.split("](").enumerate().map(|(i, part)| match part.split_once(')') {
        Some((_, rest)) if i > 0 => rest,
        _ => part,
    });
    let (thousands, point) = if german { ('.', ',') } else { (',', '.') };
    prose
        .flat_map(|part| part.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')))
        .map(|number| number.trim_matches([',', '.']).replace(thousands, "").replace(point, "."))
        .filter(|number| !number.is_empty())
        .collect()
}

#[test]
fn both_languages_state_the_same_numbers() {
    macro_rules! pages {
        ($($name:literal),+) => {[$((
            $name,
            include_str!(concat!("../site/content/", $name, ".md")),
            include_str!(concat!("../site/content/", $name, ".de.md")),
        )),+]};
    }
    let pages = pages![
        "_index",
        "docs/_index",
        "docs/answers-and-errors",
        "docs/co2",
        "docs/concession-fee",
        "docs/electricity",
        "docs/figures",
        "docs/getting-started",
        "docs/glossary",
        "docs/heating",
        "docs/verification"
    ];
    for (name, english, german) in pages {
        assert_eq!(numbers(english, false), numbers(german, true), "{name}");
    }
    let rates = (include_str!("../RATES.md"), include_str!("../site/includes/rates.de.md"));
    assert_eq!(numbers(rates.0, false), numbers(rates.1, true), "the page of figures");
}

#[test]
fn the_website_names_the_version_of_the_package() {
    let config = include_str!("../site/config.toml");
    assert!(config.contains(concat!("\nversion = \"", env!("CARGO_PKG_VERSION"), "\"\n")));
}

#[cfg(feature = "serde")]
#[test]
fn the_data_file_holds_every_figure_once() {
    use abgaben::*;
    use serde_json::{Value, from_value, json};

    fn stage(price: CarbonPrice, stage: &str) -> Option<Rate> {
        match (price, stage) {
            (CarbonPrice::Fixed(rate), "fixed") => Some(rate),
            (CarbonPrice::Auction { min, .. }, "min") => Some(min),
            (CarbonPrice::Auction { max, .. }, "max") => Some(max),
            (CarbonPrice::Auction { result, .. }, "result") => result,
            (CarbonPrice::Auction { sale, .. }, "sale") => Some(sale),
            (CarbonPrice::Auction { later, .. }, "later") => Some(later),
            _ => None,
        }
    }

    let file: Vec<Value> = serde_json::from_str(include_str!("../site/static/figures.json")).unwrap();
    let mut asked = std::collections::BTreeSet::new();
    let mut per_figure = std::collections::BTreeMap::new();
    for entry in &file {
        let year = entry["year"].as_i64().unwrap_or_default() as i32;
        let argument = |name: &str| entry[name].clone();
        let figure = entry["figure"].as_str().unwrap();
        let rate = match figure {
            "chp_levy" => chp_levy(year),
            "offshore_levy" => offshore_levy(year),
            "grid_use_surcharge" => grid_use_surcharge(year, from_value(argument("group")).unwrap()),
            "electricity_tax" => electricity_tax(year, from_value(argument("use")).unwrap()),
            "energy_tax" => energy_tax(year, from_value(argument("fuel")).unwrap()),
            "emission_factor" => emission_factor(year, from_value(argument("fuel")).unwrap()),
            "carbon_price" => {
                Ok(stage(carbon_price(year).unwrap(), entry["stage"].as_str().unwrap()).unwrap())
            }
            "carbon_price_for_cost_sharing" => carbon_price_for_cost_sharing(year),
            "carbon_price_for_network_heat" => carbon_price_for_network_heat(year),
            "concession_fee_cap" => Ok(concession_fee_cap(from_value(argument("fee")).unwrap())),
            other => panic!("{other}"),
        };
        for (field, value) in json!(rate.unwrap()).as_object().unwrap() {
            assert_eq!(&entry[field], value, "{entry}");
        }
        assert!(entry["value"].is_string(), "{entry}");
        let question =
            ["year", "group", "use", "fuel", "stage", "fee"].map(|name| argument(name).to_string());
        assert!(asked.insert((figure, question)), "twice: {entry}");
        *per_figure.entry(figure).or_insert(0) += 1;
    }
    // Counted by hand: years times arguments. Every entry is a different question, so none is missing.
    let expected = [
        ("carbon_price", 5 + 5 + 4), // no auction result for 2027 yet
        ("carbon_price_for_cost_sharing", 7),
        ("carbon_price_for_network_heat", 5),
        ("chp_levy", 5),
        ("concession_fee_cap", 3 * 4 + 3),
        ("electricity_tax", 25 + 24 + 16),
        ("emission_factor", 7 * 3),
        ("energy_tax", 7 * 3),
        ("grid_use_surcharge", 5 * 4),
        ("offshore_levy", 5),
    ];
    assert_eq!(per_figure, std::collections::BTreeMap::from(expected));
}
