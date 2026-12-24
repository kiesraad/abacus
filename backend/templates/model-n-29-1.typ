#import "common/style.typ": conf, document_numbering, blank_page_before_signing
#import "common/scripts.typ": *
#let input = json("inputs/model-n-29-1.json")

#let location_type = [briefstembureau]
#let district_number = get_district_number(input.election.district)
#let header-right = [Briefstembureau #input.polling_station.number]

#show: doc => conf(
  doc,
  header-right: header-right,
  footer: [
    Proces-verbaal van een #location_type \
    Model N 29-1 (versie 2027)
  ]
)

#set heading(numbering: none)

#title_page(
  [#header-right],
  [#input.polling_station.name],
  [#get_election_title(input.election), #format_date(input.election.election_date)],
  [
    Verslag van de stemming – Model N 29-1
  ],
)

== Details van het briefstembureau

#if (district_number != "") { [Kieskring #district_number #sym.arrow.r] } Briefstembureau #input.polling_station.number #input.polling_station.name

== Proces-verbaal

Elk #location_type maakt bij een verkiezing een verslag: het proces-verbaal. Hierin staat hoe het stemmen is verlopen.

== Inhoudsopgave

- Deel 1 – *Over het #location_type*
- Deel 2 – *Telresultaten* toegelaten kiezers
- Deel 3 – *Ondertekening* door de leden van het #location_type

\

- Bijlage 1: Verslag van de zittingsdagen

#pagebreak(weak: true)

#show: doc => document_numbering(doc)
// Max numbering level is 3
#show heading.where(level: 4): it => [#block(it.body)]

= Over het briefstembureau

#emph_block[In welk land zit het briefstembureau?]

#textbox[Land:]

#emph_block[Zittingen]

Wat waren de locaties en zittingstijden?

*Let op*: Vul voor elke zittingsdag ook bijlage 1 met de dagverantwoording in

#empty_table(
  columns: (11em, 11em, 14em, 1fr),
  headers: ("Datum", "Lokale tijd van - tot", "Plaats", "Locatie"),
  values: ("", "-", "", ""),
  rows: 7,
)

#pagebreak(weak: true)

= Telresultaten

== Toegelaten kiezers

#emph_block[Tel het aantal toegelaten kiezers zoals die op elke zittingsdag zijn vastgesteld bij elkaar op.]

#sum(
  empty_letterbox("A", cells: 6)[Ontvangen briefstembewijzen],
  empty_letterbox("B", cells: 6)[Ontvangen vervangend briefstembewijzen],
  empty_letterbox("D", cells: 6, light: false)[*Totaal toegelaten kiezers (A+B)*],
)

#pagebreak(weak: true)

#blank_page_before_signing(header-right)

= Ondertekening

#emph_block[
  *Let op*: Alleen in te vullen op de laatste zittingsdag
  #v(0.5em)
  #block(width: 100%, [Het proces-verbaal moet worden ondertekend door alle aanwezige leden. Bij het #location_type zijn dit er minimaal 5.])
]
#v(1em)
#textbox[Datum en (lokale) tijd:][Plaats:]

#signing_form_label[Voorzitter van het #location_type:]

#textbox[Naam:][Handtekening:]

#signing_form_label[Andere leden van het #location_type:]

#stack(spacing: 0.5em, ..range(0, 7).map(_ => textbox[Naam:][Handtekening:]))
