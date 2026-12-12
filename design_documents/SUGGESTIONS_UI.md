# Specification: Reviewing Suggestions and Flags (User Interface)

**Status:** Draft specification, 2026-12-12, split from `PARAMETRIC_MODULES.md`. Companion to `PARAMETRIC_MODULES.md`, `DUPLICATION_ENGINE.md`, and `PARAMETRIC_MEP.md`.

## 1. Reviewing suggestions and flags (user-interface convention)

Duplication, fitting, code confirmation, and flow modeling (`DUPLICATION_ENGINE.md` §2,
`DUPLICATION_ENGINE.md` §3, `PARAMETRIC_MEP.md` §2) generate suggestions the user must review — a fit to
accept, a code violation to fix, a pipe to upsize. One convention
covers all of them: **a banner at the bottom of the 3D window**, in the
spirit of the existing results-explorer banner (the model has changed
since the analysis) and complementing the docked Issues pane and the
status bar.

- **Banner appears, work continues.** When a suggestion becomes
  available the banner shows a one-line summary — what was found,
  where, and that a fix is suggested — without a modal dialog
  interrupting modeling. Example: "Supply main to the Level 3 rooms
  underflows by 0.42 m³/s — a larger main is suggested. [Review]
  [Dismiss]". Severity is carried by text label as well as color.
- **Review brings up the suggested improvement.** Review expands the
  suggestion in place (or opens its detail): the evidence (required
  vs. available, the violating heads/copies/segments), the
  alternatives (`DUPLICATION_ENGINE.md` §2 fit choices, `PARAMETRIC_MEP.md` §2 sizing suggestions, code-fix
  options), and each alternative's predicted effect. The affected
  elements are selected/highlighted in the 3D view so the user sees
  what will change, then [Apply] applies the chosen improvement
  (storing it in the recipe, `DUPLICATION_ENGINE.md` §2/`PARAMETRIC_MEP.md` §2) or [Later] leaves it pending.
- **Dismiss hides the banner, not the flag.** Dismissing closes the
  banner for that suggestion; the underlying flag remains counted in
  the status bar (e.g. "2 suggestions"), which reopens the list. A
  suggestion that recurs after a model edit reappears in the banner.
  Applying a suggestion clears it and surfaces the next queued one.
- **Queue, by severity.** Simultaneous suggestions queue rather than
  stacking dialogs: the banner shows the most important first
  (model errors — e.g. a copy exceeding its space beyond tolerance,
  `DUPLICATION_ENGINE.md` §2 — then code violations, then underflows,
  then fit warnings/remainders, as a working order) with a "+N more"
  count; Review lists the whole queue.
- **Persistent, not nagging:** suggestions are recomputed as the model
  changes; resolved ones disappear, outstanding ones stay listed in
  the status bar count until applied or fixed by editing. Hard errors
  keep the existing modal error path — the banner is only for
  reviewable suggestions and flags.

## 2. Open questions

- Suggestions banner (§1): what severity order queues the banner, and
  is a dismissal remembered per session, per project, or until the
  model next changes the suggestion?
