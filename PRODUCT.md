# TheyBanned.Me

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

People who have been banned from a service come to report what happened. People investigating bans come to see patterns across reports. A visitor may do either or both.

## Product Purpose

TheyBanned.Me is a research project about service bans, with an initial focus on AI providers such as Anthropic, OpenAI, and Google. It aims to make individual experiences comparable through a short questionnaire and to make the aggregate findings available to visitors.

## Questionnaire

One submission describes a suspension, a verification request, or both. Each visible question requires an answer. Residence, physical location, document issuing country, payment card country, and VPN endpoint are separate fields. The questions and fixed choices are in `resources/questionnaire.json`.

The company question lists companies whose `verified_at` timestamp is set. Respondents can enter another company by name. A new company gets an ID immediately, and reports keep that ID when the company is verified. Country fields reference the two-letter codes in `countries`; its English names and geographic regions are seeded from `resources/countries.json`. Regions use Unicode CLDR territory containment.

## Analytics

As reports accumulate, visitors should be able to explore charts by company, location, citizenship, or VPN use. A chart should say exactly what it counts. For example, “Reports by country of citizenship” tells readers which country field was used.

Participation is voluntary. The data can show how many respondents reported a ban from a given company. Estimating the chance of a ban would also require data about people who used that service without reporting a ban. A report of VPN use does not establish why a company issued a ban.

## Privacy

The intended public output is anonymous, aggregate research. Combining several answers can make someone recognizable even in a chart with no names. Which details to retain and when a group is large enough to publish remain open decisions.

## Implementation Status

The homepage links to the questionnaire. Respondents can review, edit, and submit their answers. Aggregate charts are planned.
