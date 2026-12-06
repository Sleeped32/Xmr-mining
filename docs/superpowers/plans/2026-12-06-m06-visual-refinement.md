# M06 visual refinement implementation plan

**Goal** Bring the existing three routes closer to the visual design and improve readability at the minimum size.

**Design** [Reference images and terminal design](../../../UI-DESIGN.md). Use the four references for headline hierarchy, plot and ledger density, selected-row visibility, and worker-state grouping. The offline fixtures and supported metrics define the content.

1. Add test-buffer checks for two visible stale rows, scroll position, and retained focus at 64 × 20. Recover space by moving roster status into the title at the minimum. Use zebra rows and labelled status marks. Group worker inspector fields and clarify ledger values.
2. Condense the Overview shelf and allocate more plot room for small rosters and more table room for dense rosters. Use a detected, two-row Kitty current-rate headline with ordinary text underneath in the frame model. Test the probe and keep the headline clear of overlays and other routes.
3. Compare wide and minimum renders in Kitty, verify empty and unavailable states, both focus targets, dense scrolling, and shrink/restore recovery. Save screenshots, record results, and write the M06 handoff before starting M07.
