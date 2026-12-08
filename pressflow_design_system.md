---
name: "PressFlow"
description: "A crisp, high-trust commercial laundry operations design system pairing deep navy, soft blue, and clean white surfaces."
---

## Overview

PressFlow is a commercial laundry service management system built for store operators, front-desk staff, and shift supervisors on Android mobile devices (360–430px). The visual language blends modern SaaS clarity with calm operational precision: generous whitespace, crisp white card surfaces over a cool off-white canvas, deep navy primary anchors, and soft blue interactive highlights. Every screen prioritizes task speed—scanning active orders, logging new drop-offs, and tracking daily revenue—without decorative clutter or heavy gradients.

## Colors

The palette pairs an authoritative **Deep Navy** (`#001538` / `#0F2A56`) primary with a **Crisp Blue** (`#0058BE`) secondary and soft blue tint containers (`#E8F1FF` / `#D8E2FF`). Surfaces step cleanly from a cool off-white canvas (`#FAF9FD`) to pure white elevated cards (`#FFFFFF`). Status hues are reserved strictly for order lifecycle states (Pending, Washing, Ready, Completed, Cancelled) and payment statuses, always paired with a text label.

```yaml
colors:
  soft-blue-tint: "#EDF4FF"
  on-soft-blue-tint: "#0F2A56"
  success: "#15803D"
  on-success: "#FFFFFF"
  success-container: "#DCFCE7"
  on-success-container: "#14532D"
  warning: "#B45309"
  on-warning: "#FFFFFF"
  warning-container: "#FEF3C7"
  on-warning-container: "#78350F"
  info: "#0369A1"
  on-info: "#FFFFFF"
  info-container: "#E0F2FE"
  on-info-container: "#0C4A6E"
  light:
    primary: "#001538"
    on-primary: "#FFFFFF"
    primary-container: "#0F2A56"
    on-primary-container: "#DCE6FF"
    secondary: "#0058BE"
    on-secondary: "#FFFFFF"
    secondary-container: "#D8E2FF"
    on-secondary-container: "#001A42"
    tertiary: "#2A1000"
    on-tertiary: "#FFFFFF"
    tertiary-container: "#FFEDE4"
    on-tertiary-container: "#4F2503"
    error: "#BA1A1A"
    on-error: "#FFFFFF"
    error-container: "#FFDAD6"
    on-error-container: "#93000A"
    background: "#FAF9FD"
    on-background: "#1A1B1F"
    surface: "#FAF9FD"
    surface-dim: "#DBD9DE"
    surface-bright: "#FFFFFF"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F4F3F7"
    surface-container: "#EFEDF2"
    surface-container-high: "#E9E7EC"
    surface-container-highest: "#E3E2E6"
    on-surface: "#1A1B1F"
    surface-variant: "#E1E2EC"
    on-surface-variant: "#44474F"
    outline: "#747780"
    outline-variant: "#D5D7E0"
    inverse-surface: "#2F3034"
    inverse-on-surface: "#F2F0F4"
    inverse-primary: "#AFC6FC"
  dark:
    primary: "#AFC6FC"
    on-primary: "#162F5B"
    primary-container: "#0F2A56"
    on-primary-container: "#D8E2FF"
    secondary: "#ADC6FF"
    on-secondary: "#002E6A"
    secondary-container: "#0566D9"
    on-secondary-container: "#E6ECFF"
    tertiary: "#FEB789"
    on-tertiary: "#4F2503"
    tertiary-container: "#492000"
    on-tertiary-container: "#FFDCC7"
    error: "#FFB4AB"
    on-error: "#690005"
    error-container: "#93000A"
    on-error-container: "#FFDAD6"
    background: "#121316"
    on-background: "#E3E2E6"
    surface: "#121316"
    surface-dim: "#121316"
    surface-bright: "#38393D"
    surface-container-lowest: "#0D0E11"
    surface-container-low: "#1A1B1F"
    surface-container: "#1F1F23"
    surface-container-high: "#292A2D"
    surface-container-highest: "#343538"
    on-surface: "#E3E2E6"
    surface-variant: "#44474F"
    on-surface-variant: "#C4C6D0"
    outline: "#8E909A"
    outline-variant: "#44474F"
    inverse-surface: "#E3E2E6"
    inverse-on-surface: "#2F3034"
    inverse-primary: "#475E8D"
```

