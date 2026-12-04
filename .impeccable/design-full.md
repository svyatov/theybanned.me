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

## Overview

The homepage puts one anonymous reporting action beside the privacy promise. The questionnaire guides the respondent through one question at a time.

## Colors

Use the shared palette from `resources/css/app.css`. Each color pairs its light and dark values in that order. Monochrome contrast marks actions, focus and progress. Reserve red for errors. The navbar switch overrides the device preference on both pages.

Both themes use a centered invitation on a plain canvas, with the report action above the privacy promise. Fine rules connect the frame to the research and privacy sections.

**The Selection Rule.** Show a native checked indicator and change the row border and background together.

## Typography

Self-hosted Geist sets the wordmark, display type, body and controls. Use weight 550 for display and question headings.

## Layout

Public views extend `resources/views/layout.html`, which provides the theme, stylesheet, navigation and footer. Put the page title, canonical URL and description in `metadata`, and its `main` landmark in `content`. Use `body_classes` for page-specific classes and `assets` for additional scripts. The findings template uses `{{ super() }}` to keep the shared stylesheet when it adds charts.

Use `max-w-page` for the shared 73rem page width. The header, footer, and findings use the padded `.page-frame`. The homepage uses `.studio-frame` for its bordered layout. Each information row pairs its heading with a reading column. The columns stack below 40rem. Questionnaire steps use a 36rem column with 24px side padding. Review expands to 48rem. At 40rem and above, each review label takes one grid column and its answer takes two.

## Components

Use `StepHeading` for the questionnaire, review and receipt titles. Pass the heading ref so navigation can focus the new title. On a question screen, `<StepHeading id="question" ref={title}>{q.question}</StepHeading>` also labels the answer group.

Use `.site-link` on header and footer navigation links, for example `<a class="site-link" href="/findings">Findings</a>`. It vertically centers the label in a target at least 2.75rem tall. Set typography and link decoration in the template.

For a findings table with one row of column labels, use the template macro `{{ column_headers(["Company", "Reports"]) }}` after the optional caption. Pass the labels in column order. The macro gives each header `scope="col"`.

Use `ChoiceRow` for single-choice and multiple-choice answers. For example, `<ChoiceRow type="radio" name="company" label={company} checked={selected === company} onChange={() => select(company)} />`. The visible label selects the native input. For checkboxes, pass `disabled` when a selection limit prevents another choice.

The progress bar spans the question column. A filled button advances or submits the form. Back returns to the previous question and Edit opens a reviewed answer.

Use `<a class="report-link" href="/reports/new">Report anonymously</a>` to open the questionnaire and `<button className="primary">Continue</button>` to advance it. These actions and the `.back` button share an 8px corner radius, 12px vertical padding, and a semibold label. The link and primary button also share their fill and hover colors. The link supplies its arrow and the primary button fills the available space. Selectable answer rows use the same `rounded-control` radius.

Use `InputField` for a questionnaire answer entered in a single native input, for example `<InputField label="Company name" maxLength={120} />`. It associates the visible label with the control. Pass the input type, value, validation attributes, and change handler as native input props.

Use `rounded-field` (0.375rem) for text inputs and for the country picker's field, tags, and menu.

The `focus-ring` utility draws a 3px primary outline with a 3px offset. Native controls receive it on `:focus-visible`. Composite controls can apply it to their visible wrapper or indicator when the input has focus.

Use an `h2` inside the homepage’s `.record` section for each research topic. The section supplies its heading size, weight, tracking, and balanced wrapping.

## Do's and Don'ts

- Keep keyboard focus visible on controls.
- Let long questions and answers wrap.
- Don't put each question inside a raised panel.
