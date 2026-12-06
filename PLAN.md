# HashVaultTUI project plan

Build a polished local dashboard for a Monero miner using HashVault, with useful wallet, worker, pool, and historical views where the data supports them. Once production collection is running, worker history will also cover locally recorded workers that HashVault has stopped reporting. The dashboard should feel responsive on the user's Arch Linux laptop with Sway, Kitty, and Zsh. Aim for clear keyboard workflows, readable charts, legible density, and low CPU and memory use.

## Development phases

1. **Foundation.** Establish a runnable Rust workspace, preserve the four design references, document API evidence, and leave a repeatable handoff for Codex and OpenCode.
2. **UI design and implementation.** Design an original terminal layout. Use realistic simulated data to develop the shell, dashboard, charts, and interactions. Refine the visual result and measure performance on the target environment.
3. **UI review.** Present a working simulated dashboard and review evidence. The user explicitly approves the UI before production backend work starts.
4. **Production integration.** After approval, validate the relevant live API contracts and plan the data client, refresh behaviour, and any storage. Connect those capabilities through UI-facing data boundaries.

## Principles and success criteria

- Keep provider facts, derived values, local measurements, and external metrics distinguishable. The [API reference](HASHVAULT-API.md) establishes the current evidence.
- Develop UI structure and reusable components as each milestone needs them. The [architecture](ARCHITECTURE.md) identifies the points where data, application state, and terminal rendering meet.
- Preserve user files, keep changes small enough to review, and record verified outcomes so either agent can continue.
- The UI phase succeeds when the user can evaluate a realistic, keyboard-operated dashboard in Kitty, including missing and offline states, and has visual, performance, and stability evidence for the approval decision.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for milestones and the [current handoff](HANDOFF.md) for the next authorised action.
