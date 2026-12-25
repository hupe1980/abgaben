+++
title = "Ergebnisse und Fehler"
description = "Was abgaben liefert: Rate mit Name, Wert, Einheit, Gesetz, Quelle und Vorbehalt; die zwei Fehler und der Tag, an dem ein Jahr fällig ist; JSON mit serde."
slug = "ergebnisse-und-fehler"
weight = 70
updated = 2026-12-25

[extra]
search_title = "Rate, Source und Error: die API von abgaben"
+++

## Rate {#rate}

Jeder Wert ist ein `Rate`, ohne Umsatzsteuer:

| Feld | Typ | Beispiel |
|---|---|---|
| `name` | `&'static str` | `"KWKG-Umlage"`, der amtliche Name in dem Jahr |
| `value` | `Decimal` | `0.451`, exakt |
| `unit` | `Unit` | `CentPerKwh`, angezeigt als `ct/kWh` |
| `law` | `&'static str` | `"§ 12 EnFG, § 26 KWKG"` |
| `source` | `Source` | wo und wann gelesen, siehe unten |
| `reservation` | `Option<&'static str>` | warum er sich noch ändern kann, falls er das kann |

`{}` zeigt `0.451 ct/kWh`, `{:#}` zeigt `KWKG-Umlage: 0.451 ct/kWh (§ 12 EnFG, § 26 KWKG)`.

Die Einheiten sind `ct/kWh`, `ct/l`, `ct/kg` für Abgerechnetes, `EUR/t` für CO₂-Preise und `kg/kWh`, `kg/l`, `kg/kg` für
Emissionsfaktoren. Eine Kilowattstunde Erdgas ist eine nach Brennwert, wie abgerechnet.

## Source {#source}

| Feld | Beispiel |
|---|---|
| `title` | `"netztransparenz.de, transmission system operators"` oder das Gesetz mit seiner letzten Änderung |
| `url` | die Seite mit dem Wert, direkt zu öffnen |
| `read` | der Tag des Lesens, ein `Date`, angezeigt als `2026-12-11` |

## Vorbehalt {#reservation}

`reservation` ist `None` bei einem Wert, der veröffentlicht und endgültig ist. Es ist `Some(why)` bei einem, der sich noch
ändern kann: vor der Veröffentlichung berechnet oder aus einem Gesetz, das beschlossen, aber noch nicht im
Bundesgesetzblatt ist.

Entscheiden Sie, was Ihr Programm damit tut: anzeigen, nachfragen oder nicht abrechnen. Ein Test, der anschlägt, sobald
einer auftaucht:

```rust
use abgaben::{ConsumerGroup, levies};

assert!(levies(2027, ConsumerGroup::A).unwrap().iter().all(|levy| levy.reservation.is_none()));
```

## CarbonPrice {#carbon-price}

`carbon_price(year)` liefert einen `CarbonPrice`: `Fixed(rate)` bis 2025, `Auction { min, max, result, sale, later }` für
2026 und 2027. Siehe [CO₂-Preis](@/docs/co2.de.md#auction). `certificate(price)` liefert
[den Verkauf, aus dem ein genannter Preis stammt](@/docs/co2.de.md#certificate).

## Fehler {#errors}

`Error` implementiert `core::error::Error` und `Display`. Die Meldungen sind englisch.

| Variante | Wann | Meldung |
|---|---|---|
| `NoData { what, year, first, last, next, due, .. }` | das Jahr ist nicht enthalten | `no CHP levy for 2028: this version holds 2023 to 2027; the operators publish a year by 25 October of the year before` |
| `InvalidPrice` | `carbon_cost` bekam einen negativen Preis oder einen, dessen exaktes Produkt nicht in eine Dezimalzahl passt | `the price is negative or has too many digits for an exact result` |

Der Hinweis `next` erscheint nur für ein Jahr nach dem letzten enthaltenen. Vor dem ersten gibt es nichts abzuwarten. Nennt
das Gesetz einen Tag für die Veröffentlichung, steht er in `due` als `Date`: die Umlagen bis zum 25. Oktober des Vorjahres
(§ 11 EnFG), der Preis für Wärme aus Netzen bis zum 31. März (§ 4 Abs. 3 CO2KostAufG).

```rust
use abgaben::{ConsumerGroup, Date, Error, levies};

let Err(Error::NoData { due, .. }) = levies(2028, ConsumerGroup::A) else { unreachable!() };
assert_eq!(due, Some(Date { year: 2027, month: 10, day: 25 }));
assert_eq!(due.unwrap().to_string(), "2027-10-25");
```

```rust
use abgaben::{Error, Fuel, carbon_cost};
use rust_decimal_macros::dec;

assert_eq!(carbon_cost(2026, Fuel::NaturalGas, dec!(-1)), Err(Error::InvalidPrice));
assert!(matches!(carbon_cost(2020, Fuel::NaturalGas, dec!(25)), Err(Error::NoData { first: 2021, .. })));
```

## Jahre {#years}

Fragen Sie vor dem Aufruf, oder listen Sie alles auf:

| Wert | Jahre |
|---|---|
| Umlagen | `LEVY_YEARS` |
| Stromsteuer | `ElectricityUse::years()` |
| Energiesteuer | `ENERGY_TAX_YEARS` |
| CO₂-Preis | `CARBON_PRICE_YEARS` |
| CO₂-Preis zur Kostenaufteilung, nach Lieferung | `COST_SHARING_YEARS` |
| CO₂-Preis für Wärme aus Netzen, nach Rechnung | `NETWORK_HEAT_YEARS` |
| Emissionsfaktor, CO₂-Kosten | `EMISSION_FACTOR_YEARS` |

```rust
use abgaben::{COST_SHARING_YEARS, carbon_price_for_cost_sharing};

let prices: Vec<_> = COST_SHARING_YEARS.map(|year| carbon_price_for_cost_sharing(year).unwrap().value).collect();
assert_eq!(prices.len(), 7);
```

## JSON {#json}

Mit dem Feature `serde` lässt sich jedes Ergebnis serialisieren, Dezimalzahlen als Text, damit nichts verloren geht:

```json
{
  "name": "KWKG-Umlage",
  "value": "0.451",
  "unit": "cent_per_kwh",
  "law": "§ 12 EnFG, § 26 KWKG",
  "source": {
    "title": "netztransparenz.de, transmission system operators",
    "url": "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/KWKG/KWKG-Umlage/KWKG-Umlagen-%C3%9Cbersicht/KWKG-Umlage-2027",
    "read": "2026-12-11"
  },
  "reservation": null
}
```

Die Eingaben (`ConsumerGroup`, `ElectricityUse`, `Fuel`, `Municipality`, `ConcessionFee`) lassen sich auch einlesen, in
`snake_case`: `"heating_oil"`, `"rail_or_trolleybus"`. Jeder Wert in dieser Form steht in
[figures.json](@/docs/figures.de.md#json).
