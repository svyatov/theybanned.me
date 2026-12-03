---
version: 1
slug: "ban-report"
primary_target: "resources/js/questionnaire.tsx"
related_targets: ["resources/views/questionnaire.html","resources/css/questionnaire.css","route:/reports/new"]
---

# Ban-report questionnaire

**Mode:** Operate. A person reporting one account incident answers a required question on each screen, reviews the report, and submits it. Each report follows a 15-question path, with two additional questions for VPN use.

## Direction contract

**THESIS:** Keep attention on the current question. Present one decision at a time, with a separate review screen for checking the complete account.

**OWN-WORLD:** The questionnaire shares the homepage’s light and dark themes. Monochrome contrast marks progress and selection. Rounded answer outlines enclose native controls.

**STORY:** Select the company, describe the incident and account, enter the relevant countries, and answer the VPN question. From review, edit an answer or submit. Confirm only after saving.

**FIRST VIEWPORT:** The site name sits above a centered question column. Step context and progress precede the largest text, the company question. Five native choices fill the column. Continue sits below them.

**FORM:** Standard survey, the user-selected category-standard option outside the ranked list. Code-led, seed:6443ddfc1171b242.

**FINISH:** unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
