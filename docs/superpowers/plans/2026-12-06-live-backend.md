# Live HashVault and SQLite worker history

The user approved the reviewed UI and asked for a live HashVault backend with persistent local worker history. The [API field reference](../../../HASHVAULT-API.md) defines source fields. The [UI model contract](../../../ARCHITECTURE.md#persistent-worker-history) defines membership and history.

1. Implement the SQLite history store with an isolated OpenCode task. Key observations by wallet, mining mode, worker name, and polling time. Record gaps separately and verify retention on reopen and retry.
2. Implement the documented wallet statistics and period chart requests with independent response validation, bounded requests, and a background refresh worker. Accept reported offline rows. Replace a roster only when its section is complete.
3. Connect the live dashboard through the same UI inputs as the demo, with a user-supplied wallet identifier and a local SQLite path. Keep the in-memory current roster and the archived identities independent of each other. Keep startup and keyboard input responsive during collection.
4. Verify the live provider shapes and data path with a temporary database. Verify offline, stale, omission, empty and restart through a deterministic HTTP sequence, SQLite, and rendered Overview and Worker History.
