+++
title = "Erste Schritte"
description = "abgaben einbinden und Stromsteuer, Umlagen, die Kilowattstunde eines Haushalts und die CO₂-Kosten des Heizens lesen, jeweils mit Gesetz und Quelle."
slug = "erste-schritte"
weight = 10
updated = 2026-12-25

[extra]
search_title = "Erste Schritte: Steuern und Umlagen auf Energie in Rust"
+++

## Einbinden {#install}

```sh
cargo add abgaben
cargo add rust_decimal_macros   # für dec!(…)
```

abgaben braucht Rust 1.85 oder neuer, läuft ohne `std` und allokiert nichts. Die einzige Abhängigkeit,
`rust_decimal`, steht als `abgaben::Decimal` bereit. Für JSON gibt es das Feature `serde`:

```sh
cargo add abgaben --features serde
```

## Ein Wert {#one-figure}

Jede Funktion nimmt das Kalenderjahr und liefert einen [`Rate`](@/docs/answers-and-errors.de.md): den Wert mit
amtlichem Namen, Einheit, Gesetz und Quelle.

```rust
use abgaben::{ElectricityUse, Error, electricity_tax};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let tax = electricity_tax(2026, ElectricityUse::Ordinary)?;
    assert_eq!(tax.value, dec!(2.05));
    assert_eq!(tax.to_string(), "2.05 ct/kWh");
    assert_eq!(format!("{tax:#}"), "Stromsteuer: 2.05 ct/kWh (§ 3 StromStG)");
    assert_eq!(tax.source.url, "https://www.gesetze-im-internet.de/stromstg/__3.html");
    Ok(())
}
```

`{}` zeigt Wert und Einheit, `{:#}` zusätzlich Name und Gesetz. Jeder Wert ist ohne Umsatzsteuer.

## Die Kilowattstunde eines Haushalts {#household}

Was Staat und Umlagen auf eine Kilowattstunde Strom aufschlagen: die Steuer, die drei Umlagen der
[Letztverbrauchergruppe A′](@/docs/electricity.de.md#consumer-groups) und der Höchstbetrag der
[Konzessionsabgabe](@/docs/concession-fee.de.md) in einer Stadt mit 80.000 Einwohnern.

```rust
use abgaben::{
    ConcessionFee, ConsumerGroup, Decimal, ElectricityUse, Error, Municipality, concession_fee_cap,
    electricity_tax, levies,
};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let town = Municipality::with_population(80_000);
    let mut rates = vec![electricity_tax(2027, ElectricityUse::Ordinary)?];
    rates.extend(levies(2027, ConsumerGroup::A)?);
    rates.push(concession_fee_cap(ConcessionFee::Electricity(town)));

    for rate in &rates {
        println!("{rate:#}");
        if let Some(why) = rate.reservation {
            println!("  unter Vorbehalt: {why}");
        }
    }
    let sum: Decimal = rates.iter().map(|rate| rate.value).sum();
    assert_eq!(sum, dec!(5.311)); // ct/kWh, netto
    Ok(())
}
```

## Die CO₂-Kosten des Heizens {#carbon-cost}

Der CO₂-Preis gilt je Tonne, eine Rechnung je Kilowattstunde, Liter oder Kilogramm. `carbon_cost` rechnet mit den
Standardwerten der Verordnung um, je *abgerechneter* Einheit und zu dem Preis, den Sie nennen: den eigenen Kosten eines
Lieferanten oder dem [Preis zwischen Vermieter und Mieter](@/docs/co2.de.md#landlord-and-tenant).

```rust
use abgaben::{Error, Fuel, carbon_cost, carbon_price_for_cost_sharing, energy_tax};
use rust_decimal_macros::dec;

fn main() -> Result<(), Error> {
    let price = carbon_price_for_cost_sharing(2026)?.value; // 60 EUR/t
    let gas = carbon_cost(2026, Fuel::NaturalGas, price)?;
    assert_eq!(gas.to_string(), "1.08836784 ct/kWh");

    let oil = carbon_cost(2026, Fuel::HeatingOil, dec!(65))?;
    assert_eq!(oil.to_string(), "17.395846 ct/l");

    let tax = energy_tax(2026, Fuel::HeatingOil)?;
    assert_eq!(tax.to_string(), "6.135 ct/l");
    Ok(())
}
```

Das Ergebnis ist exakt; ein Produkt, das gerundet werden müsste, ist ein
[Fehler](@/docs/answers-and-errors.de.md#errors).

## Wenn ein Jahr fehlt {#missing-year}

Ein Jahr, das noch nicht veröffentlicht ist, ist ein Fehler, nie der Wert vom Vorjahr:

{{ load_data(path="includes/snippet-error.md", format="plain") }}

Aktualisieren Sie die Bibliothek oder weichen Sie bewusst aus. Nennt das Gesetz einen Tag für die Veröffentlichung,
steht er im Fehler unter [`due`](@/docs/answers-and-errors.de.md#errors).

## Fest beim Kompilieren {#const}

Jede Abfrage ist eine `const fn`. Ein Programm, das ein bekanntes Jahr braucht, kann den Wert beim Kompilieren
festlegen: Zur Laufzeit kostet er nichts, und ein Jahr, das nicht enthalten ist, bricht den Build ab.

```rust
use abgaben::{ConsumerGroup, Rate, levies};

const LEVIES: [Rate; 3] = match levies(2027, ConsumerGroup::A) {
    Ok(levies) => levies,
    Err(_) => panic!("keine Umlagen für dieses Jahr"),
};
assert_eq!(LEVIES[0].to_string(), "0.451 ct/kWh");
```
