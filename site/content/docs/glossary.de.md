+++
title = "Glossar"
description = "Begriffe rund um Steuern und Umlagen auf Energie, kurz erklärt: Stromsteuer, Umlage, Konzessionsabgabe, BEHG, Brennwert, CO2KostAufG, mit Funktion in abgaben."
slug = "glossar"
weight = 90
updated = 2026-12-25

[extra]
search_title = "Glossar: Steuern und Umlagen auf Energie"

[[extra.terms]]
term = "Abgaben"
en = "charges"
text = "Sammelbegriff für Steuern, Umlagen und Entgelte, die Staat oder Netz auf den Energiepreis aufschlagen. Der Name dieser Bibliothek."

[[extra.terms]]
term = "Aufschlag für besondere Netznutzung"
en = "surcharge for special grid use"
text = "Die Umlage, die verringerte Netzentgelte einiger Großverbraucher nach § 19 Abs. 2 StromNEV bezahlt und seit 2025 die Entlastung von Regionen mit viel erneuerbarer Erzeugung. Hieß bis 2024 § 19 StromNEV-Umlage. Hängt von der Letztverbrauchergruppe ab. `grid_use_surcharge`."

[[extra.terms]]
term = "BEHG"
en = "Fuel Emissions Trading Act"
text = "Brennstoffemissionshandelsgesetz: der nationale Emissionshandel für Brenn- und Kraftstoffe seit 2021. § 10 regelt den CO₂-Preis. `carbon_price`."

[[extra.terms]]
term = "BEHV"
en = "Fuel Emissions Trading Ordinance"
text = "Die Verordnung zum BEHG. § 14 setzt den Preis nach den Versteigerungen fest (Überschussmengenpreis), § 15 den des Nachkaufs (Nachkaufmengenpreis)."

[[extra.terms]]
term = "Brennwert"
en = "gross calorific value"
text = "Die Energie eines Brennstoffs einschließlich der Wärme im Wasserdampf. Danach wird Erdgas in Kilowattstunden abgerechnet. Etwa 10 % mehr als der Heizwert."

[[extra.terms]]
term = "CO2KostAufG"
en = "Carbon Dioxide Cost Allocation Act"
text = "Kohlendioxidkostenaufteilungsgesetz: teilt die CO₂-Kosten des Heizens einer Mietwohnung zwischen Vermieter und Mieter. § 4 nennt den Preis dafür, § 3 Abs. 4 den für Fernwärme. `carbon_price_for_cost_sharing`, `carbon_price_for_network_heat`."

[[extra.terms]]
term = "DEHSt"
en = "German Emissions Trading Authority"
text = "Deutsche Emissionshandelsstelle im Umweltbundesamt: führt den nationalen Emissionshandel und veröffentlicht die Ergebnisse der Versteigerungen und die Preise des CO2KostAufG."

[[extra.terms]]
term = "EBeV"
en = "Emissions Reporting Ordinance"
text = "Emissionsberichterstattungsverordnung: enthält Standardwerte für Heizwert und Emissionsfaktor jedes Brennstoffs. EBeV 2022 für 2021 und 2022, EBeV 2030 ab 2023. `emission_factor`."

[[extra.terms]]
term = "EnFG"
en = "Energy Financing Act"
text = "Energiefinanzierungsgesetz: seit 2023 die gemeinsamen Regeln für die Umlagen auf Strom, ihre Veröffentlichung bis zum 25. Oktober (§ 11) und ihre Privilegien."

[[extra.terms]]
term = "Energiesteuer"
en = "energy tax"
text = "Die Steuer auf Brennstoffe nach dem Energiesteuergesetz (EnergieStG). Zum Heizen: 5,50 EUR/MWh auf Erdgas, 61,35 EUR je 1.000 l Heizöl, 60,60 EUR je 1.000 kg Flüssiggas. `energy_tax`."

[[extra.terms]]
term = "EU-ETS 1"
en = "European emissions trading system"
text = "Der europäische Emissionshandel für Kraftwerke und Industrie, auch für große Heizwerke. Seine deutschen Versteigerungen bestimmen den CO₂-Preis für die Wärme, die solche Anlagen in ein Netz einspeisen."

[[extra.terms]]
term = "Fernwärme"
en = "district heating"
text = "Wärme aus einem Netz (Wärmenetz). Für den Teil aus EU-ETS-1-Anlagen teilen Vermieter und Mieter mit einem eigenen CO₂-Preis, nach dem Jahr der Rechnung. `carbon_price_for_network_heat`."

[[extra.terms]]
term = "Heizwert"
en = "net calorific value"
text = "Die Energie eines Brennstoffs ohne die Wärme im Wasserdampf. Emissionsfaktoren beziehen sich darauf."

[[extra.terms]]
term = "KAV"
en = "Concession Fee Ordinance"
text = "Konzessionsabgabenverordnung: begrenzt in § 2 die Konzessionsabgabe."

[[extra.terms]]
term = "Konzessionsabgabe"
en = "concession fee"
text = "Was der Netzbetreiber der Gemeinde für die Nutzung ihrer Wege zahlt und mit den Netzentgelten weitergibt. Begrenzt durch die KAV, vor Ort vereinbart. `concession_fee_cap`."

[[extra.terms]]
term = "KWKG-Umlage"
en = "CHP levy"
text = "Die Umlage, die Kraft-Wärme-Kopplung nach dem Kraft-Wärme-Kopplungsgesetz bezahlt (§ 26 KWKG). `chp_levy`."

[[extra.terms]]
term = "Nachkaufmengenpreis"
en = "later-purchase price"
text = "Der Preis für Zertifikate, die bis zum 31. August des Folgejahres nachgekauft werden, für bis zu 10 % des Bestands (§ 15 BEHV): 70 EUR für 2026, 73 EUR für 2027."

[[extra.terms]]
term = "Offshore-Netzumlage"
en = "offshore grid levy"
text = "Die Umlage, die die Anbindung von Windparks auf See bezahlt (§ 17f EnWG). `offshore_levy`."

[[extra.terms]]
term = "Sondervertragskunde"
en = "special-contract customer"
text = "Ein Kunde außerhalb des allgemeinen Tarifs. In Niederspannung: mehr als 30 kW, gemessen in mindestens zwei Monaten, und mehr als 30.000 kWh im Jahr (§ 2 Abs. 7 KAV)."

[[extra.terms]]
term = "Stromsteuer"
en = "electricity tax"
text = "Die Steuer auf Strom nach dem Stromsteuergesetz: 20,50 EUR/MWh seit 2003 (§ 3 StromStG), ermäßigt für Schiene und Landstrom (§ 9); 2027 1 EUR/MWh für alles außer Landstrom (§ 16). `electricity_tax`."

[[extra.terms]]
term = "Überschussmengenpreis"
en = "post-auction price"
text = "Der Preis für Zertifikate, die nach den Versteigerungen eines Jahres verkauft werden (§ 14 BEHV): 68 EUR für 2026, 71 EUR für 2027."

[[extra.terms]]
term = "Übertragungsnetzbetreiber"
en = "transmission system operators"
text = "50Hertz, Amprion, TenneT und TransnetBW. Sie legen die Umlagen auf Strom fest und veröffentlichen sie auf netztransparenz.de."

[[extra.terms]]
term = "Umlage"
en = "levy"
text = "Ein Betrag, der Kosten auf jede verbrauchte Kilowattstunde verteilt. `levies` liefert die drei auf Strom."
+++

Begriffe von der Rechnung und aus dem Gesetz, mit der englischen Übersetzung und der Funktion in abgaben.
