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
In progress: explicit distinction between archive integrity and publisher authenticity in transfer review. Preserve existing hard integrity/identity blockers; unauthenticated packages require explicit informed confirmation, not a blanket ban. Actual HMG-API signature format/trust roots must be verified before claiming authentication. No new Spark manifest fields for RC1. See PACKAGE-TRUST.md.

## 5. Debian/Linux
Native build and packaging, USB detection/mount/permissions and safe file operations; verify platform capabilities rather than claiming parity.

## 6. Branding/documentation/release regression
1.0.0-rc.1 version, title and branding, release-quality public README (overview, downloads/install, screenshots, feature guide, community import vs linking, manifest author docs, support/issue templates, credits/license), all themes, final native and frontend tests. Preliminary README refreshed during rename; finalize with actual RC assets and verified platform support. One physical RC build after all implementation phases; no premature public release.

## 7. RC1 physical acceptance
Use exact candidate and checksums. Recheck pass 6 failures and all new release features. Promote only after owner approval.

## Deferred 1.1
Manifest-defined diagnostics, package manifest extensions and additional features.
