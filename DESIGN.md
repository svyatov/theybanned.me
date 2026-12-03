---
name: TheyBanned.Me
description: A community reporting homepage and questionnaire with light and dark themes.
colors:
  paper: "light-dark(#fcfcfb, #101112)"
  ink: "light-dark(#141516, #f4f4f1)"
  muted: "light-dark(#53565a, #b2b4b8)"
  primary: "light-dark(#141516, #f4f4f1)"
  on-primary: "light-dark(#fcfcfb, #101112)"
  hover: "light-dark(#383a3d, #dadbd8)"
  wash: "light-dark(#f5f5f2, #191a1c)"
  line: "light-dark(#d9dad7, #37393b)"
  field-line: "light-dark(#797b7d, #85888a)"
  error: "light-dark(#962c33, #ffa6a6)"
typography:
  display:
    fontFamily: "Geist, sans-serif"
    fontSize: "clamp(2.8rem, 6.8vw, 6rem)"
    fontWeight: 550
    lineHeight: 1
  headline:
    fontFamily: "Geist, sans-serif"
    fontSize: "text-3xl md:text-[2.65rem]"
    fontWeight: 550
    lineHeight: 1.25
    letterSpacing: "-0.025em"
  body:
    fontFamily: "Geist, sans-serif"
    fontSize: "100%"
    lineHeight: 1.5
  action:
    fontFamily: "Geist, sans-serif"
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
    height: "4px"
    width: "100%"
---

# Design System: TheyBanned.Me

<!-- impeccable:design-map -->
Name: TheyBanned.Me
Colors: primary: primary light-dark(#141516, #f4f4f1); neutral: paper light-dark(#fcfcfb, #101112); error: error light-dark(#962c33, #ffa6a6); primary: hover light-dark(#383a3d, #dadbd8) (+6 more in the sidecar)
Fonts: Geist (display, headline, body, action)
Spacing: row 8px, gap 12px, inset 16px, group 24px
Radius: field 6px, control 8px
Rules:
- The Selection Rule. Show a native checked indicator and change the row border and background together.
Don't:
- Don't put each question inside a raised panel.
Map: resources/css/app.css
Full: .impeccable/design-full.md (read a section when you need its detail)
