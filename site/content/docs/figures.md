+++
title = "All figures"
description = "Every German energy levy and tax 2021–2027 on one page: Stromsteuer, Energiesteuer, levies, CO₂ price, emission factors, concession fee. Each linked to its source."
weight = 20
updated = 2026-12-20

[extra]
search_title = "German energy levies and taxes 2021–2027: all figures with sources"
dataset = true
covers = "2021/2027"
+++

{#- RATES.md without its title: `just rates-write` copies it to includes/. -#}
{{ load_data(path="includes/rates.md", format="plain") | replace(from="# All figures\n", to="") }}

## In code

Each row is one function: [`levies`](https://docs.rs/abgaben/latest/abgaben/fn.levies.html),
[`electricity_tax`](https://docs.rs/abgaben/latest/abgaben/fn.electricity_tax.html),
[`energy_tax`](https://docs.rs/abgaben/latest/abgaben/fn.energy_tax.html),
[`carbon_price`](https://docs.rs/abgaben/latest/abgaben/fn.carbon_price.html),
[`carbon_price_for_cost_sharing`](https://docs.rs/abgaben/latest/abgaben/fn.carbon_price_for_cost_sharing.html),
[`emission_factor`](https://docs.rs/abgaben/latest/abgaben/fn.emission_factor.html) and
[`concession_fee_cap`](https://docs.rs/abgaben/latest/abgaben/fn.concession_fee_cap.html). This page is written
by the library itself (`examples/rates.rs`), and CI fails if it no longer matches.
