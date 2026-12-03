---
name: TheyBanned.Me
description: A community reporting homepage and questionnaire with light and dark themes.
colors:
  paper: "light-dark(#fafafc, #17181b)"
  ink: "light-dark(#202126, #f1f1f4)"
  muted: "light-dark(#55565f, #b8b9c0)"
  primary: "light-dark(#272727, #e8e8e8)"
  on-primary: "light-dark(#fff, #151619)"
  hover: "light-dark(#414141, #ffffff)"
  wash: "light-dark(#ededed, #303030)"
  line: "light-dark(#d7d7dd, #404148)"
  field-line: "light-dark(#85858f, #85858f)"
  error: "light-dark(#962c33, #ffa6a6)"
typography:
  display:
    fontFamily: "system-ui, sans-serif"
    fontSize: "text-4xl md:text-6xl"
    fontWeight: 500
    lineHeight: "Tailwind default"
  headline:
    fontFamily: "system-ui, sans-serif"
    fontSize: "text-3xl md:text-4xl"
    fontWeight: 600
    lineHeight: "Tailwind default"
    letterSpacing: "-0.025em"
  body:
    fontFamily: "system-ui, sans-serif"
    fontSize: "100%"
    lineHeight: 1.5
  action:
    fontFamily: "system-ui, sans-serif"
    fontWeight: 600
rounded:
  field: "6px"
  control: "8px"
spacing:
  row: "8px"
  gap: "12px"
  inset: "16px"
  group: "24px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.control}"
    padding: "12px 16px"
    typography: "{typography.action}"
  button-back:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.primary}"
    rounded: "{rounded.control}"
    padding: "12px 16px"
  button-edit:
    textColor: "{colors.primary}"
  choice-row:
    rounded: "{rounded.control}"
    padding: "12px 16px"
  text-field:
    rounded: "{rounded.field}"
    padding: "10px"
    width: "100%"
  progress:
    height: "5px"
    width: "100%"
---

# Design System: TheyBanned.Me

<!-- impeccable:design-map -->
Name: TheyBanned.Me
Colors: primary: primary light-dark(#272727, #e8e8e8); neutral: paper light-dark(#fafafc, #17181b); error: error light-dark(#962c33, #ffa6a6); primary: hover light-dark(#414141, #ffffff) (+6 more in the sidecar)
Fonts: system-ui (display, headline, body, action)
Spacing: row 8px, gap 12px, inset 16px, group 24px
Radius: field 6px, control 8px
Rules:
- The Selection Rule. Show a native checked indicator and change the row border and background together.
Don't:
- Don't put each question inside a raised panel.
Map: resources/css/app.css
Full: .impeccable/design-full.md (read a section when you need its detail)