## Typography

**Plus Jakarta Sans** anchors headlines, KPI figures, and screen titles with crisp geometric authority. **Instrument Sans** handles all body copy, form labels, and list metadata for high legibility on 360–430px viewports. **Source Code Pro** is reserved for order IDs (`#PF-4821`), invoice numbers, and tabular numeric alignment.

```yaml
typography:
  display-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 36px
    fontWeight: 700
    lineHeight: 42px
    letterSpacing: -0.75px
  display-lg-mobile:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 34px
    letterSpacing: -0.5px
  headline-lg:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 24px
    fontWeight: 700
    lineHeight: 30px
    letterSpacing: -0.3px
  headline-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: -0.2px
  title-md:
    fontFamily: "Plus Jakarta Sans"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: -0.1px
  body-lg:
    fontFamily: "Instrument Sans"
    fontSize: 15px
    fontWeight: 400
    lineHeight: 22px
    letterSpacing: 0px
  body-md:
    fontFamily: "Instrument Sans"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Instrument Sans"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0.1px
  label-lg:
    fontFamily: "Instrument Sans"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 18px
    letterSpacing: 0px
  label-md:
    fontFamily: "Instrument Sans"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 16px
    letterSpacing: 0.2px
  label-sm:
    fontFamily: "Instrument Sans"
    fontSize: 11px
    fontWeight: 600
    lineHeight: 14px
    letterSpacing: 0.3px
  mono-md:
    fontFamily: "Source Code Pro"
    fontSize: 13px
    fontWeight: 600
    lineHeight: 18px
    letterSpacing: 0px
```

## Layout & Spacing

Designed for a **Fluid Single-Column Mobile Grid** (360–430px width, 16px horizontal page margins, and a strict 4px/8px spatial rhythm). Two-column grids are used for compact KPI summaries and quick-action tiles. Persistent bottom navigation (`Dashboard`, `Orders`, `Customers`, `Profile`) sits fixed at the bottom with 88px bottom clearance on scrollable main content.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 12px
  gutter-lg: 16px
  gutter-xl: 24px
  section: 24px
  page-margin: 16px
```

## Elevation & Depth

Hierarchy relies on **Tonal Surface Separation** paired with **Subtle Ambient Shadows** and 1px hairline outlines (`outline-variant`). Primary cards sit on `surface-container-lowest` (`#FFFFFF`) over the `surface` (`#FAF9FD`) canvas with a soft, low-opacity navy-tinted shadow (`0 2px 8px rgba(0, 21, 56, 0.04)`). Avoid heavy drop shadows, neon glows, or decorative backdrop blurs.

## Shapes

Friendly yet structured **Rounded Rectangles**: `16px` (`lg`) for primary content cards, `12px` (`md`) for buttons, inputs, and action tiles, `8px` (`DEFAULT`) for compact inner containers, and `9999px` (`full`) for status badges, filter pills, and avatars.

```yaml
rounded:
  sm: 6px
  DEFAULT: 8px
  md: 12px
  lg: 16px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

Motion is crisp and responsive, reinforcing physical efficiency without delaying task completion. Touch feedback on buttons and list rows lands in 100ms; bottom sheets, modals, and tab transitions decelerate smoothly in 220ms.

```yaml
motion:
  state-change:
    duration: 100ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 220ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone:** Calm, direct, and operational. Concise labels over explanatory prose.
- **Capitalisation:** Sentence case for headings, buttons, and form labels; Title Case only for proper nouns and brand names.
- **Action Labels:** Use clear verb phrases (`Create Order`, `Mark Ready`, `Record Payment`), never generic `Submit` or `OK`.
- **Numbers & Units:** All currency (`$1,284.50`), weights (`6.5 kg`), and order counts use `tabular-nums`. Order IDs use `#PF-XXXX` in monospace.
- **States:** Empty states pair a quiet icon, a one-line explanation, and a single primary action; error messages state what happened and how to fix it.

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Badge** → `@components/badge.html` — `badge-numeric`, `badge-dot`
- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Input Field** → `@components/input-field.html` — `input-field-text`, `input-field-icon`
- **Typography** → `@components/typography.html` — `typography-display`, `typography-body`, `typography-label`
