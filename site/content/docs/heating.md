+++
title = "Heating: energy tax and CO₂"
description = "Energiesteuer and CO₂ per billed kWh of natural gas, litre of heating oil and kg of liquid gas (EBeV), the Brennwert trap, and the CO₂ cost at any price."
weight = 40
updated = 2026-12-24

[extra]
search_title = "Energiesteuer and CO₂ per kWh of gas and litre of oil"
+++

Three fuels heat most German buildings that do not run on electricity or district heating. For each, abgaben
holds the energy tax and the CO₂ that one billed unit counts for. `Fuel` names them:

| In code | Billed per | Energy tax | CO₂ from 2023 |
|---|---|--:|--:|
| `NaturalGas` (Erdgas) | kWh of gross calorific value | 0.55 ct/kWh | 0.18139464 kg/kWh |
| `HeatingOil` (Heizöl EL) | litre | 6.135 ct/l | 2.676284 kg/l |
| `LiquidGas` (Flüssiggas) | kilogram | 6.06 ct/kg | 3.013 kg/kg |

District heating has no standard factor, but a [CO₂ price of its own](@/docs/co2.md#network-heat).

## Energy tax {#energy-tax}

The Energiesteuergesetz (EnergieStG) taxes fuels for heating at rates far below those for motor fuels, in
§ 2 Abs. 3 Satz 1:

- natural gas: 5.50 EUR per megawatt-hour (Nr. 4),
- light heating oil with at most 50 mg/kg sulphur: 61.35 EUR per 1,000 litres (Nr. 1 b),
- liquid gas: 60.60 EUR per 1,000 kilograms (Nr. 5).

```rust
use abgaben::{Fuel, energy_tax};

let gas = energy_tax(2027, Fuel::NaturalGas).unwrap();
assert_eq!(gas.to_string(), "0.55 ct/kWh");
assert_eq!(gas.law, "§ 2 Abs. 3 Satz 1 Nr. 4 EnergieStG");
```

These are the rates for heating. Rates for motor fuels, and relief for companies (§§ 51 ff. EnergieStG), are
not held.

## CO₂ per billed unit {#emission-factor}

The national emissions trading system (BEHG) counts the CO₂ of a fuel by the standard values of the
Emissionsberichterstattungsverordnung: the EBeV 2022 for 2021 and 2022, the EBeV 2030 from 2023. Each value is a
calorific value times an emission factor:

| Fuel | EBeV 2022 (2021, 2022) | EBeV 2030 (from 2023) |
|---|---|---|
| Natural gas | 3.2508 GJ/MWh × 0.056 t/GJ = **0.1820448 kg/kWh** | 3.2508 × 0.0558 = **0.18139464 kg/kWh** |
| Heating oil | 0.845 t/1,000 l × 42.8 GJ/t × 0.074 t/GJ = **2.676284 kg/l** | the same |
| Liquid gas | 45.7 GJ/t × 0.0663 t/GJ = **3.02991 kg/kg** | 46.0 × 0.0655 = **3.013 kg/kg** |

`emission_factor(year, fuel)` returns these, with the row of the ordinance as the law.

### The gross calorific value trap {#brennwert}

Gas is billed by its gross calorific value (Brennwert), the energy including the heat in the water vapour. The
emission factor refers to the net calorific value (Heizwert), which is about 10 % less. The ordinance converts
with 3.2508 GJ per megawatt-hour of gross calorific value, which is 3.6 × 0.903. Converting with 3.6, as for any
megawatt-hour, overstates the CO₂ of a billed kilowatt-hour by about 11 %. abgaben's factor for gas is already per
billed kilowatt-hour.

## CO₂ cost {#carbon-cost}

`carbon_cost(year, fuel, eur_per_tonne)` multiplies the factor by a certificate price and returns cents per
billed unit:

```rust
use abgaben::{Fuel, carbon_cost};
use rust_decimal_macros::dec;

let gas = carbon_cost(2027, Fuel::NaturalGas, dec!(65)).unwrap();
assert_eq!(gas.to_string(), "1.17906516 ct/kWh");
let liquid = carbon_cost(2027, Fuel::LiquidGas, dec!(65)).unwrap();
assert_eq!(liquid.to_string(), "19.5845 ct/kg");
```

Which price to use is your decision, and the [CO₂ price](@/docs/co2.md) page explains the choices: what a
supplier paid, or the price landlords and tenants share by. The result is exact. A negative price, or one with
so many decimal places that the exact product does not fit a decimal, is `Error::InvalidPrice`.

The value added tax is charged on the CO₂ cost as on the rest of the bill, and is not included.
