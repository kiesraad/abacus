#import "common/style.typ": conf, document_numbering, blank_page_before_signing
#import "common/scripts.typ": *
#let input = json("inputs/model-n-29-2.json")

#let location_type = [briefstembureau]
#let district_number = get_district_number(input.election.district)
#let header-right = [Briefstembureau #input.polling_station.number]

#show: doc => conf(
  doc,
  header-right: header-right,
  footer: [
    Proces-verbaal van een #location_type \
    Model N 29-2 (versie 2027)
  ]
)

#set heading(numbering: none)

#title_page(
  [#header-right],
  [#input.polling_station.name],
  [#get_election_title(input.election), #format_date(input.election.election_date)],
  [
    Verslag en telresultaten per lijst en kandidaat – Model N 29-2
  ],
)

== Details van het briefstembureau

#if (district_number != "") { [Kieskring #district_number #sym.arrow.r] } Briefstembureau #input.polling_station.number #input.polling_station.name

== Proces-verbaal

Het #location_type maakt bij een verkiezing een verslag: het proces-verbaal. Hierin staat hoe het tellen van de stemmen is verlopen.

== Inhoudsopgave

- Deel 1 – *Over het #location_type*
- Deel 2 – *Telresultaten* van dit #location_type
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

#emph_block[Neem het aantal toegelaten kiezers over uit 2.1 onder D, van het proces-verbaal van de stemming van het briefstembureau (Model N 29-1)]

#empty_letterbox("D", cells: 6, light: false)[*Totaal toegelaten kiezers*]

#pagebreak(weak: true)

== Uitgebrachte stemmen

=== Beoordeel de stembiljetten en tel het aantal stembiljetten per kandidaat. Bereken het aantal stemmen per lijst. Tel de blanco en ongeldige stembiljetten.

#if input.candidates_tables.len() > 0 [
  #sum(
    sum(
      ..input.candidates_tables.map(list => {
        empty_letterbox([E.#list.number], cells: 6)[Totaal lijst #list.number - #list.name]
      }),
      empty_letterbox(
        "E",
        cells: 6,
        light: false,
      )[*Totaal stemmen op kandidaten* (tel E.1 t/m E.#input.candidates_tables.last().number op)],
    ),
    empty_letterbox("F", cells: 6)[Blanco stemmen],
    empty_letterbox("G", cells: 6)[Ongeldige stemmen],
    empty_letterbox(
      "H",
      cells: 6,
      light: false,
    )[*Totaal uitgebrachte stemmen (E+F+G)*],
  )
]

#pagebreak(weak: true)

=== Hoe vaak heeft het briefstembureau stemmen om onderstaande redenen als ongeldig beoordeeld?

#grid(
  number_box_with_cells[Meer dan één lijst gekozen],
  number_box_with_cells[Meer dan één kandidaatnummer gekozen],
  number_box_with_cells[Geen lijst én wel een kandidaatnummer gekozen],
  number_box_with_cells[Gekozen kandidaatnummer komt niet voor op de gekozen lijst],
  number_box_with_cells[Stembiljet wijkt te veel af van het vastgestelde model stembiljet],
  number_box_with_cells[De identiteit van de kiezer is te achterhalen],
  number_box_with_cells[Andere reden (benoem hieronder)]
)

==== Andere redenen waarom stemmen als ongeldig zijn beoordeeld:
#empty_lines(4)

#pagebreak(weak: true)

== Verschillen tussen aantal kiezers en uitgebrachte stemmen

=== Vergelijk D (totaal toegelaten kiezers) en H (totaal uitgebrachte stemmen)

#checkbox[D en H zijn *gelijk* #sym.arrow.r *Ga door naar #ref(<extra_checks>)*]

#checkbox[H is *groter* dan D (meer uitgebrachte stemmen dan toegelaten kiezers)]

#box(inset: (left: 3em, bottom: 1em), empty_letterbox(
  "I",
  cells: 4,
  light: false,
)[Aantal méér getelde stemmen (bereken: H _min_ D)])

#checkbox[H is *kleiner* dan D (minder uitgebrachte stemmen dan toegelaten kiezers)]

#box(inset: (left: 3em, bottom: 1em), empty_letterbox(
  "J",
  cells: 4,
  light: false,
)[Aantal minder getelde stemmen (bereken: D _min_ H)])

=== Mogelijke verklaringen voor het verschil

Geef aan hoe vaak de volgende situaties zijn voorgekomen:

#grid(
  number_box_with_cells(cells: 4)[Twee of meer stembiljetten in een envelop],
  number_box_with_cells(cells: 4)[Geen stembiljet in de envelop],
  number_box_with_cells(cells: 4)[Stembiljet kwijtgeraakt],
  number_box_with_cells(cells: 4)[Geen verklaring voor het verschil]
)

==== Andere verklaringen voor verschillen (geef ook het aantal keren dat het is geconstateerd):
#empty_lines(4)

== Extra controles: toelichting briefstembureau <extra_checks>

Het briefstembureau kan tijdens de zitting _extra_ controles uitvoeren, bijvoorbeeld de stemmen gedeeltelijk hertellen. Welke extra controles het briefstembureau heeft uitgevoerd en de reden daarvan kan het briefstembureau toelichten in bijlage 2 bij dit proces-verbaal. Het geven van een toelichting is niet verplicht.

#emph_block[Heeft het briefstembureau tijdens de zitting extra controles uitgevoerd?]

#checkbox[Nee]
#checkbox[Ja #sym.arrow.r *Zie bijlage 2*]

#pagebreak(weak: true)

== Stemmen per lijst en per kandidaat <candidate_votes>

#for political_group in input.candidates_tables {
  votes_table(
    title: [#political_group.number #political_group.name],
    headers: ("Kandidaat", "", "Stemmen"),
    total: political_group.total,
    votes_columns: political_group.columns,
    corrected_cells: 5,
    continue_on_next_page: [#sym.arrow.r De lijst gaat verder op de volgende pagina],
    column_total: "Subtotaal kolom",
    sum_total: columns => [Totaal lijst (kolom #columns)],
  )
}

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
