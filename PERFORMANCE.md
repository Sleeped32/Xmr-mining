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
