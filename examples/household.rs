//! What the state and the grid levies add to a household's kilowatt-hour: `cargo run --example household -- 2027`

use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Municipality, concession_fee_cap, electricity_tax,
    levies,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let year = std::env::args().nth(1).map_or(Ok(2026), |y| y.parse())?;
    let town = Municipality::with_population(80_000);

    let mut rates = vec![electricity_tax(year, ElectricityUse::Ordinary)?];
    rates.extend(levies(year, ConsumerGroup::A)?);
    rates.push(concession_fee_cap(ConcessionFee::Electricity(town)));

    for rate in &rates {
        println!("{:<36}{:>7} {}  {}", rate.name, rate.value, rate.unit, rate.law);
        println!("  {}", rate.source.url);
        if let Some(reservation) = rate.reservation {
            println!("  may change: {reservation}");
        }
    }
    let sum: Decimal = rates.iter().map(|rate| rate.value).sum();
    println!("{:<36}{sum:>7} ct/kWh  net, {year}", "Sum");
    Ok(())
}
