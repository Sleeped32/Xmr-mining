# HashVaultTUI handoff

M09 (live HashVault and SQLite worker history) is complete at implementation commit `54d815e`. Live wallet data, the three chart ranges, and Worker History after restart passed using a temporary SQLite database. [M09 report](milestones/M09-live-hashvault-sqlite.md)

- The user approved the M08 UI on 2026-12-06. The reviewed M08 release is `81681261c56a5bfcba29731a29b8d989e55d1b78`. [M08 approval and verification](milestones/M08-final-ui-review.md)
- Run `./scripts/check.sh` for the offline validation suite. Set `HASHVAULT_WALLET` for live collection and `HASHVAULT_HISTORY_DB` to select a database. [Live configuration](README.md#live-collection) · [Milestone roadmap](IMPLEMENTATION-PLAN.md)
