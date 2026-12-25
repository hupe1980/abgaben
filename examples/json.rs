//! Writes every figure of the library as JSON: `cargo run --example json --features serde > site/static/figures.json`

use abgaben::*;
use serde_json::{Value, json};

/// The figure with the function that returns it and the arguments it was asked with, on one line.
fn line(figure: &str, arguments: Value, rate: Rate) -> String {
    let mut line = json!({ "figure": figure });
    for part in [arguments, json!(rate)] {
        let Value::Object(fields) = part else { unreachable!("arguments and rates are objects") };
        line.as_object_mut().expect("an object").extend(fields);
    }
    line.to_string()
}

fn main() -> Result<(), Error> {
    let mut lines = Vec::new();
    let mut add = |figure, arguments, rate| lines.push(line(figure, arguments, rate));

    for year in LEVY_YEARS {
        add("chp_levy", json!({ "year": year }), chp_levy(year)?);
        add("offshore_levy", json!({ "year": year }), offshore_levy(year)?);
        for group in [ConsumerGroup::A, ConsumerGroup::B, ConsumerGroup::C, ConsumerGroup::Storage] {
            let rate = grid_use_surcharge(year, group)?;
            add("grid_use_surcharge", json!({ "year": year, "group": group }), rate);
        }
    }
    for usage in [ElectricityUse::Ordinary, ElectricityUse::RailOrTrolleybus, ElectricityUse::ShorePower] {
        for year in usage.years() {
            add("electricity_tax", json!({ "year": year, "use": usage }), electricity_tax(year, usage)?);
        }
    }
    for fuel in [Fuel::NaturalGas, Fuel::HeatingOil, Fuel::LiquidGas] {
        for year in ENERGY_TAX_YEARS {
            add("energy_tax", json!({ "year": year, "fuel": fuel }), energy_tax(year, fuel)?);
        }
        for year in EMISSION_FACTOR_YEARS {
            add("emission_factor", json!({ "year": year, "fuel": fuel }), emission_factor(year, fuel)?);
        }
    }
    for year in CARBON_PRICE_YEARS {
        let stages = match carbon_price(year)? {
            CarbonPrice::Fixed(rate) => vec![("fixed", Some(rate))],
            CarbonPrice::Auction { min, max, result, sale, later, .. } => vec![
                ("min", Some(min)),
                ("max", Some(max)),
                ("result", result),
                ("sale", Some(sale)),
                ("later", Some(later)),
            ],
            _ => unreachable!("every kind of year is above"),
        };
        for (stage, rate) in stages {
            if let Some(rate) = rate {
                add("carbon_price", json!({ "year": year, "stage": stage }), rate);
            }
        }
    }
    for year in COST_SHARING_YEARS {
        add("carbon_price_for_cost_sharing", json!({ "year": year }), carbon_price_for_cost_sharing(year)?);
    }
    for year in NETWORK_HEAT_YEARS {
        add("carbon_price_for_network_heat", json!({ "year": year }), carbon_price_for_network_heat(year)?);
    }
    use {ConcessionFee as F, Municipality as M};
    let mut fees = vec![F::ElectricityOffPeak, F::ElectricitySpecialContract, F::GasSpecialContract];
    for size in [M::UpTo25k, M::UpTo100k, M::UpTo500k, M::Over500k] {
        fees.extend([F::Electricity(size), F::GasCookingAndHotWater(size), F::Gas(size)]);
    }
    for fee in fees {
        add("concession_fee_cap", json!({ "fee": fee }), concession_fee_cap(fee));
    }
    println!("[\n{}\n]", lines.join(",\n"));
    Ok(())
}
