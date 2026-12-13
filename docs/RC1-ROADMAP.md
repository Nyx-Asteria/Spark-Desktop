# SPARK 1.0.0-rc.1 — Test Pass 7 roadmap

Owner approved: Test Pass 7 is the first release candidate, not another incremental preview. If physical acceptance passes, promote to 1.0.0; otherwise targeted RC2 fixes. Feature freeze after RC1. No public tag/release until acceptance.

## 1. Test Pass 6 corrections
- Critical: Brake Indicator newer version blocked in Hub with "Multiple-version coexistence not verified; preserve existing builds", while USB update succeeds. Ordinary install additive regardless of existing lock state; only explicit exact update targets can retire unlocked builds. Preserve same-version different hash, occupied filename, incomplete inventory, space and integrity blockers. Older builds protected automatically under existing historical-lock policy. Review batch/collection paths and dependency review before declaring complete.
- Seven historical SPARK-EDIT directories remain from Dec 10; new .SPARK directory and old TXN cleanup visible on Dec 12. Inspect migration and safely clean only verified completed records, preserve ambiguous/incomplete recovery data.
- Approved banner and collection row highlight; preserve. Package details: themed plus icon with Add to collection tooltip/accessibility, same eligibility rules; compact ordinary version width (vXX.XX.XX), long unusual tags can truncate with full title.
- Repository full-row highlight like Collections, preserve approved pen/trash and Refresh All.
- Contents approved; clicking recognized log filename opens viewer directly. Preserve nested theme-aware tree.
- Community linking clarification: Link existing imports, tooltip, no matching imports footer instead of popup. Normal Add field imports catalog. Canonical URL https://raw.githubusercontent.com/Nyx-Asteria/Spark-Desktop/Custom-Manifests/Spark-Repositories.json.
- Remaining physical results not assumed; continue test pass matrix.

## 2. Self-updater
Portable implementation and isolated signed Windows success/rollback regression are implemented; native run 69 passed. Silent release check, themed dialog, strict channels, publisher-signed download, explicit restart, USB shutdown reservation, helper transaction, health acknowledgement, rollback and bounded recovery/diagnostics are connected. Final helper authorization hardening passed native run 70. Phase 2 portable implementation complete; production acceptance remains pending. Installed Windows execution deferred; Debian execution and distribution markers belong to phase 5; production signing, real GUI restart and user-data preservation acceptance remain release gates. Ambiguous/missing-executable recovery is manual.

## 3. Windows distribution
Portable-first implementation complete; native run 71 passed. Owner questioned need for installer; prioritize standalone Windows x64 executable for 1.0, defer installer integration pending explicit demand. Default packaging uses portable marker, canonical filename and checksum. Optional NSIS scaffold retained but not a release requirement; not validated. Verify portable packaging, metadata, WebView2 prerequisites, app-data preservation and signed GUI update during RC acceptance. See WINDOWS-DISTRIBUTION.md.

## 4. Package signature and trust
Implementation complete. Spark detects signature material in exact package ZIPs, treats test-signed and release-signed packages equally, and warns before transferring packages missing signature material. HMG-API owns signature validity and author trust. Existing integrity blockers remain mandatory. Mixed-batch and one-shot acknowledgement regressions passed (native 49169251589; frontend 49169189238). No author-key store or new manifest fields. See PACKAGE-TRUST.md.

## 5. Debian/Linux
Implementation complete subject to packaging and physical acceptance. Explicit Debian amd64 marker and isolated .deb builder, desktop launcher/icon, derived library dependencies, manual packaging validation workflow, conservative mounted USB discovery, verified update download and non-overwriting export for manual package-manager installation. Native USB discovery 49169569816, native export regression 49169979403 and frontend updater dialog 49170042933 passed. No automatic elevation, mounting or package-managed executable replacement. Actual Debian package build, APT dependency resolution, exFAT and desktop runtime acceptance remain open. See DEBIAN-DISTRIBUTION.md. Cargo lockfile committed; locked native validation 49172008221 passed. Signed candidate workflow staged; actual execution remains a gate.

## 6. Branding/documentation/release regression
Implementation complete; candidate execution and physical acceptance pending. Version/title, branding, public README and guides, manifest docs and issue templates updated. Four-theme regression 49170770170, native version 49170949053, frontend version contract 49171034857 and locked native regression 49172008221 passed. Manual signed candidate workflow builds both platforms from one source commit without publishing. Replace development screenshots with actual RC screenshots after acceptance. See TEST-PASS-7-ACCEPTANCE.md.

## 7. RC1 physical acceptance
Use exact candidate and checksums. Recheck pass 6 failures and all new release features. Promote only after owner approval. After RC1 testing, audit and meaningfully consolidate commits, preserve original history and exact tested source, and establish a frozen 1.0 branch at the final stable release commit. No history rewrite before acceptance; stable artifacts must be rebuilt and signed for 1.0.0.

## Deferred 1.1
Manifest-defined diagnostics, package manifest extensions and additional features.
