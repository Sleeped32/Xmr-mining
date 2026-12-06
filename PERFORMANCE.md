# Performance and stability

The target is a local dashboard running in Kitty under Sway on the user's Arch Linux laptop. The goals are low idle CPU use, bounded memory, readable redraws during input and resize, and reliable terminal restoration.

## Rendering and resource risks

- Redraw in response to visible changes and choose an update cadence that suits the data and interactions. Check that idle event handling can block or wait efficiently.
- Measure chart generation and terminal graphics transfers. Reuse output when inputs allow it, and bound sample and image sizes to the viewport and time range.
- Track memory through repeated updates, chart range changes, and resizes. Watch for retained sample buffers, generated images, and unnecessary allocation during render.
- Validate terminal mode cleanup after normal quit and handled failures when the interactive shell exists.

## Measurement plan

Use a release build and repeatable demo scenarios at documented terminal sizes. Record the commit, Rust toolchain, Kitty version, terminal dimensions, sample counts, scenario duration, and measurement commands. Compare idle, steady updates, resize, and rapid interaction. Record CPU time, RSS, and frame or input latency as appropriate, and include the baseline and observed variation when comparing changes.

M00 verified the CLI startup and exit. Performance measurements will start when there is an interactive workload to test.

## M01 renderer review plan

The M01 mockups establish cell budgets. They record no application rendering or resource benchmarks. The default rendering path remains a Ratatui cell frame. M04 will compare that chart against one bounded Kitty graphics placement on the same demo series and the same viewport. Check idle redraws, update and resize work, image transfer count and bytes, and loss of a graphics capability. Retain the cell chart if Kitty rendering cannot clear placements reliably or produces no clear visual benefit.

Use a consistent demo time and capture at least 136 × 36, 104 × 28, 80 × 24, and the 64 × 20 minimum. Exercise large and sparse histories, rapid resizes across profile boundaries, plot/inspector transitions, and exit after startup failure. Record render duration and output bytes for identical scenarios with the cell path and the experimental graphics path. Compare available exact data readouts and terminal restoration as well as speed. [Visual design](UI-DESIGN.md) and [rendering contract](ARCHITECTURE.md#kitty-rendering)

### Refined Kitty design

The revised mockups demonstrate two-row Kitty text and one antialiased chart placement. During implementation, measure the terminal bytes and redraw cost for both enhancements, including narrow windows and returning from an overlay. Test a worker dropping from the reported roster while its history view is open. The live list changes immediately on the fresh complete response, while the historical chart still displays its stored points.

## M02 shell

M02 redraws on input that changes state and on resize. The event loop batches up to 16 inputs before repainting and checks termination signals while idle. The shell has no periodic frame refresh. Kitty screenshots and PTY transition tests validate the terminal behaviour. Application resource benchmarks remain scheduled for M07.

## M04 chart rendering

The cell and Kitty paths reduce the series into time buckets sized to the plot, retaining extrema and gaps. The Kitty adapter caps the raster at one million pixels, keeps a single app-owned image, and reuses equal plot input and cell geometry. Cursor changes currently regenerate the raster. The M04 checks exercise placements and cleanup through range changes, overlays, resize, and quit. Quantitative resource measurements and cursor redraw profiling remain scheduled for M07.
