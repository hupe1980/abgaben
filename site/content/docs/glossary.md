+++
title = "Glossary"
description = "German energy tax and levy terms in plain English: Stromsteuer, Umlage, Konzessionsabgabe, BEHG, Brennwert, CO2KostAufG, each with its abgaben function."
weight = 90
updated = 2026-12-24

[extra]
search_title = "Glossary of German energy taxes and levies"

[[extra.terms]]
term = "Abgaben"
en = "charges"
text = "The collective term for taxes, levies and fees the state or the grid adds to the price of energy. The name of this library."

[[extra.terms]]
term = "Aufschlag für besondere Netznutzung"
en = "surcharge for special grid use"
text = "The levy that pays for discounted grid fees of some large consumers under § 19 Abs. 2 StromNEV, and since 2025 for the relief of regions with much renewable generation. Called § 19 StromNEV-Umlage until 2024. Depends on the consumer group. `grid_use_surcharge`."

[[extra.terms]]
term = "BEHG"
en = "Fuel Emissions Trading Act"
text = "Brennstoffemissionshandelsgesetz: the national emissions trading system for heating and motor fuels, since 2021. Sets the CO₂ price in § 10. `carbon_price`."

[[extra.terms]]
term = "BEHV"
en = "Fuel Emissions Trading Ordinance"
text = "The ordinance under the BEHG. § 14 sets the price after the auctions (Überschussmengenpreis), § 15 the price of a later purchase (Nachkaufmengenpreis)."

[[extra.terms]]
term = "Brennwert"
en = "gross calorific value"
text = "The energy of a fuel including the heat in its water vapour. Natural gas is billed by it, in kilowatt-hours. About 10 % more than the Heizwert."

[[extra.terms]]
term = "CO2KostAufG"
en = "Carbon Dioxide Cost Allocation Act"
text = "Kohlendioxidkostenaufteilungsgesetz: splits the CO₂ cost of heating a rented home between landlord and tenant. § 4 sets the price it is computed with, § 3 Abs. 4 the one for district heating. `carbon_price_for_cost_sharing`, `carbon_price_for_network_heat`."

[[extra.terms]]
term = "DEHSt"
en = "German Emissions Trading Authority"
text = "Deutsche Emissionshandelsstelle im Umweltbundesamt: runs the national emissions trading system and publishes the auction results and the prices of the CO2KostAufG."

[[extra.terms]]
term = "EBeV"
en = "Emissions Reporting Ordinance"
text = "Emissionsberichterstattungsverordnung: holds the standard calorific values and emission factors of each fuel. EBeV 2022 for 2021 and 2022, EBeV 2030 from 2023. `emission_factor`."

[[extra.terms]]
term = "EnFG"
en = "Energy Financing Act"
text = "Energiefinanzierungsgesetz: since 2023 the common rules for the levies on electricity, their publication by 25 October (§ 11) and their privileges."

[[extra.terms]]
term = "Energiesteuer"
en = "energy tax"
text = "The tax on fuels under the Energiesteuergesetz (EnergieStG). For heating: 5.50 EUR/MWh on natural gas, 61.35 EUR per 1,000 l on heating oil, 60.60 EUR per 1,000 kg on liquid gas. `energy_tax`."

[[extra.terms]]
term = "EU-ETS 1"
en = "European emissions trading system"
text = "The European trading system for power plants and industry, large heating plants included. Its German auctions set the CO₂ price for the heat such plants feed into a network."

[[extra.terms]]
term = "Fernwärme"
en = "district heating"
text = "Heat from a network (Wärmenetz). For the part from EU-ETS 1 plants landlord and tenant share by a CO₂ price of its own, by the year of the bill. `carbon_price_for_network_heat`."

[[extra.terms]]
term = "Heizwert"
en = "net calorific value"
text = "The energy of a fuel without the heat in its water vapour. Emission factors refer to it."

[[extra.terms]]
term = "KAV"
en = "Concession Fee Ordinance"
text = "Konzessionsabgabenverordnung: caps the concession fee in § 2."

[[extra.terms]]
term = "Konzessionsabgabe"
en = "concession fee"
text = "What the grid operator pays a municipality for using its roads, passed on in the grid charges. Capped by the KAV, agreed locally. `concession_fee_cap`."

[[extra.terms]]
term = "KWKG-Umlage"
en = "CHP levy"
text = "The levy that pays for combined heat and power under the Kraft-Wärme-Kopplungsgesetz (§ 26 KWKG). `chp_levy`."

[[extra.terms]]
term = "Nachkaufmengenpreis"
en = "later-purchase price"
text = "The price of certificates bought until 31 August of the next year, for up to 10 % of those held (§ 15 BEHV): 70 EUR for 2026, 73 EUR for 2027."

[[extra.terms]]
term = "Offshore-Netzumlage"
en = "offshore grid levy"
text = "The levy that pays for connecting offshore wind farms (§ 17f EnWG). `offshore_levy`."

[[extra.terms]]
term = "Sondervertragskunde"
en = "special-contract customer"
text = "A customer outside the standard tariff. On low voltage: more than 30 kW measured in at least two months and more than 30,000 kWh in the year (§ 2 Abs. 7 KAV)."

[[extra.terms]]
term = "Stromsteuer"
en = "electricity tax"
text = "The tax on electricity under the Stromsteuergesetz: 20.50 EUR/MWh since 2003 (§ 3 StromStG), reduced for rail and shore power (§ 9); in 2027 1 EUR/MWh for all but shore power (§ 16). `electricity_tax`."

[[extra.terms]]
term = "Überschussmengenpreis"
en = "post-auction price"
text = "The price of certificates sold after the auctions of a year (§ 14 BEHV): 68 EUR for 2026, 71 EUR for 2027."

[[extra.terms]]
term = "Übertragungsnetzbetreiber"
en = "transmission system operators"
text = "50Hertz, Amprion, TenneT and TransnetBW. They set and publish the levies on electricity on netztransparenz.de."

[[extra.terms]]
term = "Umlage"
en = "levy"
text = "A charge that spreads a cost over every kilowatt-hour consumed. `levies` returns the three on electricity."
+++

The German terms on a bill or in the law, with the abgaben function that returns each figure.
