#import "common/style.typ": conf
#import "common/scripts.typ": *
#let input = json("inputs/model-n-29-2-bijlage.json")

#let location_type = [briefstembureau]

#show: doc => conf(
  doc,
  header-left: [Bijlage 2],
  header-right: [Briefstembureau #input.polling_station.number],
  footer: [
    Proces-verbaal van een #location_type \
    Model N 29-2 (versie 2027)
  ]
)

#set heading(numbering: none)

= Bijlage 2 - Extra controles #location_type

In deze bijlage kan het #location_type toelichten welke extra controles het #location_type tijdens de zitting heeft uitgevoerd en wat de reden was van de extra controles. Het geven van een toelichting is niet verplicht.
