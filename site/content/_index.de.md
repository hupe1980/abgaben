+++
title = "abgaben"
template = "index.html"

[extra.text]
eyebrow = "Rust-Bibliothek und JSON · deutsches Energierecht · MIT oder Apache-2.0"
headline = "Steuern und Umlagen auf Energie nach Jahren,"
accent = "jeder Wert mit Gesetz und Quelle"
lede = "Stromsteuer, Energiesteuer, die Umlagen auf Strom, die Höchstbeträge der Konzessionsabgabe und der CO₂-Preis nach dem BEHG, nach Kalenderjahren bis 2027. Für Programme, die Energie anbieten, vergleichen oder abrechnen."
start = "Erste Schritte"
figures = "Alle Werte"
kwh_title = "Eine Kilowattstunde, 2027."
kwh_caption = "Was Staat und Umlagen auf den Strom eines Haushalts in einer Stadt mit 80.000 Einwohnern aufschlagen, netto."
kwh_sum = "Zusammen"
kwh_legend = "Konzessionsabgabe mit dem Höchstbetrag."
stats = "Auf einen Blick"
explain_title = "Jeder Wert erklärt sich selbst"
explain = "Name, Wert, Einheit und Gesetz in einer Zeile; Quelle und Lesedatum ein Feld weiter."
error_title = "Ein fehlendes Jahr ist ein Fehler"
error = "Nie der Wert vom Vorjahr. Der Fehler nennt die enthaltenen Jahre und wann das nächste kommt."
why = "Gemacht für Werte, die auf einer Rechnung stehen"
faq = "Fragen und Antworten"

[[extra.stats]]
value = "25"
label = "Jahre Stromsteuer, 2003 bis 2027"

[[extra.stats]]
value = "38"
label = "amtliche Seiten unter Beobachtung"

[[extra.stats]]
value = "0"
label = "Gleitkommazahlen, Schätzungen, stille Rundungen"

[[extra.stats]]
value = "1"
label = "Abhängigkeit, no_std, ohne Allokation"

[[extra.cards]]
title = "Aus der Veröffentlichung gelesen"
text = "Jeder Wert stammt aus dem Gesetz oder von der Seite der Netzbetreiber, nie aus einer anderen Tabelle. Die Tests enthalten jeden ein zweites Mal, abgetippt von der Quelle."

[[extra.cards]]
title = "Auf Änderungen geprüft"
text = "Ein Skript liest die amtlichen Seiten erneut. Es schlägt an, wenn sich ein Wert oder ein Gesetz ändert oder die Werte des nächsten Jahres erscheinen."

[[extra.cards]]
title = "Exakt"
text = "Dezimalzahlen, nie Gleitkomma. CO₂-Kosten, die gerundet werden müssten, sind ein Fehler und keine Zahl, der die letzten Stellen fehlen."

[[extra.cards]]
title = "Fest beim Kompilieren"
text = "Jede Abfrage ist eine `const fn`: keine Kosten zur Laufzeit, und ein Jahr ohne Wert bricht den Build ab."

[[extra.cards]]
title = "Die Fallen sind entschärft"
text = "CO₂ je *abgerechneter* Kilowattstunde Gas; jede Stufe des Zertifikateverkaufs statt eines einzigen Preises; der amtliche Name, den die Umlage in dem Jahr hatte."

[[extra.cards]]
title = "Überall"
text = "`no_std`, ohne Allokation, ohne I/O, eine Abhängigkeit: vom Abrechnungsserver bis zur Wärmepumpensteuerung. Jede andere Sprache liest `figures.json`."

[[extra.faq]]
q = "Wie hoch ist die Stromsteuer 2027?"
a = "0,1 ct/kWh (1 EUR je MWh, der EU-Mindestsatz), netto, für Haushalte und Unternehmen gleichermaßen und nur für 2027 (§ 16 StromStG, BGBl. 2026 I Nr. 393). Schiene und Oberleitungsbusse zahlen dasselbe; Landstrom bleibt bei 0,05 ct/kWh. 2026 beträgt der Satz 2,05 ct/kWh (§ 3 StromStG). In abgaben: electricity_tax(2027, ElectricityUse::Ordinary)."

[[extra.faq]]
q = "Seit wann beträgt die Stromsteuer 2,05 ct/kWh?"
a = "Seit dem 1. Januar 2003: § 3 StromStG nennt seither und bis Ende 2026 20,50 EUR je Megawattstunde (BGBl. I 2002 S. 4602). Der ermäßigte Satz für Schiene und Oberleitungsbusse beträgt seit 2004 1,142 ct/kWh, der für Landstrom seit dem 23. Juli 2011 0,05 ct/kWh. abgaben kennt jedes Jahr ab 2003: electricity_tax(2019, ElectricityUse::Ordinary)."

