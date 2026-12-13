# SPARK 1.0.0-rc.1 — Linux physical acceptance, 2026-12-13

Owner-reported results on Emerald, Debian. 58 pass, 3 fail, 7 skip (68 checklist items; 58/61 executed passed). Additional findings reported outside checklist below. Not full release acceptance.

| Section | Pass | Fail | Skip |
|---|---:|---:|---:|
| Startup and repositories | 9 | 0 | 0 |
| Package Hub and collections | 8 | 1 | 1 |
| USB Library | 13 | 2 | 1 |
| Package signatures | 1 | 0 | 4 |
| Contents and logs | 8 | 0 | 0 |
| Appearance and usability | 12 | 0 | 0 |
| Debian-specific acceptance | 7 | 0 | 1 |

## RC2 defects
- RC1-001: Seven historical SPARK-EDIT directories remain visible on Linux. Completed TXN cleanup passed. Inspect ownership and contents; never delete ambiguous data blindly.
- RC1-002: Native Paste button reports no readable clipboard text on Linux for both manifest and repository URLs. General clipboard check passed; this is specifically the button/read path. Cause unverified.
- RC1-003: Refreshing or enabling a manifest resets repository content scroll to top on Linux. Preserve position across state updates; verify Windows too.
- RC1-004: Package Hub Previews view failed; exact symptom not yet supplied. Icons and List passed.
- RC1-005: Coexistence through a collection failed; direct Hub install of newer Brake Indicator alongside locked older build passed, both versions coexist. Exact failure symptom not yet supplied. Ordinary multi-package collection installation passed. Investigate batch planning/eligibility without weakening integrity checks.

## Skipped / remaining
Preview images and back navigation; cancel package deletion; test-signed package; unsigned warning, cancel and proceed; Debian-specific log export (general Contents/log export reported passed). Live signed updater and rollback, controlled interrupted transaction recovery, remaining Windows-specific acceptance not yet established. Owner reported all four themes, animations, scroll return from logs, direct log navigation, short/long grouping, log copy/export, USB transfer responsiveness, reconnect, lock/unlock/delete, unlocked updates, historical locking, unrelated-file preservation, source imports/linking/refresh/edit/remove, package details and changelog, collection creation/edit, non-root Linux launch and file picker passed.

No history rewrite, 1.0 branch creation or stable release until acceptance. Target RC2 fixes, not 1.1 feature expansion.
