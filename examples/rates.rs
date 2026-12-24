//! Writes every figure of the library as one page: `cargo run --example rates > RATES.md`

use abgaben::{
    CarbonPrice, ConcessionFee, ConsumerGroup, ElectricityUse, Fuel, Municipality, Rate, Unit, carbon_price,
    carbon_price_for_cost_sharing, carbon_price_for_network_heat, chp_levy, concession_fee_cap,
    electricity_tax, emission_factor, energy_tax, grid_use_surcharge, offshore_levy,
};

/// The years asked for; a table shows those in which it holds a figure.
const YEARS: std::ops::RangeInclusive<i32> = 1999..=2030;

type Figure = Box<dyn Fn(i32) -> Option<Rate>>;

/// The figure, linked to its source; the law and the reading date appear when the pointer rests on it.
fn linked(rate: &Rate) -> String {
    let mark = if rate.reservation.is_some() { " \\*" } else { "" };
    format!("[{}]({} \"{}, read {}\"){mark}", rate.value, rate.source.url, rate.law, rate.source.read)
}

/// The years held, as spans in which no row changes: one column each.
fn columns(rows: &[(&str, Figure)]) -> Vec<(i32, i32)> {
    let at = |year| rows.iter().map(|(_, figure)| figure(year)).collect::<Vec<_>>();
    let mut spans: Vec<(i32, i32)> = Vec::new();
    for year in YEARS.filter(|&year| at(year).iter().any(Option::is_some)) {
        match spans.last_mut() {
            Some((_, last)) if *last + 1 == year && at(*last) == at(year) => *last = year,
            _ => spans.push((year, year)),
        }
    }
    spans
}

fn table(title: &str, rows: Vec<(&str, Figure)>) {
    let columns = columns(&rows);
    println!("\n## {title}\n");
    print!("| | Unit |");
    for (first, last) in &columns {
        if first == last { print!(" {first} |") } else { print!(" {first}–{last} |") }
    }
    println!(" Law |\n|---|---|{}---|", "--:|".repeat(columns.len()));
    // One note per reservation, naming every figure it covers.
    let mut notes: Vec<(&str, Vec<String>)> = Vec::new();
    for (detail, figure) in rows {
        let mut laws: Vec<&str> = YEARS.filter_map(&figure).map(|rate| rate.law).collect();
        laws.dedup();
        // The name of the newest year: names change.
        let latest = YEARS.rev().find_map(&figure).expect("every row holds a figure");
        let name = if detail.is_empty() { latest.name.into() } else { format!("{}, {detail}", latest.name) };
        print!("| {name} | {} |", latest.unit);
        for &(first, last) in &columns {
            let rate = figure(first);
            print!(" {} |", rate.as_ref().map_or("–".into(), linked));
            if let Some(rate) = rate.filter(|rate| rate.reservation.is_some()) {
                let why = rate.reservation.unwrap_or_default();
                let years = if first == last { first.to_string() } else { format!("{first}–{last}") };
                let what = format!("{name} {years} ({})", rate.law);
                match notes.iter_mut().find(|(reason, _)| *reason == why) {
                    Some((_, figures)) => figures.push(what),
                    None => notes.push((why, vec![what])),
                }
            }
        }
        println!(" {} |", laws.join("; "));
    }
    for (why, figures) in notes {
        println!("\n\\* {}: {why}.", figures.join("; "));
    }
}

fn stage(pick: fn(CarbonPrice) -> Option<Rate>) -> Figure {
    Box::new(move |year| carbon_price(year).ok().and_then(pick))
}

/// A ceiling that may depend on the size of the municipality.
type ByPopulation = fn(Municipality) -> ConcessionFee;

