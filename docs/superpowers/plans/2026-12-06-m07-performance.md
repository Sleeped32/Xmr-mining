# M07 performance and stability implementation plan

**Goal** Measure the offline release build, address verified redraw cost, and exercise terminal restoration.

**Spec** [Performance measurement plan](../../../PERFORMANCE.md) and [M07 acceptance](../../../IMPLEMENTATION-PLAN.md).

1. Build the M06 release baseline. Measure a repeatable PTY workload in native-protocol and forced-cell modes. Track CPU, RSS, output bytes, placement counts, and time to the last output read under the harness.
2. Use cursor traffic and timing to choose the change. Establish that the same chart data and geometry can retain a base placement while the focused sample changes. Verify owned image cleanup and the full cell fallback.
3. Rebuild the release and repeat the same measurement. Exercise real Kitty at wide and compact sizes, including rapid resizes, overlays, chart ranges, sparse worker history, and normal and signalled exits.
4. Record runnable commands, observed variation, measurement boundaries, and accepted results. Update the milestone report and hand off at M07.
