+++
title = "Verification"
description = "How the figures are read from the publication, typed twice, compared with the official pages and watched for amendments, and when new ones are published."
weight = 80
updated = 2026-12-25

[extra]
search_title = "How abgaben verifies German energy levies and taxes"
+++

Every figure is read from the publication, typed twice and compared with the official page before each release.

## Read from the publication {#publication}

Every figure comes from the law on [gesetze-im-internet.de](https://www.gesetze-im-internet.de), the
[Federal Law Gazette](https://www.recht.bund.de), the transmission system operators' page on
[netztransparenz.de](https://www.netztransparenz.de), or the
[Deutsche Emissionshandelsstelle](https://www.dehst.de). Never from another table: trade press and price
comparison sites may confirm a figure, never supply it. Each `Rate` names its page and the day it was read.

## Typed twice {#tests}

The tables in the library and the tests hold every figure separately, each typed from the publication. A typo
has to happen twice, the same way, to go unnoticed.

## Read again {#sources}

A script, `tools/check_sources.py`, opens the 38 official pages and looks for each figure in the page's own wording:
`Höhe von 0,451 ct/kWh`, `20,50 Euro für eine Megawattstunde`. It fails if

- a page shows something else or cannot be read,
- a law was amended since it was read, even if the paragraph with the figure reads as before,
- the operators or the Umweltbundesamt show a figure for the next year,
- a page the [figures](@/docs/figures.md) link to is not watched, or not served over `https`.

It runs in full before every release. On GitHub it runs every Monday, and daily in late October and December, when new
figures are due; the federal law portal does not answer GitHub's machines, so these runs only warn about its pages.

## When new figures are published {#calendar}

| Figure | Published by | When |
|---|---|---|
| KWKG-Umlage, Offshore-Netzumlage, Aufschlag für besondere Netznutzung | the transmission system operators | by 25 October of the year before (§ 11 EnFG) |
| CO₂ price for sharing costs (CO2KostAufG) | the Umweltbundesamt | ten working days before the year begins |
| CO₂ price for network heat (CO2KostAufG) | the Umweltbundesamt | by 31 March of the year of the bill |
| Result of the year's CO₂ auctions | the Deutsche Emissionshandelsstelle | after the last auction, in autumn |
| Stromsteuer, Energiesteuer, BEHG prices, KAV ceilings | the legislator | when the law changes |

The source check also fails when such a day has passed without the figure in the library. From 2028 most fuels move to
the European emissions trading system (EU ETS 2), so the national CO₂ figures end with 2027.

## Exact {#exact}

No figure is a float. Decimals hold the published digits, and no answer is rounded: a CO₂ cost that would need
rounding is an error. CI rejects any `f32` or `f64` in the library.

## Security {#security}

abgaben does no I/O, has no `unsafe` code and one dependency, `rust_decimal`, checked by `cargo deny` for
advisories and licences. A panic on any input is a bug. Report vulnerabilities privately through
[GitHub security advisories](https://github.com/hupe1980/abgaben/security/advisories/new); report a wrong or
outdated figure as a [public issue](https://github.com/hupe1980/abgaben/issues) with a link to the publication.
