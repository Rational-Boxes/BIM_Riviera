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
  the status bar (e.g. "2 suggestions"), which reopens the list.
  Applying a suggestion clears it and surfaces the next queued one.
- **The alert returns only for something new — decided (owner,
  2026-12-15).** A dismissed item stays out of the banner until there
  is a new issue to tell the user about. Recomputing the model and
  finding the same flag again does not bring it back. It returns when
  the issue is new: a flag that was not present before (including one
  that was resolved and has since recurred), or a dismissed flag whose
  substance has changed — a higher severity, more elements, copies or
  heads affected, or a larger shortfall. The dismissal is stored with
  the model, so it holds across sessions and for other users of the
  same project, and it is always visible in the status-bar list.
- **Queue, by severity — decided (owner, 2026-12-15).** Simultaneous
  suggestions queue rather than stacking dialogs, most important
  first, in this order: (1) model errors (e.g. a copy exceeding its
  space beyond tolerance, `DUPLICATION_ENGINE.md` §2), (2) code
  violations, (3) underflows, (4) fit warnings/remainders. Advisories
  follow after these. Within a severity, the newest item comes first.
  Review lists the whole queue in the same order.
- **Color-coded items — decided (owner, 2026-12-15).** Every item is
  color-coded by severity (model error, code violation, underflow,
  fit warning/remainder, advisory), and the same color marks the item
  in the review list, the status-bar count and the 3D highlight of
  its affected elements. Color never carries meaning alone: each item
  also shows its severity label and an icon/shape, so it reads for
  color-blind users and in grayscale, and the palette follows the
  active theme with sufficient contrast in light and dark.
- **A row of alert items when there are several — decided (owner,
  2026-12-15).** With one suggestion the banner shows its one-line
  summary with [Review] [Dismiss]. With more than one, the banner
  becomes a row of compact, color-coded alert items, one per
  suggestion, ordered by severity (most important at the left): each
  shows its severity label/icon and a short title, opens its own
  review on click, and has its own dismiss. Items that do not fit the
  window's width collapse into a trailing "+N more" item that opens
  the full list. Identical items (the same flag on many copies) group
  into one item with a count rather than repeating.
- **Persistent, not nagging:** suggestions are recomputed as the model
  changes; resolved ones disappear, outstanding ones stay listed in
  the status bar count until applied or fixed by editing. Hard errors
  keep the existing modal error path — the banner is only for
  reviewable suggestions and flags.

## 1a. Build status

First build 2026-12-15 (`DUPLICATION_ENGINE.md` §6 phase 4):

- **Built:** the service and its commands (`suggestions.list`, `.dismiss`,
  `.apply`); the severity order and newest-first ordering; dismissals
  stored with the model that return when there is something new; the
  banner under the views (one line, or a row of colour-coded items with a
  severity word and mark, folding into "+N more"); Review (evidence,
  elements selected, remedies with effects, applied in one undo step);
  and View › Suggestions for the whole list. The banner is rebuilt
  whenever the model changes. Sources: unit arrays (fits, overruns) and
  planar arrays (copies partly outside with no policy chosen; fits per
  axis); the fire code basis (no basis while grids exist, and spaces
  whose hazard class the basis lacks: model errors, the basis's classes
  as remedies); and sprinkler grids (code violations quoting the clause,
  source and confidence; fixed-spacing fits; grids laid out to another
  basis, as advisories; remedies: lay out to the code, even the spacing).
- **Not yet:** the 3D highlight drawn in the item's colour (Review
  selects the elements, so they show in the selection colour); the
  status-bar count as a clickable control (the count is shown as status
  text); the per-case precision override in review; flow underflows and
  other sources beyond the duplication engine and fire suppression.

## 2. Open questions

- Suggestions banner (§1) — color coding and the multi-item row are
  **decided** (owner, 2026-12-15), as is dismissal: a dismissed alert
  returns only when there is a new issue to inform the user about.
- Severity order — **decided** (owner, 2026-12-15): model errors, code
  violations, underflows, fit warnings (§1).

No questions remain open in this specification.
