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

The homepage puts one anonymous reporting action beside the privacy promise. The questionnaire guides the respondent through one question at a time.

## Colors

Use the shared palette from `resources/css/app.css`. Each color pairs its light and dark values in that order. Monochrome contrast marks actions, focus and progress. Reserve red for errors. The navbar switch overrides the device preference on both pages.

The homepage uses the shared `--home-mark` gradient for the crossed-account symbol. Its `--home-dark-*` tokens define the darker page and header, the hero gradient, secondary text, and the raised report button. The button uses the shared hover color.

**The Selection Rule.** Show a native checked indicator and change the row border and background together.

## Typography

The navbar pairs the crossed-account mark with a compact semibold wordmark in system sans-serif. Medium-weight sans-serif headings lead the homepage. System sans-serif also carries instructions, questionnaire headings and controls.

## Layout

The navbar and homepage share a centered 64rem frame. Below the invitation, three equal columns explain the research, questions, and privacy practices. They stack below 64rem. A compact report count follows the research purpose. Questionnaire steps use a 36rem column with 24px side padding. Review expands to 48rem. At 40rem and above, each review label takes one grid column and its answer takes two.

## Components

The entire answer row selects its radio button or checkbox. The progress bar spans the question column. A filled button advances or submits the form. Back returns to the previous question and Edit opens a reviewed answer.

## Do's and Don'ts

- Keep keyboard focus visible on controls.
- Let long questions and answers wrap.
- Don't put each question inside a raised panel.
