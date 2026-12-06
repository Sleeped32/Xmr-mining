# UI objectives and references

HashVaultTUI targets Kitty under Sway on Arch Linux, with a keyboard-first dashboard suited to a laptop. Aim for legible mining data at a glance, clear worker and connection states, and practical use of terminal space at multiple sizes.

## Supplied design references

All four supplied PNGs are available. Repository filenames follow the attachment order and extend the foundation brief's naming convention to a fourth image.

| Reference | Attachment | Visual ideas to consider in M01 |
| --- | --- | --- |
| [Image 1](references/image.png) | Image #1, 1672 × 941 | High-density overview with metric cards, a broad chart, and a full-width worker table. |
| [Image 2](references/image%281%29.png) | Image #2, 1754 × 896 | Wide wallet and chart workspace with a distinct worker and system column. |
| [Image 3](references/image%282%29.png) | Image #3, 1716 × 916 | Prominent hashrate metric, compact pool and network panels, and a selectable worker table. |
| [Image 4](references/image%283%29.png) | Image #4, 1672 × 941 | Persistent sidebar, alerts rail, and compact shares and earnings panels. |

M01 will consider all four references on equal footing and explore original layouts for the target terminal. The screenshots are visual references. Use the [API reference](HASHVAULT-API.md) to determine the provenance and availability of a proposed metric. For example, wallet and worker hashrates have API examples, a session timeline requires local sampling, and hardware temperature and power require another source.

## Design work for M01

Define layout and density, component styling, keyboard navigation, chart ranges and rendering, and the behaviour at smaller terminal sizes. Explore a hierarchy that makes selection, time range, data freshness, and worker state clear. Use text or shape alongside colour for important states. Evaluate whether Kitty graphics improve readability and responsiveness, and document the rendering and resource tradeoffs in [PERFORMANCE.md](PERFORMANCE.md).
