---
name: TheyBanned.Me
description: A single-column survey system for reporting account incidents.
colors:
  primary: "#2354af"
  primary-hover: "#183e88"
  selected-fill: "#f0f5ff"
  paper: "#ffffff"
  ink: "#172437"
  secondary-text: "#405674"
  choice-border: "#bfcbda"
  focus: "#3268cc"
  error: "#9d202f"
typography:
  headline:
    fontFamily: "system-ui, sans-serif"
    fontSize: "clamp(2rem, 4vw, 2.65rem)"
    lineHeight: 1.12
    letterSpacing: "-0.035em"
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
    textColor: "{colors.paper}"
    rounded: "{rounded.control}"
    padding: "13px 18px"
    typography: "{typography.action}"
  button-back:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.primary}"
    rounded: "{rounded.control}"
    padding: "13px 18px"
  button-edit:
    textColor: "{colors.primary}"
    padding: "8px"
  choice-row:
    rounded: "{rounded.control}"
    padding: "13px 16px"
  text-field:
    rounded: "{rounded.field}"
    padding: "10px"
    width: "100%"
  progress:
    height: "5px"
    width: "100%"
---

# Design System: TheyBanned.Me

## Overview

**Creative North Star: "Standard survey"**

The page gives each question a clear reading order. The respondent sees the task, its possible answers, and the action that moves the report forward.

White space separates groups. Blue carries interaction and progress; the question remains the strongest text on the page.

**Key Characteristics:**

- One readable column at phone and desktop widths.
- Native selection controls in full-width labeled rows.
- A single filled action button at the end of each step.

## Colors

Use survey blue for progress, checked controls, links that edit an answer, and the primary action. Give selected rows a pale blue background. Dark ink carries questions and answers; slate text carries hints and progress labels. Reserve red for errors that include a recovery instruction.

**The Selection Rule.** Show a native checked indicator and change the row border and background together.

## Typography

The system sans-serif keeps form text legible at the browser's base size. The heading scales with viewport width and uses tight leading so longer questions wrap as a unit. Semibold buttons and review labels distinguish actions and questions from the respondent's answers.

## Layout

Center the main column within a 600px border box, including 24px side padding. The header has its own wider alignment. Use the same vertical order across viewport sizes. The primary button fills the available navigation width alongside Back when present.

## Elevation & Depth

Controls sit directly on white. Thin borders define their edges. Hover and checked states change the fill. The layout uses no shadows.

## Shapes

Use gently rounded rectangles around inputs, answer rows and action buttons. Preserve the familiar round radio and square checkbox shapes inside each row.

## Components

- **Answer row.** The entire label selects the native control. Single choice uses a radio button; multiple choice uses checkboxes.
- **Text and search fields.** Place the label above the full-width input. Search filters a country list; the selected country is the answer.
- **Progress.** A thin horizontal bar spans the question column. Its accessible name identifies questionnaire progress.
- **Navigation.** A filled primary button advances or submits. An outlined Back button returns to the previous question. Underlined Edit controls connect each reviewed answer to its question.

## Do's and Don'ts

- Keep the native checked indicator visible inside a selected row.
- Keep keyboard focus visible on controls.
- Let long questions and answers wrap.
- Don't put each question inside a raised panel.
- Don't use the error color to indicate ordinary selection.
