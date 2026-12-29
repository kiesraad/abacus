#import "common/style.typ": attachment_numbering, conf
#import "common/scripts.typ": *
#let input = json("inputs/model-n-29-2-bijlage.json")

#let location_type = [briefstembureau]

#show: doc => conf(
  doc,
  header-left: [Bijlage 1],
  header-right: [Briefstembureau #input.polling_station.number],
  footer: [
    Proces-verbaal van een #location_type \
    Model N 29-2 (versie 2027)
  ]
)

#set heading(numbering: none)

= Bijlage 1

#show: doc => attachment_numbering(doc, "B1")

= Verslag van een zittingsdag

== Zitting

#emph_block[Deze bijlage heeft betrekking op de volgende zitting van het #location_type:]

#empty_table(
  columns: (11em, 11em, 14em, 1fr),
  headers: ("Datum", "Lokale tijd van - tot", "Plaats", "Locatie"),
  values: ("", "-", "", ""),
  rows: 1,
)

== Presentielijst

#emph_block[Aanwezige leden van het #location_type]

De volgende rollen zijn mogelijk: voorzitter of lid van het #location_type.

#empty_table(
  columns: (8em, 1fr, 13em, 10em),
  headers: ("Voorletters", "Achternaam", "Rol", "Aanwezig van - tot"),
  values: ("", "", "", "-"),
  rows: 18,
)

#pagebreak(weak: true)

== Tijdens het tellen van de stemmen

=== Schrijf alle *bezwaren van aanwezigen over het tellen van de
stemmen* op.

Bijvoorbeeld over het ongeldig verklaren van een stembiljet.

Schrijf geen namen of andere persoonsgegevens van aanwezigen op. Schrijf alle bezwaren van aanwezigen op, ook als je het er niet mee eens bent. Geef aan hoe het bezwaar door het #location_type is afgehandeld.

#empty_table(
  columns: (8em, 1fr, 1fr),
  headers: ("Tijdstip", "Bezwaar", [Reactie #location_type]),
  values: ("", "", ""),
  rows: 9,
)

=== *Onregelmatigheden en bijzonderheden* die mogelijk invloed hebben op de resultaten van dit #location_type.

Bijvoorbeeld een schorsing van de zitting.

#empty_table(
  columns: (8em, 1fr),
  headers: ("Tijdstip", "Bijzonderheid"),
  values: ("", ""),
  rows: 9,
)
