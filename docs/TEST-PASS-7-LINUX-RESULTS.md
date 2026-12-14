# SPARK 1.0.0-rc.1 — Linux physical acceptance, 2026-12-13

Owner-reported results on Emerald, Debian. 58 pass, 2 fail, 8 skip/not applicable (68 checklist items; 58/60 executed passed, after owner clarification). Additional findings reported outside checklist below. Not full release acceptance.

| Section | Pass | Fail | Skip |
|---|---:|---:|---:|
| Startup and repositories | 9 | 0 | 0 |
| Package Hub and collections | 8 | 0 | 2 |
| USB Library | 13 | 2 | 1 |
| Package signatures | 1 | 0 | 4 |
| Contents and logs | 8 | 0 | 0 |
| Appearance and usability | 12 | 0 | 0 |
| Debian-specific acceptance | 7 | 0 | 1 |

## RC2 defects
- RC1-001: Seven historical SPARK-EDIT directories remain visible on Linux. Completed TXN cleanup passed. Inspect ownership and contents; never delete ambiguous data blindly.
- RC1-002: Native Paste button reports no readable clipboard text on Linux for both manifest and repository URLs. General clipboard check passed; this is specifically the button/read path. Cause unverified.
- RC1-003: Refreshing or enabling a manifest resets repository content scroll to top on Linux. Preserve position across state updates; verify Windows too.
- RC1-004: CLOSED / not applicable. Owner confirmed Previews view intentionally removed; not a regression. Detail screenshots remain untested because no current test manifest exercises them. Icons and List passed.
- RC1-005: Initially direct Hub coexistence passed, but subsequent collection attempt reported installation could not continue; owner subsequently could not install Brake Indicator through any route and successfully used a different package. Treat as package-specific or state-dependent failure across routes, not solely collection regression. Exact blocking reason unknown. Preserve existing USB files and locks; inspect diagnostics, selected version, inventory and artifact identity before changing eligibility. Ordinary multi-package collection installation passed.
- RC1-006: Owner requests Refresh All choice: refresh pending sources only vs refresh every source. Clarify pending using existing source refresh state; preserve scroll and disabled source semantics.
- RC1-007: Owner requests a comprehensive test manifest exercising every supported 1.0 manifest feature, including screenshots. Use isolated test fixtures, not community catalog or production package claims.

## Additional passing behavior
USB removal did not immediately disable Install, but clicking Install revalidated media, showed connect-USB popup, then disabled Install. Reconnection restored Install. Preserve preflight guard and reconnection behavior; immediate removal event latency remains a minor observation.

## Skipped / remaining
Preview images and back navigation; cancel package deletion; test-signed package; unsigned warning, cancel and proceed; Debian-specific log export (general Contents/log export reported passed). Live signed updater and rollback, controlled interrupted transaction recovery, remaining Windows-specific acceptance not yet established. Owner reported all four themes, animations, scroll return from logs, direct log navigation, short/long grouping, log copy/export, USB transfer responsiveness, reconnect, lock/unlock/delete, unlocked updates, historical locking, unrelated-file preservation, source imports/linking/refresh/edit/remove, package details and changelog, collection creation/edit, non-root Linux launch and file picker passed.

No history rewrite, 1.0 branch creation or stable release until acceptance. Target RC2 fixes, not 1.1 feature expansion.

## RC1-005 — exact owner reproduction
1. Install older package version.
2. Install newer version.
3. Delete newer version.
4. Attempt to reinstall newer version through Collections: fails.
5. Attempt to reinstall newer version through Package Hub: fails.

Control: skipping step 4 appears to allow step 5 to succeed. Screenshot error: "Transaction already completed; prepare a new installation. No USB files were written." The collection path may reuse a completed transaction or leave shared installation state after failure; root cause not yet confirmed. Regression must cover both branches, repeated legitimate installs after deletion, failed collection attempts followed by Hub retry, and protection against actual completed-transaction replay. Do not weaken transaction validation or blindly delete journal records.
