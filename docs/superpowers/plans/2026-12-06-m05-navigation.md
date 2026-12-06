# M05 navigation and interactions implementation plan

**Goal** Complete the keyboard workflows for the current worker list and the local archive.

**Spec** [Keyboard contract](../../../UI-DESIGN.md#keyboard-and-state) and [M05 acceptance](../../../IMPLEMENTATION-PLAN.md).

1. Add failing interaction tests for editing, applying, cancelling and clearing filters, and for opening an omitted worker through the archive. Include a filtered-out current selection and an unavailable current roster with prior observations.
2. Implement filter and selection state in `src/app.rs`. Keep applied queries per mining mode and list. Keep Overview independent of Workers filtering. Make `h` select the current worker in local history and reveal a target hidden by a filter.
3. Render the filter editor and zero-match states in `src/ui/`. Use the same catalogue on the wide rail and in a scrollable compact picker. Preserve the catalogue pane and draft through resize. Keep archive access independent of the current roster response.
4. Verify the real keyboard workflow in a PTY and in Kitty at wide, compact, stacked, and below-minimum sizes, then record evidence and hand off at M05.
