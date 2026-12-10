---
name: great-ui
description: >-
  Build, refactor, or audit user interfaces with functional restraint and
  motivated visual design. Use whenever creating, styling, or reviewing web
  pages, app screens, components, dashboards, forms, or UI microcopy so the
  result avoids generic LLM UI slop and unmotivated visual flourish.
---

# Great UI

Design and build restrained, human-grade interfaces where every visual, motion,
and copy choice earns its place.

## Core Principle: The Motivated Move

In cinema, every camera move exists to follow something important to the story
or orient the viewer; an unmotivated move is just the director showing off. In
UI design, layout, styling, animation, and copy exist solely to **orient the
user, communicate state, and reduce cognitive friction**.

> **Decision test:** Ask, *"Does this element help the user understand what the
> tool does, where they are, what changed, or what to do next?"* If the answer
> is no, delete it.

### Why These Rules Matter

Models drift toward UI slop for three predictable reasons—keep them in mind
when making judgment calls:

1. **Statistical averaging:** Unconstrained generation converges on 2019–2024
   template clichés (purple gradients, rounded card grids, ambient blurs).
2. **Performative polish:** Adding badges, slogans, and decorative metadata
   makes a screen look "complete" at a glance while adding cognitive noise.
3. **Context leakage:** Prompt instructions, stack details, and internal data
   models bleed into user-facing headers, hints, and button labels.

For the full 8-smell taxonomy with concrete before/after examples, read
[references/ui-smells.md](./references/ui-smells.md).

## Workflow

### 1. Ground the Interface in Domain and Task

Before writing markup or styles:

- Inspect existing styles, tokens, typography, and component patterns in the
  repository and match them unless the user asks for a redesign.
- Identify the single primary task on the screen and give it clear visual
  priority (asymmetric sizing, direct entry points, uncluttered workspace).
- Choose a visual language that fits the actual domain and medium. Avoid both
  the generic indigo/violet SaaS look **and** the second-order "tasteful AI"
  cliché (warm oatmeal `#FBF9F5` background + high-contrast editorial serif +
  terracotta/sage + `//` headings) unless the domain genuinely calls for it.

### 2. Apply Motivated Constraints While Building

- **Layout & Hierarchy:** Separate content with whitespace, alignment,
  typographic scale, and subtle divider rules first. Do not wrap every group in
  a bordered, shadowed card (`rounded-xl border shadow-sm`) or nest cards
  inside cards. Avoid decorative "fingernail" notch tabs on card edges.
- **Color & Surface:** Use high-contrast neutrals with one deliberate,
  domain-appropriate accent color. Prefer flat, solid fills over diagonal
  gradients, glassmorphism blur filters, or ambient background aurora blobs.
- **Headers & Labels:** Let clear headings stand on their own. Do not stamp
  monospace uppercase "eyebrows" (`01 — CONFIGURATION // ACTIVE`) above
  sections unless displaying genuine terminal output or real identifiers.
- **State & Telemetry:** Reserve badges and status pills for **exceptional,
  dynamic, or non-default states** (e.g., `DISCONNECTED`, `ERROR`,
  `SYNCING (3 left)`). Do not display perpetual normal states (`ACTIVE`,
  `VERIFIED`, `SYSTEM READY`). Animate a status indicator only for an active,
  in-flight process.
- **Copy & Microcopy:**
  - Write literal, plain-spoken nouns and verbs describing the user's task.
  - Strip prompt/architecture leakage: never expose build tools, browser
    storage details, client briefs, internal database field names, or backend
    queue states unless the user must act on them.
  - Cut performative marketing copy (*Elevate, Supercharge, Unleash,
    Streamline, Empower, Unlock, Transform*, multi-slogan login walls, or
    "It's not just X — it's Y").
  - Do not add explanatory sentences next to self-explanatory buttons; fix the
    button label instead. Do not turn a disabled button label into an
    instruction sentence.
- **Iconography & Motion:**
  - Never use emojis (`🚀`, `✨`, `💡`) in UI controls, nav items, or headings.
  - Use icons from one consistent, single-weight icon set only when the icon
    improves scanability or replaces text cleanly.
  - Animate only to explain spatial transitions, feedback, or in-flight work.
    Avoid scroll parallax, ambient floating/pulsing effects, and animated
    gradient borders.

### 3. Run the Filmmaker's Audit Before Handoff

Before finishing any new screen, component, or UI refactor, audit every
visible element against this table and delete or simplify any red flag:

| Check | Pass Condition | Red Flag |
| :--- | :--- | :--- |
| **Motivation** | Every animation, gradient, and border communicates state or hierarchy. | Kept because "it looked too plain without it." |
| **Eyebrows** | Monospace tags/numbers appear only for genuine terminal output or real IDs. | `01 // OVERVIEW - ACTIVE` above an H2. |
| **Telemetry** | Badges appear only for dynamic, critical, or non-default states. | Pulsing dots on static items; `Verified` on internal apps. |
| **Leakage** | Copy speaks to the user's task, never the tech stack, schema, or prompt. | *"Processed locally in browser"* or *"Built with React"*. |
| **Copy Voice** | Direct, literal, functional nouns and verbs. | *Elevate, Unleash, Supercharge, Seamless, Empower*. |
| **Containers** | Whitespace and type scale structure the layout. | Uniform grid of identical bordered cards or nested cards. |
| **Iconography** | Consistent single-weight icons with functional meaning. | Emojis (`✨`, `🚀`, `🔥`) prefixing headers or buttons. |

When auditing an existing interface, report each concrete smell with its file
and line, explain why it is unmotivated, and replace or remove it directly.
