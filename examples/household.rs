//! What the state and the grid levies add to a household's kilowatt-hour: `cargo run --example household -- 2026`

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Municipality, chp_levy, concession_fee_cap,
    electricity_tax, grid_use_surcharge, offshore_levy,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let year = std::env::args().nth(1).map_or(Ok(2026), |y| y.parse())?;
    let town = Municipality::with_population(80_000);
    let rows = [
        ("Electricity tax", electricity_tax(year, ElectricityUse::Ordinary)?),
        ("CHP levy", chp_levy(year)?),
        ("Offshore grid levy", offshore_levy(year)?),
        ("Surcharge for special grid use", grid_use_surcharge(year, ConsumerGroup::A)?),
        ("Concession fee, at most", concession_fee_cap(ConcessionFee::Electricity(town))),
    ];
    for (name, rate) in &rows {
        println!("{name:<32}{:>7} {}  {}", rate.value, rate.unit, rate.law);
        if let Some(reservation) = rate.reservation {
            println!("  may change: {reservation}");
        }
    }
    let sum: Decimal = rows.iter().map(|(_, r)| r.value).sum();
    println!("{:<32}{sum:>7} ct/kWh  net, {year}", "Sum");
    Ok(())
}
