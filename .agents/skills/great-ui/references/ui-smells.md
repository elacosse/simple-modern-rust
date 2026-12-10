# LLM UI Smells Reference

Consult this reference when auditing an existing interface or resolving
borderline design decisions.

## Why LLMs Emit UI Slop

1. **Distributional Convergence (The Statistical Mean):**
   Unconstrained generation picks the highest-probability patterns from
   2019–2024 Tailwind, Dribbble, and SaaS templates: indigo/purple gradients,
   rounded bordered cards, Inter font, and 3-column feature grids.
2. **The RLHF Flamboyance Trap:**
   Quick visual evaluation rewards flashy, dense-looking output over quiet
   restraint, pushing models toward decorative badges, ambient motion, and
   marketing slogans.
3. **Context Leakage:**
   Models blur developer instructions with user-facing content, printing
   architecture notes, internal field names, or prompt constraints onto the
   screen.

---

## Taxonomy of the 8 Smells

### 1. Monospace "Eyebrows" & Tactical Furniture
- **Smell:** Tiny, uppercase, wide-tracked monospace tags stamped above every
  heading or panel: `01 — FUNCTION, NOT FORM // ACTIVE | 37 UNITS` or
  `// SYSTEM STATUS: OPTIMAL`.
- **Cause:** Decorative cargo-culting to make a plain container look
  "technical" or "structured."
- **Fix:** Delete the eyebrow. Let the actual heading (`Project Settings`)
  carry the section alone.

### 2. Context Leakage in Copy & Headers
- **Smell:** User-facing text explains backend internals, prompt rules, or
  database schema:
  - *"Built with Hugo. Written from Neovim."*
  - *"All files processed locally in your browser for privacy."* (on an
    internal utility)
  - *"One campus. One app."* (leaking an executive brief)
  - *"Real services, no mocks."* (in descriptions or UI text)
  - *"Your upload is in the queue."* / *"Not processed yet."* (server state
    instead of user state)
  - `[Save 3 contacts as known people]` (exposing `relation: known`)
- **Cause:** Failing to separate developer context from user needs.
- **Fix:** Read every visible string as the end user. Remove any detail the
  user does not need in order to complete their task.

### 3. Pulsing Badges & Fake Telemetry
- **Smell:** Pulsing neon dots or status pills next to static or perpetual
  states:
  - `ACTIVE` on a profile that is always active while signed in.
  - `VERIFIED` next to an internal system logo.
  - `LIVE`, `SYNCED`, or `SYSTEM READY` on static pages.
- **Cause:** Imitating simulated SaaS hero dashboards.
- **Fix:** Show badges only for **exceptional or changing states**
  (`DISCONNECTED`, `ERROR`, `SYNCING (3 items left)`). Never animate a badge
  unless work is actively in flight.

### 4. Generic Purple / Aurora Monoculture
- **Smell:** Unprovoked `#6366f1` / `#8b5cf6` indigo/violet buttons, 135-degree
  diagonal gradients, and blurred "aurora" background blobs.
- **Cause:** Over-representation in modern component templates.
- **Fix:** Use high-contrast neutrals paired with one deliberate,
  brand-appropriate accent color. Prefer solid colors over gradients.

### 5. "Fingernail" Cards & Card Inception
- **Smell:** Curved notch or pill tabs protruding from card top edges
  ("fingernails"), cards nested inside cards, or wrapping every item in
  `border border-slate-200 rounded-xl p-4 shadow-sm` inside a uniform
  `repeat(auto-fit, minmax(280px, 1fr))` grid.
- **Cause:** Using borders as a crutch instead of whitespace and typographic
  hierarchy.
- **Fix:** Separate regions with spacing, alignment, divider rules, and type
  scale. Make the primary workspace large and asymmetric; keep secondary
  details compact.

### 6. Emoji & Icon Over-Decoration
- **Smell:** Prefixing headers, navigation links, and list items with emojis:
  `🚀 Fast Performance`, `✨ Smart Workflows`, `💡 Pro Tip`.
- **Cause:** Reaching for emojis as zero-dependency icons.
- **Fix:** Ban emojis in UI controls and headings. Use one consistent,
  single-weight icon family (e.g., Lucide, Phosphor, Heroicons) only where an
  icon adds functional clarity.

### 7. Performative Marketing Copy ("Study-Group Slop")
- **Smell:** Screens read like an insecure startup pitch or over-explain basic
  controls:
  - Buzzwords: *Elevate, Supercharge, Unleash, Streamline, Empower, Unlock,
    Transform*.
  - Empty formulas: *"It's not just a dashboard — it's your command center."*
  - Slogan-heavy auth screens: *"YOUR LANGUAGE SPACE — Thoughtful practice.
    Your pace. Your progress. Sign in to pick up where you left off."*
  - Redundant button hints: `[Add a reference]` *"Add a reference to something
    whose value you know, then type its value."*
  - Instruction-stuffed disabled buttons: `[Select items to import]`.
- **Cause:** Filling uncertainty about the screen's job with polished filler.
- **Fix:** Write literal, concise, human copy:
  - Bad: *"Supercharge your team's velocity with next-generation issue
    tracking."*
  - Good: *"Assign bugs, track progress, and ship updates."*
  - Bad: *"Welcome back, Alex! ✨ Ready to unleash today's potential?"*
  - Good: *"Projects"* or *"Open Tasks"*.
  - Bad: `[Add a reference]` plus an explanatory sentence.
  - Good: `[Add a known value]` with no extra sentence.

### 8. The Second-Order "Tasteful AI" Trap
- **Smell:** Over-correcting away from generic Tailwind purple into a
  predictable "indie editorial" template:
  - Warm oatmeal/cream paper background (`#FBF9F5`)
  - High-contrast serif (Fraunces, Playfair, Cormorant) + JetBrains Mono
  - Terracotta, clay, or sage green accents
  - Double slashes (`//`) on technical headings
- **Cause:** The anti-slop counter-trend has become its own statistical cliché.
- **Fix:** Match typography, density, and palette to the actual problem domain.
  An enterprise inventory tracker should not look like a 19th-century
  apothecary catalogue.

---

## Summary Rule

> **If a design choice only exists to announce that the creator knew how to
> make it, delete it.**
>
> Build tools that get out of the way. Make every pixel motivated.