[[extra.faq]]
q = "Welche Stromsteuer gilt für eine Rechnung über 2026 und 2027?"
a = "Für jeden Teil der Satz seines Jahres: 2,05 ct/kWh für 2026, 0,1 ct/kWh für 2027. Die Rechnung weist beide Sätze in ct/kWh aus; ohne Ablesung am 1. Januar wird der Verbrauch zeitanteilig und jahreszeitlich gewichtet aufgeteilt (§ 118 Abs. 55 EnWG)."

[[extra.faq]]
q = "Wie hoch sind die Umlagen auf Strom 2027?"
a = "Für einen Haushalt (Letztverbrauchergruppe A′): KWKG-Umlage 0,451 ct/kWh, Offshore-Netzumlage 1,143 ct/kWh und Aufschlag für besondere Netznutzung 2,027 ct/kWh (bis 2024 § 19 StromNEV-Umlage), zusammen 3,621 ct/kWh, netto. abgaben liefert alle drei mit levies(2027, ConsumerGroup::A)."

[[extra.faq]]
q = "Was kostet eine Tonne CO₂ nach dem BEHG 2026 und 2027?"
a = "Zertifikate werden in einem Korridor von 55 bis 65 EUR je Tonne versteigert (§ 10 Abs. 2 BEHG). Jede Versteigerung 2026 endete bei 65 EUR. Danach werden sie für 68 EUR (2026) oder 71 EUR (2027) verkauft (§ 14 BEHV), später, bis zum 31. August des Folgejahres und für bis zu 10 %, für 70 oder 73 EUR (§ 15 BEHV). Was ein Lieferant weitergibt, hängt davon ab, was er wann gekauft hat. In abgaben: carbon_price(year), und certificate(price) nennt Stufe und Vorschrift zu einem genannten Preis."

[[extra.faq]]
q = "Mit welchem CO₂-Preis teilen Vermieter und Mieter die Kosten?"
a = "Mit dem Preis aus § 4 CO2KostAufG: bis 2025 dem Festpreis, für 2026 60 EUR (Mitte des Korridors), ab 2027 dem Durchschnitt der Versteigerungen von Juli bis November des Vorjahres, den das Umweltbundesamt veröffentlicht: 65 EUR für 2027. Es zählt das Jahr der Lieferung. In abgaben: carbon_price_for_cost_sharing(year)."

[[extra.faq]]
q = "Welcher CO₂-Preis gilt 2027 für Fernwärme?"
a = "Für Wärme aus Anlagen im europäischen Emissionshandel (EU-ETS 1): 80,63 EUR je Tonne auf Rechnungen, die 2027 gestellt werden, der Durchschnitt der deutschen Versteigerungen von 2026 (§ 3 Abs. 4 Nr. 4 b CO2KostAufG). Es zählt das Jahr der Rechnung, nicht der Lieferung. Für die übrige Wärme des Netzes gilt der Preis aus § 4 CO2KostAufG: 65 EUR für 2027. In abgaben: carbon_price_for_network_heat(billing_year)."

[[extra.faq]]
q = "Wie viel CO₂ steckt in einer Kilowattstunde Erdgas?"
a = "0,18139464 kg je abgerechneter Kilowattstunde ab 2023 (EBeV 2030: 3,2508 GJ je MWh Brennwert × 0,0558 t CO₂ je GJ). Wer mit 3,6 GJ je MWh umrechnet, liegt um etwa 11 % zu hoch, denn Gas wird nach Brennwert abgerechnet und der Faktor bezieht sich auf den Heizwert. Ein Liter Heizöl zählt 2,676284 kg."

[[extra.faq]]
q = "Wann werden die Umlagen für das nächste Jahr veröffentlicht?"
a = "Die Übertragungsnetzbetreiber veröffentlichen KWKG-Umlage, Offshore-Netzumlage und Aufschlag für besondere Netznutzung bis zum 25. Oktober des Vorjahres (§ 11 EnFG). Bis dahin liefert abgaben einen Fehler, der das sagt, nie den Wert vom Vorjahr."

[[extra.faq]]
q = "Gibt es die Steuern und Umlagen auf Energie als JSON oder API?"
a = "Ja: https://hupe1980.github.io/abgaben/figures.json enthält jeden Wert von abgaben, ein Objekt je Wert und Jahr, mit amtlichem Namen, Wert, Einheit, Gesetz, Link zur Quelle und Lesedatum. Die Datei ist frei nutzbar, braucht keinen Schlüssel und wird von der Bibliothek selbst geschrieben."

[[extra.faq]]
q = "Enthält abgaben Umsatzsteuer, Befreiungen oder Netzentgelte?"
a = "Nein. Jeder Wert ist ohne Umsatzsteuer. Befreiungen und Entlastungen, die tatsächlich vereinbarte Konzessionsabgabe, Netzentgelte und die Rechnung selbst bleiben Ihnen überlassen. abgaben ist keine Steuer- oder Rechtsberatung: Es gelten Gesetz und Veröffentlichung."
+++
