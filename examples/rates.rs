//! Writes every figure of the library as one page: `cargo run --example rates > RATES.md`, in German with `-- de`.

use std::sync::LazyLock;

use abgaben::{
    CarbonPrice, ConcessionFee, ConsumerGroup, ElectricityUse, Fuel, Municipality, Rate, Unit, carbon_price,
    carbon_price_for_cost_sharing, carbon_price_for_network_heat, chp_levy, concession_fee_cap,
    electricity_tax, emission_factor, energy_tax, grid_use_surcharge, offshore_levy,
};

/// The years asked for; a table shows those in which it holds a figure.
const YEARS: std::ops::RangeInclusive<i32> = 1999..=2030;

type Figure = Box<dyn Fn(i32) -> Option<Rate>>;

static GERMAN: LazyLock<bool> = LazyLock::new(|| std::env::args().nth(1).as_deref() == Some("de"));

/// The text in the language asked for.
fn t<'a>(english: &'a str, german: &'a str) -> &'a str {
    if *GERMAN { german } else { english }
}

/// The figure, linked to its source; the law and the reading date appear when the pointer rests on it.
fn linked(rate: &Rate) -> String {
    let mark = if rate.reservation.is_some() { " \\*" } else { "" };
    let value = rate.value.to_string().replace('.', t(".", ","));
    let read = t("read", "gelesen am");
    format!("[{value}]({} \"{}, {read} {}\"){mark}", rate.source.url, rate.law, rate.source.read)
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
    print!("| | {} |", t("Unit", "Einheit"));
    for (first, last) in &columns {
        if first == last { print!(" {first} |") } else { print!(" {first}–{last} |") }
    }
    println!(" {} |\n|---|---|{}---|", t("Law", "Gesetz"), "--:|".repeat(columns.len()));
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
    println!("# {}\n", t("All figures", "Alle Werte"));
    println!(
        "{}",
        t(
            "Net of value added tax. Every figure links to the page it was read from; law and reading date show when\n\
             the pointer rests on it. Years in which nothing changed share a column. A dash means: not held, or there\n\
             is none.",
            "Ohne Umsatzsteuer. Jeder Wert führt zu der Seite, von der er gelesen wurde; Gesetz und Lesedatum zeigt\n\
             der Mauszeiger. Jahre ohne Änderung teilen sich eine Spalte. Ein Strich heißt: nicht enthalten oder nicht\n\
             vorhanden.",
        )
    );

    let surcharge = |group| -> Figure { Box::new(move |y| grid_use_surcharge(y, group).ok()) };
    table(
        t("Levies on electricity", "Umlagen auf Strom"),
        vec![
            ("", Box::new(|y| chp_levy(y).ok())),
            ("", Box::new(|y| offshore_levy(y).ok())),
            (t("up to 1,000,000 kWh (A′)", "bis 1.000.000 kWh (A′)"), surcharge(ConsumerGroup::A)),
            (t("beyond (B′)", "darüber (B′)"), surcharge(ConsumerGroup::B)),
            (t("beyond, energy-intensive (C′)", "darüber, stromintensiv (C′)"), surcharge(ConsumerGroup::C)),
            (t("storage (§ 21 EnFG)", "Speicher (§ 21 EnFG)"), surcharge(ConsumerGroup::Storage)),
        ],
    );
    println!(
        "\n{}",
        t(
            "Until 2024 the surcharge was called § 19 StromNEV-Umlage.",
            "Bis 2024 hieß der Aufschlag § 19 StromNEV-Umlage."
        )
    );

    let electricity = |usage| -> Figure { Box::new(move |y| electricity_tax(y, usage).ok()) };
    let tax = |fuel| -> Figure { Box::new(move |y| energy_tax(y, fuel).ok()) };
    table(
        t("Taxes", "Steuern"),
        vec![
            ("", electricity(ElectricityUse::Ordinary)),
            (
                t("rail and trolleybuses", "Schiene und Oberleitungsbusse"),
                electricity(ElectricityUse::RailOrTrolleybus),
            ),
            ("", electricity(ElectricityUse::ShorePower)),
            ("", tax(Fuel::NaturalGas)),
            ("", tax(Fuel::HeatingOil)),
            ("", tax(Fuel::LiquidGas)),
        ],
    );
    println!(
        "\n{}",
        t(
            "In 2027 the reduced rate for rail and trolleybuses does not apply: they pay the ordinary rate.",
            "2027 gilt der ermäßigte Satz für Schiene und Oberleitungsbusse nicht: Sie zahlen den Regelsatz."
        )
    );

    table(
        t("CO₂ price", "CO₂-Preis"),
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
    println!(
        "\n{}",
        t(
            "The price for heat from EU ETS 1 plants goes by the year of the bill, not of delivery.",
            "Der Preis für Wärme aus EU-ETS-1-Anlagen richtet sich nach dem Jahr der Rechnung, nicht der Lieferung."
        )
    );

    let factor = |fuel| -> Figure { Box::new(move |y| emission_factor(y, fuel).ok()) };
    table(
        t("CO₂ per billed unit", "CO₂ je abgerechneter Einheit"),
        vec![("", factor(Fuel::NaturalGas)), ("", factor(Fuel::HeatingOil)), ("", factor(Fuel::LiquidGas))],
    );
    println!(
        "\n{}",
        t(
            "A kilowatt-hour of natural gas is one of gross calorific value (Brennwert), as billed.",
            "Eine Kilowattstunde Erdgas ist eine nach Brennwert, wie abgerechnet."
        )
    );

    println!("\n## {}\n", t("Ceilings of the concession fee", "Höchstbeträge der Konzessionsabgabe"));
    let explained = t(
        "by inhabitants of the municipality. The fee itself is agreed locally.",
        "nach Einwohnern der Gemeinde. Die Abgabe selbst wird vor Ort vereinbart.",
    );
    println!("{}, {explained}\n", Unit::CentPerKwh);
    let head = t(
        "| | to 25,000 | to 100,000 | to 500,000 | more | Law |",
        "| | bis 25.000 | bis 100.000 | bis 500.000 | mehr | Gesetz |",
    );
    println!("{head}\n|---|--:|--:|--:|--:|---|");
    let by_size: [(&str, ByPopulation); 6] = [
        (t("Electricity, tariff customers", "Strom, Tarifkunden"), ConcessionFee::Electricity),
        (t("Electricity, off-peak (Schwachlast)", "Strom, Schwachlast"), |_| {
            ConcessionFee::ElectricityOffPeak
        }),
        (t("Electricity, special contracts", "Strom, Sondervertragskunden"), |_| {
            ConcessionFee::ElectricitySpecialContract
        }),
        (
            t("Gas, cooking and hot water only", "Gas, nur Kochen und Warmwasser"),
            ConcessionFee::GasCookingAndHotWater,
        ),
        (t("Gas, other tariff customers", "Gas, sonstige Tarifkunden"), ConcessionFee::Gas),
        (t("Gas, special contracts", "Gas, Sondervertragskunden"), |_| ConcessionFee::GasSpecialContract),
    ];
    for (name, fee) in by_size {
        let caps = [10_000, 50_000, 200_000, 1_000_000]
            .map(|inhabitants| concession_fee_cap(fee(Municipality::with_population(inhabitants))));
        println!("| {name} | {} | {} |", caps.map(|cap| linked(&cap)).join(" | "), caps[0].law);
    }
}
