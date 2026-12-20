+++
title = "Verification"
description = "How abgaben's figures are read from the publication, typed twice, checked weekly against the official pages, and when new figures are published."
weight = 80
updated = 2026-12-20

[extra]
search_title = "How abgaben verifies German energy levies and taxes"
+++

A figure on a bill must be the published one. abgaben makes that checkable four ways.

## Read from the publication {#publication}

Every figure comes from the law on [gesetze-im-internet.de](https://www.gesetze-im-internet.de), the
transmission system operators' page on [netztransparenz.de](https://www.netztransparenz.de), or the
[Deutsche Emissionshandelsstelle](https://www.dehst.de); a law passed but not yet promulgated, from the
[Bundesrat](https://www.bundesrat.de)'s Drucksache. Never from another table: trade press and price
comparison sites may confirm a figure, never supply it. Each `Rate` names its page and the day it was read.

## Typed twice {#tests}

The tables in the library and the tests hold every figure separately, each typed from the publication. A typo
has to happen twice, the same way, to go unnoticed. Further tests check that every figure has a name, a law, an
`https` source and a reading date, that only the figures ahead of their publication carry a reservation, and
that a CO₂ cost is exact or an error.

## Read again every week {#sources}

A script, `tools/check_sources.py`, opens all 30 official pages every Monday and looks for each figure in the
text, in the page's own wording: `Höhe von 0,451 ct/kWh`, `20,50 Euro für eine Megawattstunde`. It fails if a
page shows something else, cannot be read, or shows a reservation again. It also fails if a page the
[figures](@/docs/figures.md) link to is not watched, or not served over `https`.

## When new figures are published {#calendar}

| Figure | Published by | When |
|---|---|---|
| KWKG-Umlage, Offshore-Netzumlage, Aufschlag für besondere Netznutzung | the transmission system operators | by 25 October of the year before (§ 12 EnFG) |
| CO₂ price for sharing costs (CO2KostAufG) | the Umweltbundesamt | ten working days before the year begins |
| Result of the year's CO₂ auctions | the Deutsche Emissionshandelsstelle | after the last auction, in autumn |
| Stromsteuer, Energiesteuer, BEHG prices, KAV ceilings | the legislator | when the law changes |

The source check knows these dates and fails the day after one has passed without the figure in the
library, so a publication is never missed quietly. From 2028 most fuels move to the European emissions
trading system (EU ETS 2), so the national CO₂ figures end with 2027.

## Exact {#exact}

No figure is a float. Decimals hold the published digits, and no answer is rounded: a CO₂ cost that would need
rounding is an error. CI rejects any `f32` or `f64` in the library.

## Security {#security}

abgaben does no I/O, has no `unsafe` code and one dependency, `rust_decimal`, checked by `cargo deny` for
advisories and licences. A panic on any input is a bug. Report vulnerabilities privately through
[GitHub security advisories](https://github.com/hupe1980/abgaben/security/advisories/new); report a wrong or
outdated figure as a [public issue](https://github.com/hupe1980/abgaben/issues) with a link to the publication.
