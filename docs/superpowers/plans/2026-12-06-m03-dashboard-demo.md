# M03 dashboard and live-derived fixture plan

**Goal** Populate the three M02 routes with the data supported by the wallet endpoint, plus deterministic replay of worker states.

**Spec** [M03 milestone](../../../IMPLEMENTATION-PLAN.md), [visual design](../../../UI-DESIGN.md), and [API reference](../../../HASHVAULT-API.md).

1. Capture the authorised HashVault wallet statistics request outside the app and retain its display fields with fixture-local worker aliases. Keep the offline startup view anchored to the captured response.
2. Introduce typed rate, balance, roster, and recorded-observation data. Test actual values, known zeroes, missing values, and the difference between a complete empty response and an absent response. Keep older observations when current-roster membership changes.
3. Render Overview, Workers and History components. Provide identity-based selection and scrolling, wallet details, and an explicit replay key. Test and label the actual capture versus simulated worker states.
4. Verify the binary in Kitty and Linux PTYs, check the fixture for shipped identifiers, and record the result at the M03 handoff. Keep plot drawing and advanced Kitty graphics with M04.
