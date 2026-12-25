+++
title = "abgaben"
template = "index.html"

[extra.text]
eyebrow = "Rust crate and JSON · German energy law · MIT or Apache-2.0"
headline = "German energy levies and taxes by year,"
accent = "each with its law and source"
lede = "Stromsteuer, Energiesteuer, the levies on electricity, the ceilings of the Konzessionsabgabe and the CO₂ price under the BEHG, by calendar year up to 2027. For programs that quote, compare or bill energy."
start = "Get started"
figures = "All figures"
kwh_title = "One kilowatt-hour, 2027."
kwh_caption = "What the state and the grid levies add to a household's electricity in a town of 80,000, net."
kwh_sum = "Together"
kwh_legend = "The concession fee at its ceiling."
stats = "At a glance"
explain_title = "Every figure explains itself"
explain = "Name, figure, unit and law in one line; the source and the reading date one field away."
error_title = "A missing year is an error"
error = "Never last year's figure. The error names the years held and when the next one comes."
why = "Built for figures that end up on a bill"
faq = "Questions"

# The hero figure: what the state and the grid levies add to a household's kilowatt-hour.
# tests/site.rs checks every figure here against the library.
[extra.kwh]
year = 2027
sum = "5.311"

[[extra.kwh.parts]]
name = "Stromsteuer"
law = "§ 16 Abs. 2 StromStG"
value = "0.1"

[[extra.kwh.parts]]
name = "KWKG-Umlage"
law = "§ 26 KWKG"
value = "0.451"

[[extra.kwh.parts]]
name = "Offshore-Netzumlage"
law = "§ 17f EnWG"
value = "1.143"

[[extra.kwh.parts]]
name = "Aufschlag für besondere Netznutzung"
law = "§ 19 Abs. 2 StromNEV"
value = "2.027"

[[extra.kwh.parts]]
name = "Konzessionsabgabe, Höchstbetrag"
law = "§ 2 Abs. 2 Nr. 1 b KAV"
value = "1.59"

[[extra.stats]]
value = "25"
label = "years of Stromsteuer, 2003 to 2027"

[[extra.stats]]
value = "38"
label = "official pages watched for changes"

[[extra.stats]]
value = "0"
label = "floats, guesses or silent roundings"

[[extra.stats]]
value = "1"
label = "dependency, no_std, no allocation"

[[extra.cards]]
title = "Read from the publication"
text = "Every figure comes from the law or the operators' page, never from another table. The tests hold each one a second time, typed from the source."

[[extra.cards]]
title = "Watched for changes"
text = "A script reads the official pages again. It fails if a figure changes, a law is amended, or next year's figures appear."

[[extra.cards]]
title = "Exact"
text = "Decimals, never floats. A CO₂ cost that would have to be rounded is an error, not a number with its last digits missing."

[[extra.cards]]
title = "Fixed at build time"
text = "Every lookup is a `const fn`: no cost at run time, and a year without a figure stops the build."

[[extra.cards]]
title = "The traps defused"
text = "CO₂ per *billed* kilowatt-hour of gas; every stage of the CO₂ sale, not one price; the official name the levy had in that year."

[[extra.cards]]
title = "Anywhere"
text = "`no_std`, no allocation, no I/O, one dependency: from a billing server to a heat-pump controller. Any other language reads `figures.json`."

[[extra.faq]]
q = "What is the Stromsteuer in 2027?"
a = "0.1 ct/kWh (1 EUR per MWh, the EU minimum), net, for households and businesses alike, and for 2027 only (§ 16 StromStG, BGBl. 2026 I Nr. 393). Rail and trolley buses pay the same; shore power stays at 0.05 ct/kWh. In 2026 the rate is 2.05 ct/kWh (§ 3 StromStG). abgaben: electricity_tax(2027, ElectricityUse::Ordinary)."

