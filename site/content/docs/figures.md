+++
title = "All figures"
description = "Every German energy levy and tax up to 2027 on one page: Stromsteuer since 2003, Energiesteuer, levies, CO₂ prices, emission factors, concession fee, with sources."
weight = 20
updated = 2026-12-24

[extra]
search_title = "German energy levies and taxes up to 2027: all figures with sources"
dataset = true
covers = "2003/2027"
+++

{#- RATES.md without its title: `just rates-write` copies it to includes/. -#}
{{ load_data(path="includes/rates.md", format="plain") | replace(from="# All figures\n", to="") }}

## In code

Each row is one function: [`levies`](https://docs.rs/abgaben/latest/abgaben/fn.levies.html),
[`electricity_tax`](https://docs.rs/abgaben/latest/abgaben/fn.electricity_tax.html),
[`energy_tax`](https://docs.rs/abgaben/latest/abgaben/fn.energy_tax.html),
[`carbon_price`](https://docs.rs/abgaben/latest/abgaben/fn.carbon_price.html),
[`carbon_price_for_cost_sharing`](https://docs.rs/abgaben/latest/abgaben/fn.carbon_price_for_cost_sharing.html),
[`carbon_price_for_network_heat`](https://docs.rs/abgaben/latest/abgaben/fn.carbon_price_for_network_heat.html),
[`emission_factor`](https://docs.rs/abgaben/latest/abgaben/fn.emission_factor.html) and
[`concession_fee_cap`](https://docs.rs/abgaben/latest/abgaben/fn.concession_fee_cap.html). This page is written
by the library itself (`examples/rates.rs`), and CI fails if it no longer matches.
