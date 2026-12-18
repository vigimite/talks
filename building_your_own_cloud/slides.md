---
marp: true
theme: default
paginate: true
size: 16:9
title: "Build your own cloud: a love letter to self-hosting"
style: |
  :root {
    --canvas: oklch(0.975 0.006 75);
    --surface: #ffffff;
    --muted-surface: oklch(0.95 0.006 75);
    --ink: oklch(0.18 0.01 55);
    --muted: oklch(0.5 0.012 55);
    --line: oklch(0.89 0.008 75);
    --brand: oklch(0.55 0.17 45);
    --brand-bright: #ff6b00;
    --brand-dark: oklch(0.48 0.17 45);
    --brand-soft: oklch(0.94 0.04 45);
    --sidebar: oklch(0.18 0.012 55);
    --sidebar-fg: oklch(0.94 0.006 75);
    --sidebar-muted: oklch(0.7 0.01 75);
    --success: oklch(0.67 0.16 155);
    --warning: oklch(0.74 0.15 75);
    --danger: oklch(0.61 0.22 27);
    --font-sans: "Inter", ui-sans-serif, system-ui, -apple-system, sans-serif;
    --font-display: "Inter Display", "Space Grotesk", "Inter", ui-sans-serif, sans-serif;
    --font-logo: "Space Grotesk", "Inter", ui-sans-serif, sans-serif;
    --font-mono: "Hack", "Noto Sans Mono", ui-monospace, monospace;
  }

  section {
    font-family: var(--font-sans);
    color: var(--ink);
    background: var(--canvas);
    font-size: 25px;
    line-height: 1.45;
    padding: 46px 60px 52px 60px;
    -webkit-font-smoothing: antialiased;
  }

  section h1, section h2, section h3 {
    font-family: var(--font-display);
    letter-spacing: -0.03em;
    color: var(--ink);
  }

  section h1 {
    font-size: 1.75em;
    font-weight: 700;
    line-height: 1.1;
    border-bottom: 1.5px solid var(--line);
    padding-bottom: 0.22em;
    margin-bottom: 0.5em;
  }

  section a {
    color: var(--brand-dark);
  }

  section code {
    font-family: var(--font-mono);
    background: var(--muted-surface);
    color: var(--ink);
    border-radius: 6px;
    padding: 0.1em 0.35em;
  }

  section pre {
    font-family: var(--font-mono);
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 12px;
  }

  section::after {
    font-family: var(--font-mono);
    font-size: 0.55em;
    color: var(--muted);
  }

  footer {
    font-family: var(--font-mono);
    font-size: 0.55em;
    letter-spacing: 0.02em;
    color: var(--muted);
    bottom: 22px;
  }

  /* Beetl brand lockup */
  .beetl-brand {
    display: inline-flex;
    align-items: center;
    gap: 11px;
    margin-bottom: 1.4em;
  }
  .beetl-brand img {
    width: 30px;
    height: 30px;
    margin: 0;
    display: block;
    border-radius: 6px;
  }
  .beetl-wordmark {
    font-family: var(--font-logo);
    font-size: 1.05em;
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.02em;
    color: #1a1c1c;
  }
  .beetl-wordmark span {
    color: var(--brand-bright);
  }

  /* Cover slide */
  section.cover {
    display: flex;
    flex-direction: column;
    justify-content: center;
    background: var(--canvas);
  }
  section.cover h1 {
    border-bottom: none;
    padding-bottom: 0;
    font-size: 2.35em;
    font-weight: 800;
    line-height: 1.04;
    letter-spacing: -0.04em;
    margin-top: 0;
    margin-bottom: 0.22em;
    color: var(--ink);
  }
  section.cover h2 {
    border-bottom: none;
    font-size: 1.22em;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: var(--brand);
    margin-top: 0;
    margin-bottom: 1.45em;
  }

  /* Dark editorial section divider matching Beetl sidebar tone */
  section.section-break {
    display: flex;
    flex-direction: column;
    justify-content: center;
    background: var(--sidebar);
    color: var(--sidebar-fg);
  }
  section.section-break h1 {
    color: var(--sidebar-fg);
    border-bottom: 3px solid var(--brand-bright);
    padding-bottom: 0.28em;
    font-size: 2.2em;
  }
  section.section-break h2 {
    color: var(--sidebar-muted);
    font-weight: 400;
    font-size: 1.2em;
  }

  /* Reusable layout primitives */
  .cols {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 24px;
    align-items: stretch;
  }
  .diagram-wrap {
    display: flex;
    justify-content: center;
    align-items: center;
    margin-top: 0.2em;
  }
  .diagram-wrap img {
    max-width: 100%;
    max-height: 515px;
    width: auto;
    height: auto;
    display: block;
    margin: 0 auto;
  }
  .kicker {
    font-family: var(--font-mono);
    font-size: 0.65em;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--brand-dark);
    padding-bottom: 0.6em;
    margin-bottom: 0.85em;
    border-bottom: 1px solid var(--line);
  }
  .lead-text {
    font-size: 1.05em;
    color: var(--muted);
    margin-bottom: 1.1em;
  }
  .meta-strip {
    margin-top: 1.2em;
    font-size: 0.82em;
    color: var(--muted);
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .meta-strip strong {
    color: var(--ink);
  }
  .meta-strip .dot {
    color: var(--brand-bright);
    font-weight: 700;
  }
  .card-list {
    list-style: none;
    padding: 0 !important;
    margin: 0.2em 0 0 0 !important;
    font-size: 0.86em;
    color: var(--ink);
  }
  .card-list li {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-bottom: 0.48em;
    line-height: 1.3;
  }
  .card-list li svg {
    width: 17px;
    height: 17px;
    flex-shrink: 0;
    color: var(--brand);
  }
  .tier-stack {
    display: flex;
    flex-direction: column;
    gap: 22px;
    margin-top: 0.35em;
  }
  .tier-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 24px 28px;
    display: grid;
    grid-template-columns: 1.02fr 1.12fr;
    gap: 30px;
    align-items: center;
  }
  .tier-card .kicker {
    margin-bottom: 0.7em;
    padding-bottom: 0.5em;
  }
  .tier-card .card-list li:last-child {
    margin-bottom: 0;
  }
  .logo-grid-3 {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }
  .logo-grid-4 {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
  }
  .cloud-tile {
    background: var(--canvas);
    border: 1px solid var(--line);
    border-radius: 12px;
    padding: 16px 8px 13px 8px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-height: 108px;
  }
  .cloud-tile img {
    height: 36px;
    max-width: 68px;
    width: auto;
    object-fit: contain;
    display: block;
    margin: 0;
  }
  .cloud-tile span {
    font-family: var(--font-display);
    font-size: 0.62em;
    font-weight: 600;
    color: var(--ink);
    white-space: nowrap;
  }
  .pick-header {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 1.05em;
  }
  .pick-header img {
    width: 34px;
    height: 34px;
    margin: 0;
    display: block;
    border-radius: 6px;
  }
  .pick-header strong {
    font-family: var(--font-display);
    font-size: 1.2em;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--ink);
  }
  .pick-header span {
    font-family: var(--font-mono);
    font-size: 0.66em;
    color: var(--muted);
    margin-left: 6px;
  }
  .pick-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 24px 28px;
  }
  .pick-card .card-list li {
    margin-bottom: 0.72em;
    font-size: 0.92em;
  }
  .pick-card .card-list li:last-child {
    margin-bottom: 0;
  }
  /* Reusable Managed vs. Self-Hosted comparison primitives (strict 50/50) */
  .vs-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 22px;
    align-items: stretch;
  }
  .vs-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .vs-card.self {
    border-color: color-mix(in srgb, var(--brand) 50%, var(--line));
  }
  .vs-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-bottom: 0.65em;
    margin-bottom: 0.8em;
    border-bottom: 1px solid var(--line);
  }
  .vs-head-title {
    font-family: var(--font-mono);
    font-size: 0.64em;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .vs-card.self .vs-head-title {
    color: var(--brand-dark);
  }
  .vs-logos {
    display: inline-flex;
    align-items: center;
    gap: 9px;
  }
  .vs-logos img {
    height: 20px;
    width: auto;
    display: block;
    margin: 0;
  }
  .vs-card .card-list li {
    margin-bottom: 0.56em;
    font-size: 0.86em;
  }
  .vs-card .card-list li:last-child {
    margin-bottom: 0;
  }
  .vs-grid.text-only {
    margin-top: 0.7em;
  }
  .vs-grid.text-only .vs-card {
    padding: 28px 30px;
  }
  .vs-grid.text-only .vs-head {
    padding-bottom: 0.75em;
    margin-bottom: 1.05em;
  }
  .vs-grid.text-only .card-list li {
    font-size: 0.94em;
    line-height: 1.4;
    margin-bottom: 0.95em;
  }
  .vs-grid.text-only .card-list li:last-child {
    margin-bottom: 0;
  }
  .mini-code {
    margin-top: 16px;
    padding: 13px 15px;
    border-radius: 11px;
    background: var(--sidebar);
    color: var(--sidebar-fg);
    font-family: var(--font-mono);
    font-size: 0.51em;
    line-height: 1.5;
    white-space: pre;
    overflow: hidden;
  }
  .mini-code .k { color: var(--brand-bright); }
  .mini-code .s { color: #b7d9a8; }
  /* Clean high-level configuration table */
  .config-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 26px 32px;
  }
  .kv-list {
    display: flex;
    flex-direction: column;
  }
  .kv-row {
    display: grid;
    grid-template-columns: 220px 1fr;
    gap: 24px;
    align-items: baseline;
    padding: 13px 0;
    border-bottom: 1px solid var(--line);
    font-size: 0.94em;
    line-height: 1.35;
  }
  .kv-row:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }
  .kv-row:first-child {
    padding-top: 4px;
  }
  .kv-key {
    font-family: var(--font-mono);
    font-size: 0.8em;
    font-weight: 700;
    color: var(--muted);
  }
  .kv-val {
    color: var(--ink);
    font-weight: 500;
  }
  .config-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 0.6em;
    margin-bottom: 0.7em;
    border-bottom: 1px solid var(--line);
  }
  .config-head .kicker {
    margin: 0;
    padding: 0;
    border: none;
  }
  .config-head img {
    height: 24px;
    width: auto;
    margin: 0;
    display: block;
  }
  .map-row {
    display: grid;
    grid-template-columns: 205px 1fr 24px 1.1fr;
    gap: 18px;
    align-items: baseline;
    padding: 13px 0;
    border-bottom: 1px solid var(--line);
    font-size: 0.88em;
    line-height: 1.35;
  }
  .map-row:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }
  .map-row.head {
    padding-top: 0;
    padding-bottom: 12px;
    font-family: var(--font-mono);
    font-size: 0.62em;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .map-row.head .map-k8s {
    color: var(--brand-dark);
  }
  .map-cap {
    font-family: var(--font-mono);
    font-size: 0.82em;
    font-weight: 700;
    color: var(--muted);
  }
  .map-cloud {
    color: var(--muted);
    font-weight: 500;
  }
  .map-arrow {
    color: var(--brand);
    font-weight: 700;
    text-align: center;
  }
  .map-k8s {
    color: var(--ink);
    font-weight: 600;
  }
  .ops-head {
    display: grid;
    grid-template-columns: 235px 1fr 1fr;
    gap: 18px;
    align-items: center;
    padding: 0 0 12px 0;
    border-bottom: 1px solid var(--line);
    font-family: var(--font-mono);
    font-size: 0.62em;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .ops-head .self-col {
    color: var(--brand-dark);
  }
  .ops-row {
    display: grid;
    grid-template-columns: 235px 1fr 1fr;
    gap: 18px;
    align-items: center;
    padding: 11px 0;
    border-bottom: 1px solid var(--line);
    font-size: 0.82em;
    line-height: 1.3;
  }
  .ops-row:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }
  .ops-cell {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--ink);
    font-weight: 500;
  }
  .st-badge {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .st-badge svg {
    width: 14px;
    height: 14px;
    display: block;
    margin: 0;
  }
  .st-ok {
    background: #e7f4ec;
    color: #1f7a44;
  }
  .st-mid {
    background: #fdf0df;
    color: #c26500;
  }
  .st-no {
    background: #fbe9e7;
    color: #c0392b;
  }
  .ops-legend {
    display: flex;
    align-items: center;
    gap: 22px;
    margin-top: 14px;
    font-family: var(--font-mono);
    font-size: 0.6em;
    font-weight: 600;
    color: var(--muted);
  }
  .ops-legend-item {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .ops-legend .st-badge {
    width: 19px;
    height: 19px;
  }
  .ops-legend .st-badge svg {
    width: 11px;
    height: 11px;
  }
  .bill-meta {
    font-family: var(--font-mono);
    font-size: 0.62em;
    font-weight: 600;
    color: var(--muted);
    margin: -0.25em 0 0.7em 0;
  }
  .bill-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 20px 28px 18px 28px;
  }
  .bill-row {
    display: grid;
    grid-template-columns: 1fr 190px 185px;
    gap: 18px;
    align-items: baseline;
    padding: 9px 0;
    border-bottom: 1px dashed var(--line);
    font-size: 0.8em;
    line-height: 1.3;
  }
  .bill-row.head {
    border-bottom: 1px solid var(--line);
    padding-top: 0;
    padding-bottom: 10px;
    font-family: var(--font-mono);
    font-size: 0.62em;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .bill-row.head .num-self {
    color: var(--brand-dark);
  }
  .bill-item {
    color: var(--ink);
    font-weight: 600;
  }
  .bill-item span {
    font-family: var(--font-mono);
    font-size: 0.78em;
    font-weight: 500;
    color: var(--muted);
    margin-left: 8px;
  }
  .bill-num {
    font-family: var(--font-mono);
    font-weight: 600;
    text-align: right;
    color: var(--ink);
  }
  .bill-num.num-self {
    color: var(--brand-dark);
  }
  .bill-num.num-zero {
    color: var(--muted);
    font-weight: 500;
  }
  .bill-row.total {
    border-bottom: none;
    border-top: 2px solid var(--ink);
    margin-top: 4px;
    padding-top: 12px;
    padding-bottom: 0;
    font-size: 0.96em;
  }
  .bill-row.total .bill-item {
    font-family: var(--font-display);
    font-weight: 700;
  }
  .bill-row.total .bill-num {
    font-weight: 700;
  }
  .bill-summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--sidebar);
    color: var(--sidebar-fg);
    border-radius: 12px;
    padding: 13px 22px;
    margin-top: 14px;
    font-size: 0.78em;
  }
  .bill-summary strong {
    color: var(--brand-bright);
    font-family: var(--font-mono);
  }
  .bill-summary span.sub-note {
    font-family: var(--font-mono);
    font-size: 0.86em;
    color: #bfb6ac;
  }
  .choice-logos {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 2px;
  }
  .choice-logos img {
    height: 20px;
    width: auto;
    display: block;
    margin: 0;
  }
  .qa-grid {
    display: grid;
    grid-template-columns: 1.55fr 0.85fr;
    gap: 32px;
    align-items: center;
    margin-top: 0.55em;
  }
  .qa-left {
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .qa-promo {
    width: 100%;
    height: auto;
    display: block;
    margin: 0;
    filter: drop-shadow(0 14px 28px rgba(26, 23, 21, 0.16));
  }
  .qa-contact {
    display: flex;
    align-items: center;
    gap: 14px;
    font-size: 0.84em;
    color: var(--muted);
  }
  .qa-contact img {
    height: 28px;
    width: auto;
    display: block;
    margin: 0;
  }
  .qa-contact strong {
    color: var(--ink);
  }
  .qa-contact .dot {
    color: var(--brand);
    font-weight: 700;
  }
  .qr-card {
    background: #ffffff;
    border: 1px solid var(--line);
    border-radius: 18px;
    padding: 22px 22px 18px 22px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
    box-shadow: 0 12px 30px rgba(26, 23, 21, 0.08);
  }
  .qr-card img {
    width: 245px;
    height: 245px;
    display: block;
    margin: 0;
    image-rendering: pixelated;
  }
  .qr-caption {
    font-family: var(--font-mono);
    font-size: 0.64em;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--brand-dark);
  }
  .msg-stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-top: 0.35em;
  }
  .msg-card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 15px;
    padding: 14px 24px;
    display: grid;
    grid-template-columns: 270px 1fr;
    gap: 26px;
    align-items: center;
  }
  .msg-card.fav {
    border-color: color-mix(in srgb, var(--brand) 52%, var(--line));
  }
  .msg-id {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-right: 20px;
    border-right: 1px solid var(--line);
  }
  .msg-brand {
    display: flex;
    align-items: center;
    gap: 11px;
  }
  .msg-brand img {
    height: 26px;
    width: 26px;
    object-fit: contain;
    margin: 0;
    display: block;
    flex-shrink: 0;
  }
  .msg-brand strong {
    font-family: var(--font-display);
    font-size: 0.94em;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--ink);
  }
  .msg-equiv {
    font-family: var(--font-mono);
    font-size: 0.56em;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .msg-card .card-list li {
    font-size: 0.83em;
    margin-bottom: 0.35em;
  }
  .msg-card .card-list li:last-child {
    margin-bottom: 0;
  }
  .screenshot-wrap {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-top: 0.15em;
  }
  .screenshot-wrap img {
    max-width: 100%;
    max-height: 525px;
    width: auto;
    height: auto;
    display: block;
    margin: 0;
    border-radius: 14px;
    border: 1px solid var(--line);
    box-shadow: 0 14px 36px rgba(26, 23, 21, 0.12);
  }
  .whoami-grid {
    display: grid;
    grid-template-columns: 1.35fr 0.65fr;
    gap: 36px;
    align-items: center;
    margin-top: 0.4em;
  }
  .whoami-photo {
    display: flex;
    justify-content: center;
    align-items: center;
  }
  .whoami-photo img {
    width: 310px;
    height: auto;
    display: block;
    filter: drop-shadow(0 12px 28px rgba(26, 23, 21, 0.12));
  }
---

<!-- _class: cover -->

<!-- _paginate: false -->

<!-- _footer: VIENNA PLATFORM MEETUP • DECEMBER 2026 -->
![bg right:46%](assets/IMG-0546-91.jpg)

<div class="beetl-brand">
  <img src="assets/beetl-logo.svg" alt="beetl.io" />
  <span class="beetl-wordmark">beetl<span>.io</span></span>
</div>

# Build your own cloud

## A love letter to self-hosting

---

# whoami

<div class="whoami-grid">
<div>

**Michele Vigilante** ([_@vigimite_](https://github.com/vigimite))

- Rust & data engineering
- Homelabber
- Building **[beetl.io](https://beetl.io)**

</div>
<div class="whoami-photo">
  <img src="assets/michele-vigilante.webp" alt="Michele Vigilante" />
</div>
</div>

<!--
- room check: AWS / GCP / Azure vs. self-hosted K8s
-->

---

# What is beetl.io?

<p class="lead-text">AI-native data analytics platform.</p>

<div class="diagram-wrap">
  <img src="assets/beetl_overview.svg" alt="Beetl data flow overview" />
</div>

<div class="meta-strip">
  <strong>Built in Vienna</strong>
  <span class="dot">•</span>
  <span>EU-hosted</span>
</div>

<!--
- small team, no dedicated SREs
- sets up infra requirements
-->

---

# Infrastructure

<div class="diagram-wrap">
  <img src="assets/infra_requirements.svg" alt="Infrastructure overview" />
</div>

<!--
- edge, isolated compute, stateful data layer
- external KMS and offsite backups
-->

---

<!-- _class: section-break -->
# Where should I host this?

---

# Two tiers of cloud

<div class="tier-stack">
  <div class="tier-card">
    <div>
      <div class="kicker">Tier 1 / Hyperscalers</div>
      <ul class="card-list">
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Managed services for almost everything</li>
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Global footprint, compliance &amp; deep ecosystem</li>
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Complex pricing (egress, NAT, IOPS)</li>
      </ul>
    </div>
    <div class="logo-grid-3">
      <div class="cloud-tile">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <span>AWS</span>
      </div>
      <div class="cloud-tile">
        <img src="assets/logos/gcp.svg" alt="Google Cloud" />
        <span>Google Cloud</span>
      </div>
      <div class="cloud-tile">
        <img src="assets/logos/azure.svg" alt="Azure" />
        <span>Azure</span>
      </div>
    </div>
  </div>

  <div class="tier-card">
    <div>
      <div class="kicker">Tier 2 / Alternative &amp; EU clouds</div>
      <ul class="card-list">
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Simpler, predictable pricing (low or €0 egress)</li>
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>More hardware per euro &amp; EU-native options</li>
        <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Smaller catalog, more ops on your team</li>
      </ul>
    </div>
    <div class="logo-grid-4">
      <div class="cloud-tile">
        <img src="assets/logos/digitalocean.svg" alt="DigitalOcean" />
        <span>DigitalOcean</span>
      </div>
      <div class="cloud-tile">
        <img src="assets/logos/scaleway.svg" alt="Scaleway" />
        <span>Scaleway</span>
      </div>
      <div class="cloud-tile">
        <img src="assets/logos/ovhcloud.svg" alt="OVHcloud" />
        <span>OVHcloud</span>
      </div>
      <div class="cloud-tile">
        <img src="assets/logos/hetzner.svg" alt="Hetzner" />
        <span>Hetzner</span>
      </div>
    </div>
  </div>
</div>

---

# What does the same stack cost?

<div class="diagram-wrap">
  <img src="assets/cost_comparison.svg" alt="Monthly infrastructure cost across seven EU clouds" />
</div>

<!--
- Dec 2026 EU list prices, excl. VAT (1 USD = €0.935)
- managed K8s/DB/S3 on first six, self-managed on Hetzner
- AWS egress + NAT + LB (€556) beats Dedicated Hetzner + S3 (€529)
- 1-yr AWS Savings Plans drop AWS to ~€1,450/mo (still >2.2x)
-->

---

# How costs scale with data volume

<div class="diagram-wrap">
  <img src="assets/cost_scaling.svg" alt="Monthly infrastructure cost scaling from 1 TB to 50 TB across seven EU clouds" />
</div>

<!--
- conservative model: 0.5x monthly egress, 0.2x NAT, EU volume tiers
- by 50 TB, egress and NAT dominate Tier 1 bills
- cloud block volumes do not scale to 50 TB either (use S3 or bare metal)
-->

---

# Bang for your buck

<div class="diagram-wrap">
  <img src="assets/performance_comparison.svg" alt="CloudTally 2026 cost per 1,000 Linux kernel builds across five cloud providers" />
</div>

<!--
- source: CloudTally Nov 2026 (85 fresh VMs, Linux 6.6.60 builds)
- AWS c8a is fastest raw silicon, Hetzner CX/CAX wins work per euro
- burstable trap: AWS t3.xlarge throttles under sustained load
-->

---

# Storage IOPS &amp; throughput

<div class="diagram-wrap">
  <img src="assets/storage_iops.svg" alt="Baseline storage IOPS and throughput across Azure, AWS, GCP, and Hetzner" />
</div>

<!--
- network block storage vs. direct local NVMe
- Hetzner volumes are best-effort, not SLA-guaranteed
- software-replicated DBs can leverage local NVMe
-->

---

# Our pick

<div class="pick-header">
  <img src="assets/logos/hetzner.svg" alt="Hetzner" />
  <strong>Hetzner Cloud</strong>
  <span>• Nuremberg &amp; Falkenstein (DE)</span>
</div>

<div class="cols">
  <div class="pick-card">
    <div class="kicker">Pros</div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Predictable pricing &amp; 20 TB/node traffic</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Strong hardware per euro (ARM, EPYC, NVMe)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>EU-native (DE / FI) with clean API &amp; IaC</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Clean upgrade path from VMs to bare metal</li>
    </ul>
  </div>

  <div class="pick-card">
    <div class="kicker">Cons</div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>No managed K8s, PostgreSQL, or KMS</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>No managed queues (SNS/SQS) or IAM</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>No multi-AZ SLA out of the box</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Smaller global footprint &amp; stock limits</li>
    </ul>
  </div>
</div>

<!--
- right column is our checklist for Act 2
-->

---

<!-- _class: section-break -->
![bg right:46%](assets/4kyt4m.jpg)

# How to build your own cloud

---

# Kubernetes

<div class="vs-grid">
  <div class="vs-card">
    <div class="vs-head">
      <span class="vs-head-title">EKS / GKE / AKS</span>
      <span class="vs-logos">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <img src="assets/logos/gcp.svg" alt="GCP" />
        <img src="assets/logos/azure.svg" alt="Azure" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Provider runs control plane, etcd &amp; failover</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Managed K8s upgrades &amp; node images</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Native VPC, cloud LB &amp; NAT Gateway</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>€68/mo CP fee</li>
    </ul>
    <div class="mini-code"><span class="k">module</span> <span class="s">"eks"</span> {
  source          = <span class="s">"terraform-aws-modules/eks/aws"</span>
  cluster_name    = <span class="s">"prod"</span>
  cluster_version = <span class="s">"1.32"</span>
  vpc_id          = module.vpc.vpc_id
  eks_managed_node_groups = { ... }
}</div>
  </div>

  <div class="vs-card self">
    <div class="vs-head">
      <span class="vs-head-title">OpenTofu + kube-hetzner</span>
      <span class="vs-logos">
        <img src="assets/logos/hetzner.svg" alt="Hetzner" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>HA k3s on 3x CX23 (€16/mo) + S3 etcd backups</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>openSUSE Leap Micro + drained upgrades + Kured</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Private VLAN, Hetzner LB11 &amp; CAX11 NAT</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>You own control-plane &amp; etcd health</li>
    </ul>
    <div class="mini-code"><span class="k">module</span> <span class="s">"kube_hetzner"</span> {
  source            = <span class="s">"kube-hetzner/kube-hetzner/hcloud"</span>
  version           = <span class="s">"3.2.1"</span>
  cni_plugin        = <span class="s">"cilium"</span>
  enable_kube_proxy = <span class="k">false</span>
  nat_router        = { server_type = <span class="s">"cax11"</span> }
}</div>
  </div>
</div>

<!--
- EKS Extended Support jumps to $438/mo on older versions
- HA k3s + automated S3 etcd snapshots + Kured reboots
- real trade-off: you own control-plane and etcd health
-->

---

# Networking

<div class="config-card">
  <div class="config-head">
    <span class="kicker">Cilium (eBPF)</span>
    <img src="assets/logos/cilium.svg" alt="Cilium" />
  </div>
  <div class="kv-list">
    <div class="kv-row">
      <span class="kv-key">Data plane</span>
      <span class="kv-val">eBPF networking, replaces iptables &amp; <code>kube-proxy</code></span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Policies</span>
      <span class="kv-val">Identity-aware L3 to L7 NetworkPolicies</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Encryption</span>
      <span class="kv-val">Transparent node-to-node WireGuard or IPsec</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Observability</span>
      <span class="kv-val">Hubble flow logs, DNS &amp; HTTP metrics</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Ingress &amp; mesh</span>
      <span class="kv-val">Gateway API &amp; sidecar-free service mesh</span>
    </div>
  </div>
</div>

<!--
- eBPF replaces kube-proxy and iptables
- replaces VPC security groups, flow logs, and service mesh sidecars
-->

---

# Hubble UI

<div class="screenshot-wrap">
  <img src="assets/hubble-ui.png" alt="Cilium Hubble UI live service map and flow table" />
</div>

---

# Observability

<div class="diagram-wrap">
  <img src="assets/lgtm_stack.svg" alt="OpenTelemetry and Grafana LGTM observability stack diagram" />
</div>

<!--
- S3-backed long-term retention for logs, traces, and metrics
- dashboards and alerts versioned in Git
-->

---

# GitOps: Argo CD

<div class="config-card">
  <div class="config-head">
    <span class="kicker">Declarative control loop</span>
    <img src="assets/logos/argocd.svg" alt="Argo CD" />
  </div>
  <div class="kv-list">
    <div class="kv-row">
      <span class="kv-key">Boundary</span>
      <span class="kv-val">OpenTofu builds the cluster, Argo CD manages everything inside</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Structure</span>
      <span class="kv-val">Dual root apps: <code>root-infra</code> (platform) &amp; <code>root-services</code> (apps)</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Workflow</span>
      <span class="kv-val">Git PR → validate → merge → continuous reconciliation</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Safety</span>
      <span class="kv-val">Drift self-healing &amp; no ad-hoc <code>kubectl apply</code> in production</span>
    </div>
    <div class="kv-row">
      <span class="kv-key">Recovery</span>
      <span class="kv-val">Cluster rebuild = <code>tofu apply</code> + Argo CD sync from Git</span>
    </div>
  </div>
</div>

<!--
- OpenTofu stops at the cluster boundary
- PR audit trail, drift healing, no click-ops
-->

---

# Replacing managed services

<div class="config-card">
  <div class="map-row head">
    <span>Capability</span>
    <span>Hyperscaler</span>
    <span></span>
    <span class="map-k8s">On Kubernetes</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Databases</span>
    <span class="map-cloud">RDS / Cloud SQL / Azure DB</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">CloudNativePG / Vitess / Valkey</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Object storage</span>
    <span class="map-cloud">S3 / GCS / Azure Blob</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">SeaweedFS / Rook-Ceph / Garage</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Messaging</span>
    <span class="map-cloud">SQS / SNS / MSK</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">PGMQ / NATS / Strimzi / Pulsar</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Ephemeral compute</span>
    <span class="map-cloud">Lambda / Cloud Run / Fargate</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">K8s Jobs / KEDA / Knative</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Secrets &amp; TLS</span>
    <span class="map-cloud">KMS / Secrets Manager / ACM</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">ESO / OpenBao / cert-manager</span>
  </div>
  <div class="map-row">
    <span class="map-cap">Ingress &amp; DNS</span>
    <span class="map-cloud">ALB / Route 53 / Cloud DNS</span>
    <span class="map-arrow">→</span>
    <span class="map-k8s">Gateway API / Envoy / ExternalDNS</span>
  </div>
</div>

<!--
- high-level map of managed service replacements
- deep-dive on databases, object storage, messaging, and compute next
-->

---

# PostgreSQL

<div class="vs-grid text-only">
  <div class="vs-card">
    <div class="vs-head">
      <span class="vs-head-title">RDS / Cloud SQL / Azure PG</span>
      <span class="vs-logos">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <img src="assets/logos/gcp.svg" alt="GCP" />
        <img src="assets/logos/azure.svg" alt="Azure" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Multi-AZ failover with provider SLA</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Built-in snapshots &amp; WAL PITR</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Extension allowlist &amp; version lag</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Provider handles patching, TLS &amp; encryption</li>
    </ul>
  </div>

  <div class="vs-card self">
    <div class="vs-head">
      <span class="vs-head-title">CloudNativePG</span>
      <span class="vs-logos">
        <img src="assets/logos/cnpg.svg" alt="CloudNativePG" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Automated K8s failover (single region)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Encrypted S3 WAL &amp; PITR (Barman Cloud)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Any Postgres version &amp; extension (PG 18, pgmq)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>You own upgrades, key custody &amp; restore drills</li>
    </ul>
  </div>
</div>

<!--
- CNCF operator, no Patroni or separate etcd
- custom Postgres images and extensions (e.g. pgmq)
- you own encryption keys, upgrades, and restore drills
-->

---

# Object Storage

<div class="vs-grid text-only">
  <div class="vs-card">
    <div class="vs-head">
      <span class="vs-head-title">S3 / GCS / Azure Blob</span>
      <span class="vs-logos">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <img src="assets/logos/gcp.svg" alt="GCP" />
        <img src="assets/logos/azure.svg" alt="Azure" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Multi-AZ durability &amp; virtually infinite scale</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Pay per GB stored + steep internet egress fees</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Reference S3 API, cloud IAM &amp; Object Lock</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Zero ops, managed replication &amp; lifecycle</li>
    </ul>
  </div>

  <div class="vs-card self">
    <div class="vs-head">
      <span class="vs-head-title">SeaweedFS</span>
      <span class="vs-logos">
        <img src="assets/logos/seaweedfs.png" alt="SeaweedFS" style="border-radius: 4px;" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Replicated cluster volumes (you plan capacity)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Zero intra-cluster or egress transfer fees</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>S3 API, IAM, versioning &amp; Object Lock built in</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>You own capacity, compaction &amp; offsite sync</li>
    </ul>
  </div>
</div>

<!--
- Apache 2.0 post-MinIO option
- zero intra-cluster and egress transfer fees
- past ~20 TB move from cloud block volumes to EU S3 or bare metal
-->

---

# Messaging &amp; Queues

<div class="msg-stack">
  <div class="msg-card fav">
    <div class="msg-id">
      <div class="msg-brand">
        <img src="assets/logos/postgresql.svg" alt="PostgreSQL" />
        <strong>PGMQ</strong>
      </div>
      <span class="msg-equiv">≈ SQS + basic topics</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Pure SQL Postgres extension, zero extra infra &amp; ACID</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Bounded by Postgres throughput &amp; polling semantics</li>
    </ul>
  </div>

  <div class="msg-card">
    <div class="msg-id">
      <div class="msg-brand">
        <img src="assets/logos/nats.svg" alt="NATS" />
        <strong>NATS JetStream</strong>
      </div>
      <span class="msg-equiv">≈ Pub/Sub + streams</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Lightweight Go cluster (CNCF), fast pub/sub &amp; streams</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>No native SNS/SQS model, smaller ecosystem than Kafka</li>
    </ul>
  </div>

  <div class="msg-card">
    <div class="msg-id">
      <div class="msg-brand">
        <img src="assets/logos/strimzi.svg" alt="Strimzi" />
        <strong>Strimzi (Kafka)</strong>
      </div>
      <span class="msg-equiv">≈ MSK / Event Hubs</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>High-throughput event streaming (KRaft, no ZooKeeper)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Heavy JVM &amp; disk footprint, overkill for simple queues</li>
    </ul>
  </div>

  <div class="msg-card">
    <div class="msg-id">
      <div class="msg-brand">
        <img src="assets/logos/pulsar.svg" alt="Apache Pulsar" />
        <strong>Apache Pulsar</strong>
      </div>
      <span class="msg-equiv">≈ SNS + SQS + streams</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Unifies queues &amp; pub/sub, tiered S3 &amp; multi-tenancy</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>More moving parts (Brokers, BookKeeper &amp; metadata)</li>
    </ul>
  </div>
</div>

<!--
- one real gap: no drop-in self-hosted SNS / SQS
- PGMQ: SQL queues + wildcard topics inside Postgres
- NATS JetStream: lightweight Go pub/sub + streams (CNCF)
- Strimzi (Kafka KRaft) / Pulsar: high-throughput streaming
-->

---

# Ephemeral Compute

<div class="vs-grid text-only">
  <div class="vs-card">
    <div class="vs-head">
      <span class="vs-head-title">Lambda / Cloud Run / Fargate</span>
      <span class="vs-logos">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <img src="assets/logos/gcp.svg" alt="GCP" />
        <img src="assets/logos/azure.svg" alt="Azure" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>True scale-to-zero with sub-second burst</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Timeout caps &amp; steep cost at sustained load</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Native cloud triggers &amp; managed runtime</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Built-in microVM isolation (Firecracker)</li>
    </ul>
  </div>

  <div class="vs-card self">
    <div class="vs-head">
      <span class="vs-head-title">K8s Jobs / KEDA / Knative</span>
      <span class="vs-logos">
        <img src="assets/logos/keda.svg" alt="KEDA" />
        <img src="assets/logos/knative.svg" alt="Knative" />
      </span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Pod scale-to-zero (node cold starts ~60s)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>No runtime caps, runs on flat node capacity</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Any container, Jobs, queues (KEDA) &amp; HTTP</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Shared kernel unless you add gVisor or Kata</li>
    </ul>
  </div>
</div>

<!--
- hyperscalers win sub-second scale-from-zero and microVMs
- K8s Jobs / KEDA / Knative win steady batch and queue workers
- add gVisor or Kata for untrusted workloads
-->

---

<!-- _class: section-break -->
![bg right:46%](assets/trabalhando-problema.png)

# Okay, but what are the downsides?

---

# Operational reality

<div class="config-card">
  <div class="ops-head">
    <span>Responsibility</span>
    <span>Hyperscaler</span>
    <span class="self-col">Self-managed</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">Control plane &amp; etcd</span>
    <span class="ops-cell"><span class="st-badge st-ok"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>Provider runs it</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Automated, you own health</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">K8s &amp; DB upgrades</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Assisted, you own timing</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Operator-driven, you test</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">Multi-AZ &amp; HA</span>
    <span class="ops-cell"><span class="st-badge st-ok"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>Built-in multi-AZ SLA</span>
    <span class="ops-cell"><span class="st-badge st-no"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></span>No multi-AZ SLA, wire DR</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">Backups &amp; DR drills</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Snapshots built in, you drill</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Offsite S3/WAL, you drill</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">Encryption &amp; KMS</span>
    <span class="ops-cell"><span class="st-badge st-ok"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>Native KMS &amp; cloud IAM</span>
    <span class="ops-cell"><span class="st-badge st-no"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></span>LUKS, external KMS &amp; RBAC</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">On-call &amp; debugging</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>App &amp; config still on you</span>
    <span class="ops-cell"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>App + lower infra layers</span>
  </div>
  <div class="ops-row">
    <span class="map-cap">Vendor support</span>
    <span class="ops-cell"><span class="st-badge st-ok"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>Support &amp; incident SLA</span>
    <span class="ops-cell"><span class="st-badge st-no"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></span>No vendor escalation ticket</span>
  </div>
</div>

<div class="ops-legend">
  <span class="ops-legend-item"><span class="st-badge st-ok"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>Managed</span>
  <span class="ops-legend-item"><span class="st-badge st-mid"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><path d="M4 12 Q 8 6.5 12 12 T 20 12"/></svg></span>Shared / partial</span>
  <span class="ops-legend-item"><span class="st-badge st-no"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg></span>Manual / on you</span>
</div>

<!--
- managed cloud is not zero ops
- real delta: lower infra layers, cross-provider DR, KMS/IAM, vendor SLA
-->

---

# Compliance &amp; Sovereignty

<div class="vs-grid text-only">
  <div class="vs-card">
    <div class="vs-head">
      <span class="vs-head-title">Pros</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>EU providers (no US CLOUD Act exposure)</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Clean EU residency for GDPR &amp; Schrems II</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>ISO 27001 datacenters &amp; full key custody</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>GitOps PR history as a change audit trail</li>
    </ul>
  </div>

  <div class="vs-card self">
    <div class="vs-head">
      <span class="vs-head-title">Cons</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>No inherited SOC 2 / HIPAA / PCI on DB &amp; S3</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>You evidence encryption, patches &amp; DR drills</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>Fewer turnkey Vanta / Drata integrations</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>More explaining in enterprise questionnaires</li>
    </ul>
  </div>
</div>

<!--
- EU providers avoid US CLOUD Act friction
- trade-off: DB and storage layers move into your audit scope
-->

---

# AI &amp; GitOps

<div class="screenshot-wrap">
  <img src="assets/ai-gitops.jpg" alt="Robot running toward PROD button stopped by an engineer behind a GIT PR ONLY barrier" />
</div>

<!--
- declarative Git repo + mainstream CNCF docs work well with AI
- strict boundary: PRs and validation only, no direct cluster access
- accelerates understanding, amplifies gaps if you lack it
-->

---

# Our prod bill

<div class="bill-meta">Actual Nov 2026 bill • 16 ARM64 nodes (138 vCPU, 276 GB RAM) • 3.5 TB volumes + 1.1 TB S3</div>

<div class="bill-card">
  <div class="bill-row head">
    <span>Line item</span>
    <span class="bill-num num-self">Hetzner (actual)</span>
    <span class="bill-num">AWS (Frankfurt)</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">Control plane <span>3x CAX21 + backups vs. EKS</span></span>
    <span class="bill-num num-self">€29</span>
    <span class="bill-num">€68</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">Worker fleet <span>124 ARM vCPU vs. Graviton c7g + gp3</span></span>
    <span class="bill-num num-self">€297</span>
    <span class="bill-num">€3,117</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">HA PostgreSQL <span>CNPG in-cluster vs. RDS Multi-AZ</span></span>
    <span class="bill-num num-zero">included</span>
    <span class="bill-num">€550</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">Block &amp; object storage <span>3.5 TB CSI + S3 vs. EBS + S3 + 1 TB</span></span>
    <span class="bill-num num-self">€207</span>
    <span class="bill-num">€274</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">Load balancers &amp; NAT <span>2x LB11 + CAX11 vs. ALB + NAT GW</span></span>
    <span class="bill-num num-self">€20</span>
    <span class="bill-num">€103</span>
  </div>
  <div class="bill-row">
    <span class="bill-item">Observability <span>LGTM in-cluster vs. CloudWatch</span></span>
    <span class="bill-num num-zero">included</span>
    <span class="bill-num">€120</span>
  </div>
  <div class="bill-row total">
    <span class="bill-item">Monthly total <span>(~€6.6k/yr vs. ~€50.8k/yr)</span></span>
    <span class="bill-num num-self">€553 / mo</span>
    <span class="bill-num">€4,232 / mo</span>
  </div>
</div>

<div class="bill-summary">
  <div><strong>7.7x cheaper</strong> • ~€44k / yr saved</div>
  <span class="sub-note">With 1-yr AWS Savings Plans: ~€3,155/mo (5.7x)</span>
</div>

<!--
- AWS Frankfurt Graviton c7g comparison (1 USD = €0.935)
- removes 1x c7g.4xlarge to credit AWS for offloading RDS and S3
- conservative 1x RDS Multi-AZ + 1 TB egress + CloudWatch
- still ~5.7x with 1-yr AWS Savings Plans
-->

---

# When does self-hosting make sense?

<div class="msg-stack" style="gap: 16px; margin-top: 0.55em;">
  <div class="msg-card" style="padding: 18px 26px;">
    <div class="msg-id">
      <div class="choice-logos">
        <img src="assets/logos/aws.svg" alt="AWS" />
        <img src="assets/logos/gcp.svg" alt="GCP" />
        <img src="assets/logos/azure.svg" alt="Azure" />
      </div>
      <strong style="font-family: var(--font-display); font-size: 0.94em; color: var(--ink);">Tier 1 Hyperscalers</strong>
      <span class="msg-equiv">Stay managed</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Global multi-region scale, strict compliance (HIPAA / FedRAMP) or credits</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Small team without Linux / K8s experience optimizing for speed</li>
    </ul>
  </div>

  <div class="msg-card" style="padding: 18px 26px;">
    <div class="msg-id">
      <div class="choice-logos">
        <img src="assets/logos/ovhcloud.svg" alt="OVHcloud" />
        <img src="assets/logos/scaleway.svg" alt="Scaleway" />
      </div>
      <strong style="font-family: var(--font-display); font-size: 0.94em; color: var(--ink);">Tier 2 Managed EU</strong>
      <span class="msg-equiv">Middle ground</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>EU data sovereignty &amp; predictable egress with managed K8s &amp; Postgres</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Great fit when you want lower bills without owning control planes</li>
    </ul>
  </div>

  <div class="msg-card fav" style="padding: 18px 26px;">
    <div class="msg-id">
      <div class="choice-logos">
        <img src="assets/logos/hetzner.svg" alt="Hetzner" />
      </div>
      <strong style="font-family: var(--font-display); font-size: 0.94em; color: var(--ink);">Self-hosted Cloud</strong>
      <span class="msg-equiv">Own your stack</span>
    </div>
    <ul class="card-list">
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Steady compute &amp; growing data volumes where egress burns budget</li>
      <li><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>Engineers comfortable with Linux, K8s &amp; GitOps wanting 5x to 8x value</li>
    </ul>
  </div>
</div>

---

<!-- _paginate: false -->
# Thanks! Questions?

<div class="qa-grid">
  <div class="qa-left">
    <img class="qa-promo" src="assets/a-evergreen-bow-v2.png" alt="Beetl early access promo: 3x the limits of a normal trial" />
    <div class="qa-contact">
      <img src="assets/beetl-logo.svg" alt="beetl.io" />
      <strong>Michele Vigilante</strong>
      <span class="dot">•</span>
      <span>beetl.io</span>
      <span class="dot">•</span>
      <span>@vigimite</span>
    </div>
  </div>
  <div class="qr-card">
    <img src="assets/Beetl_Early_Access_QR-Code.png" alt="QR code for Beetl early access" />
    <span class="qr-caption">Beetl Early Access</span>
  </div>
</div>