[[extra.faq]]
q = "Since when is the Stromsteuer 2.05 ct/kWh?"
a = "Since 1 January 2003: § 3 StromStG has read 20.50 EUR per megawatt-hour from then until the end of 2026 (BGBl. I 2002 S. 4602). The reduced rate for rail and trolley buses has been 1.142 ct/kWh since 2004, the one for shore power 0.05 ct/kWh since 23 July 2011. abgaben answers every year from 2003: electricity_tax(2019, ElectricityUse::Ordinary)."

[[extra.faq]]
q = "How is a bill spanning 2026 and 2027 taxed?"
a = "Each part at its year's rate: 2.05 ct/kWh for 2026, 0.1 ct/kWh for 2027. The bill shows both rates in ct/kWh; without a meter reading on 1 January the consumption is split by time, weighted by season (§ 118 Abs. 55 EnWG)."

[[extra.faq]]
q = "How high are the levies on electricity in 2027?"
a = "For a household (consumer group A′): KWKG-Umlage 0.451 ct/kWh, Offshore-Netzumlage 1.143 ct/kWh and Aufschlag für besondere Netznutzung 2.027 ct/kWh (until 2024 the § 19 StromNEV-Umlage), 3.621 ct/kWh together, net. abgaben returns all three with levies(2027, ConsumerGroup::A)."

[[extra.faq]]
q = "What does a tonne of CO₂ cost under the BEHG in 2026 and 2027?"
a = "Certificates are auctioned within a corridor of 55 to 65 EUR per tonne (§ 10 Abs. 2 BEHG). Every auction of 2026 ended at 65 EUR. Afterwards they are sold at 68 EUR (2026) or 71 EUR (2027) under § 14 BEHV, and later, until 31 August of the next year and for up to 10 %, at 70 or 73 EUR under § 15 BEHV. What a supplier passes on depends on what it bought when. abgaben: carbon_price(year), and certificate(price) for the stage and provision of a stated price."

[[extra.faq]]
q = "Which CO₂ price do landlord and tenant share by?"
a = "The price in § 4 CO2KostAufG: the fixed price up to 2025, 60 EUR for 2026 (the middle of the corridor), and from 2027 the average of the auctions from July to November of the year before, which the Umweltbundesamt publishes: 65 EUR for 2027. It goes by the year of delivery. abgaben: carbon_price_for_cost_sharing(year)."

[[extra.faq]]
q = "Which CO₂ price applies to district heating in 2027?"
a = "For heat from plants in the European emissions trading system (EU ETS 1): 80.63 EUR per tonne on bills issued in 2027, the average of the German auctions of 2026 (§ 3 Abs. 4 Nr. 4 b CO2KostAufG). It goes by the year of the bill, not of delivery. The rest of the network's heat takes the price of § 4 CO2KostAufG: 65 EUR for 2027. abgaben: carbon_price_for_network_heat(billing_year)."

[[extra.faq]]
q = "How much CO₂ is in a kilowatt-hour of natural gas?"
a = "0.18139464 kg per billed kilowatt-hour from 2023 (EBeV 2030: 3.2508 GJ per MWh of gross calorific value × 0.0558 t CO₂ per GJ). Converting with 3.6 GJ per MWh instead overstates it by about 11 %, because gas is billed by gross calorific value and the factor refers to the net one. A litre of heating oil counts for 2.676284 kg."

[[extra.faq]]
q = "When are next year's levies published?"
a = "The transmission system operators publish the KWKG-Umlage, the Offshore-Netzumlage and the Aufschlag für besondere Netznutzung by 25 October of the year before (§ 11 EnFG). Until then abgaben returns an error that says so, never last year's figure."

[[extra.faq]]
q = "Is there a JSON file or API with German energy levies and taxes?"
a = "Yes: https://hupe1980.github.io/abgaben/figures.json holds every figure of abgaben, one object per figure and year, with official name, value, unit, law, source link and reading date. It is free to use, needs no key and is written by the library itself."

[[extra.faq]]
q = "Does abgaben include value added tax, exemptions or grid fees?"
a = "No. Every figure is net of value added tax. Exemptions and refunds, the concession fee a municipality has actually agreed, grid fees and the bill itself are left to you. abgaben is not tax or legal advice: the law and the publication decide."
+++