fn main() {
    println!("# All figures\n");
    println!(
        "Net of value added tax. Every figure links to the page it was read from; law and reading date show when"
    );
    println!(
        "the pointer rests on it. Years in which nothing changed share a column. A dash means: not held, or there"
    );
    println!("is none. Written by `examples/rates.rs`, so it always shows what the library returns.");

    let surcharge = |group| -> Figure { Box::new(move |y| grid_use_surcharge(y, group).ok()) };
    table(
        "Levies on electricity",
        vec![
            ("", Box::new(|y| chp_levy(y).ok())),
            ("", Box::new(|y| offshore_levy(y).ok())),
            ("up to 1,000,000 kWh (A′)", surcharge(ConsumerGroup::A)),
            ("beyond (B′)", surcharge(ConsumerGroup::B)),
            ("beyond, energy-intensive (C′)", surcharge(ConsumerGroup::C)),
            ("storage (§ 21 EnFG)", surcharge(ConsumerGroup::Storage)),
        ],
    );
    println!("\nUntil 2024 the surcharge was called § 19 StromNEV-Umlage.");

    let electricity = |usage| -> Figure { Box::new(move |y| electricity_tax(y, usage).ok()) };
    let tax = |fuel| -> Figure { Box::new(move |y| energy_tax(y, fuel).ok()) };
    table(
        "Taxes",
        vec![
            ("", electricity(ElectricityUse::Ordinary)),
            ("rail and trolleybuses", electricity(ElectricityUse::RailOrTrolleybus)),
            ("", electricity(ElectricityUse::ShorePower)),
            ("", tax(Fuel::NaturalGas)),
            ("", tax(Fuel::HeatingOil)),
            ("", tax(Fuel::LiquidGas)),
        ],
    );
    println!(
        "\nIn 2027 the reduced rate for rail and trolleybuses does not apply: they pay the ordinary rate."
    );

    table(
        "CO₂ price",
        vec![
            ("", stage(|p| if let CarbonPrice::Fixed(rate) = p { Some(rate) } else { None })),
            ("", stage(|p| if let CarbonPrice::Auction { min, .. } = p { Some(min) } else { None })),
            ("", stage(|p| if let CarbonPrice::Auction { max, .. } = p { Some(max) } else { None })),
            ("", stage(|p| if let CarbonPrice::Auction { result, .. } = p { result } else { None })),
            ("", stage(|p| if let CarbonPrice::Auction { sale, .. } = p { Some(sale) } else { None })),
            ("", stage(|p| if let CarbonPrice::Auction { later, .. } = p { Some(later) } else { None })),
            ("", Box::new(|y| carbon_price_for_cost_sharing(y).ok())),
            ("", Box::new(|y| carbon_price_for_network_heat(y).ok())),
        ],
    );
    println!("\nThe price for heat from EU ETS 1 plants goes by the year of the bill, not of delivery.");

    let factor = |fuel| -> Figure { Box::new(move |y| emission_factor(y, fuel).ok()) };
    table(
        "CO₂ per billed unit",
        vec![("", factor(Fuel::NaturalGas)), ("", factor(Fuel::HeatingOil)), ("", factor(Fuel::LiquidGas))],
    );
    println!("\nA kilowatt-hour of natural gas is one of gross calorific value (Brennwert), as billed.");

    println!("\n## Ceilings of the concession fee\n");
    println!("{}, by inhabitants of the municipality. The fee itself is agreed locally.\n", Unit::CentPerKwh);
    println!("| | to 25,000 | to 100,000 | to 500,000 | more | Law |\n|---|--:|--:|--:|--:|---|");
    let by_size: [(&str, ByPopulation); 6] = [
        ("Electricity, tariff customers", ConcessionFee::Electricity),
        ("Electricity, off-peak (Schwachlast)", |_| ConcessionFee::ElectricityOffPeak),
        ("Electricity, special contracts", |_| ConcessionFee::ElectricitySpecialContract),
        ("Gas, cooking and hot water only", ConcessionFee::GasCookingAndHotWater),
        ("Gas, other tariff customers", ConcessionFee::Gas),
        ("Gas, special contracts", |_| ConcessionFee::GasSpecialContract),
    ];
    for (name, fee) in by_size {
        let caps = [10_000, 50_000, 200_000, 1_000_000]
            .map(|inhabitants| concession_fee_cap(fee(Municipality::with_population(inhabitants))));
        println!("| {name} | {} | {} |", caps.map(|cap| linked(&cap)).join(" | "), caps[0].law);
    }
}
