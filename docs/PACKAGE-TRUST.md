# Package signature presence — RC1

Spark Desktop is a package distribution utility, not the HMG-API installation engine. Per owner direction (2026-12-13), author keys, publisher trust and cryptographic package signature validation remain HMG-API responsibilities. Spark's separately signed application updater is unaffected.

## Policy

- Existing archive structure, exact identity, version, size, CRC, SHA-256 and transaction checks remain mandatory. Integrity failures, unsafe paths and destination conflicts remain hard blockers.
- Inspect the exact inner package ZIP (not a wrapper or repository claim) for nonempty HMG-API manifest and signature members at the expected package root. Presence is not authenticity, validity or vehicle compatibility.
- Normal transfers with signature material require no additional trust prompt. Missing or incomplete signature material requires an explicit, nonpersistent acknowledgement bound to the exact reviewed transaction; users can continue with unsigned packages.
- Recovery uses the same policy, checks persisted exact package bytes, and retains existing recovery safeguards.
- No new manifest fields, author-key management, trust store or dependency on the upstream catalog. Do not represent presence as cryptographic verification.

## Implementation and validation

25582e3 adds bounded signature presence detection and regression fixtures (unsigned, missing/empty metadata, present but unverified signature, prefixed framework and misleading nested entries).
6704ac5 connects presence detection to fresh and resumed transaction reviews and native one-shot acknowledgement enforcement.
f41e15d switches the frontend warning to missing signature material only; 38a812e updates the frontend integration assertion.

Frontend run 49168866957 passed. Native runs 49168779523 and 49168847868 were still running at inspection. Phase closure requires native results and final review of warning wording and all execution paths. No physical build or release dispatched.
