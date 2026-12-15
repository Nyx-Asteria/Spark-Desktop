# SPARK Desktop 1.1.0 development roadmap

Status: RC1 preparation; branch 1.1.0 based on 1.0.0. Keep stable release branch and main unchanged during development. Preserve meaningful commits and descriptive messages. No unnecessary history rewriting.

SPARK is a framework-independent desktop companion for automotive package managers such as HMG-API and Nemesis, not an HMG-API-exclusive utility. Framework-specific behavior is selected through manifest metadata where practical.

## Phase 1 — 1.0 testing fixes
- [x] Prevent unintended text selection in popups/modal dialogs; preserve intentional selection/copy in inputs, logs, error details and other explicitly copyable content.
- [x] Fix updater false idle blocking from background operations; retain blocking for genuinely conflicting operations. Suppress flashing Windows terminal windows, show immediate check feedback, and deduplicate concurrent requests.
- [x] Extend interrupted-import recovery to Refresh All and Refresh Pending. Individual failures offer Continue Refresh (retry current), Finish Later (retain pending queue), and Skip (advance past failed repo); resume without redoing completed refreshes. Exact retry/skip persistence semantics to be verified with existing import behavior.
- [x] Frontend regression coverage and cumulative CI pass (run 49250977114).
- [ ] Native validation and physical acceptance (first RC).

- [ ] 1.1 feedback: declared package conflicts (e.g. nyx-wireless-projection vs wireless-carplay-aa on USB) should be explicit warnings with user-confirmed override, not an unconditional block. Preserve hard failures for integrity, unsafe destinations and invalid transactions. Review dependencies and conflicting package selection separately.

## Phase 2 — Manifest expansion
- [x] Approve feature scope with user: [42 approved, 7 rejected](MANIFEST-V2-DECISIONS.md).
- [x] Finalize wire format, field names, parser/editor compatibility and fixtures.
- [x] Define separate USB installer artifacts, eligibility (hasUsbInstaller concept), root extraction and installation instructions; not ordinary Package Hub artifacts.
- [x] Framework identity, compatibility and inheritance; dynamic log definitions.
- [x] Evaluate categories/tags, lifecycle, version-specific metadata, framework version requirements, attribution and other optional fields individually. No redundant head unit field: target is Gen5W_M; HMG-API/Spark target 2609xx+ firmware. Do not assume support on specific vehicles.
- [x] Document schema, examples, validation, migration and backwards compatibility. Existing versioned requires/conflicts, replaces, and framework-update are already in v1; preserve existing distribution formats and trust checks.

## Phase 2.5 — Manifest-driven Log Viewer
- [x] Discover package log categories, file rules, session types, display labels, severity mappings and export groups from manifests.
- [x] Retain only Car Report and Unknown as permanent built-in categories. Support legacy paths through manifest rules and standardized packageshortname_logs, short/long sessions and [Status]/[Warning]/[Error].
- [x] Automated log discovery, overlap handling and export selection checks (frontend 49281675568, native 49281431122).
- [ ] Physical USB acceptance at RC A; verify migrated legacy rules during Phase 3.

## Phase 3 — Community manifests
- [x] Populate categories and tags for all reviewed manifests as future discovery metadata. In 1.1, expose only framework selection (HMG-API, NEMESIS or both) using structured framework identity/compatibility; no general category or tag browsing/filtering.
- [x] Update community manifests to agreed v2 schema; split into one authoritative manifest per community-maintained repository, alongside its artwork.
- [x] Support relative manifest references and bounded directory inclusion from the catalog repository at the same ref. Maintain a generated flattened legacy catalog at the existing URL for 1.0 clients; avoid duplicate hand-maintained metadata.
- [x] Match imported repository URLs to existing community manifests automatically, rather than generate generic metadata; preserve existing user source configuration.

- [x] Final Phase 3 UI pass before GitHub authentication: render framework badges dynamically on original icons and tiles only for distinct framework editions of a package; restore Comfort base artwork references after badge renderer is ready. Match approved Comfort tile badge design. Keep separate package IDs and framework selection.
- [x] Package Hub List view: tile spans listing interior height, maintains 3:1 aspect ratio, touches top/bottom and left bounds, clipped to outer corners; preserve compact existing row density and text/control padding. Review actual sizing in RC A, including narrow windows and all themes.

- [x] Final regression audit, legacy compatibility, framework filter release-specific rules and inheritance.
- [ ] RC A live catalog import, physical layout acceptance and future relative-art legacy projection fixtures.

## Phase 4 — GitHub authentication
- [x] Optional authentication, higher rate limits, private repositories, manifests, artwork and release/installer artifacts.
- [x] GH-only authentication: install GitHub CLI on request (Winget/APT), launch its interactive login in a visible terminal, reuse GH credentials natively. No SPARK-owned login or credential store. Remember only the opt-in preference, restore on launch, anonymous fallback with warning. Disable locally without logging out GH.
- [ ] Reuse the GH setup component during Phase 6 OOBE.

## Phase 4.5 — Referenced catalog integration
- [x] Explicit metadata-only unpublished entries; native CI pending at RC preparation.
- [x] Ten private catalog entries structurally checked; actual authenticated runtime import pending.
- [ ] Verify unpublished artwork and refresh, private cache/offline installation, and physical logs during RC1 acceptance.
- [x] Review each existing publisher-owned/authorized individual repository manifest with the same approval process, including our own repositories. Edit authoritative manifests in place, not duplicate community entries; authenticated live import remains an RC1 acceptance check.
- [x] Support a catalog of references to authoritative publisher manifests, including authenticated private repositories, without duplicating package metadata.
- [x] Resolve repository identity, default branch and manifest path with the existing authenticated source workflow; preserve enable states, preferences and local edits.
- [ ] Validate mixed inline/reference catalogs, duplicate identities, refresh, unavailable references, access denial and credential isolation using public synthetic fixtures and separately maintained authorized test data.
- RC milestone A: first 1.1 RC after phases 1–4.5. User testing and chat handoff.

## Phase 5 — Installer wizard
- [ ] USB Library / Installers: select drive, acknowledge exFAT formatting, validate required MBR partition table, optional backup; explicit confirmation before any repartitioning.
- [ ] Dynamic framework list from manifests with valid installer definitions, including unreleased frameworks. Successful release discovery with no matching artifact shows Not yet released; API failure and invalid/ambiguous assets have distinct unavailable states. No hardcoded release status. Empty state links to repositories with plus action.
- [ ] Framework details reuse Package Hub layout, Select replaces Install, no Add to Collection. Choose installer release/version; compact compatibility dropdown (small icon, name, author). Show packages compatible with the selected framework, including inherited compatibility where declared.
- [ ] Back navigation before confirmation; editable review of drive, backup, framework and version; preserve other selections.
- [ ] Confirm then dedicated progress screen inspired by HMG-API installer; download/verify, optional backup, format exFAT, copy installer files to USB root, validate. No destructive action before explicit confirmation. Revalidate destination identity and backup success before formatting.
- [ ] Completion with framework-specific instructions, Start Over, recommend separate USB and optional exFAT package-media preparation; success page leads to Package Hub.
- [ ] Filter Package Hub by chosen framework after setup; settings default HMG-API, Nemesis or both. Keep sorting independent.
- RC milestone B: physical USB testing and chat handoff.

## Phase 6 — OOBE
- [ ] First-launch overlay blurs whole app; Welcome to Spark.
- [ ] Connect GitHub or skip; add framework repository or directly import HMG-API/Nemesis; add package repos or import community manifests with use-at-own-risk/no specific-car guarantee warning, or skip.
- [ ] Choose default framework and theme; finish at Installers or Package Hub.
- [ ] Command-line switch to simulate first launch (proposed --first-launch); Settings button to reopen setup. Do not delete user state merely to replay OOBE.
- RC milestone C: first-launch/upgrade testing and chat handoff.

## Phase 7 — Remaining manifest integration and release
- [ ] Integrate approved fields naturally during earlier phases; finish outstanding approved 1.1 integration; general category/tag filtering is deferred beyond 1.1.
- [ ] Full regression, upgrade, platform and manifest testing; update docs and release preparation.
- RC milestone D: final RC cycle, then stable 1.1.0 after successful testing.

## RC and handoff policy
RC numbering is sequential, not fixed by phase; each milestone may require multiple RCs. Pause for manual testing at milestones A–D; split development chats around those points. Record exact commits, artifacts, CI status, manual test cases/results, known issues and next steps in HANDOFF.md. No release until relevant tests pass. 2.0 visual redesign is out of scope.

### Phase 4 refinement — unified private repository support
Private and public sources share the existing import, refresh, Package Hub, artwork, collections and installation workflows. GitHub authentication gates private upstream access, not locally cached metadata. Persist verified private repository release archives in managed SPARK storage for offline installation; private catalog membership alone does not imply private asset caching. Remove separate private catalog settings UI. Cache retention policy remains to be finalized.

### RC1 release cache scope decision
Retain the first 30 releases returned by GitHub, process in descending publication date; pagination deferred. Cache policy `all` applies to eligible releases within this bounded discovery window. User approved this RC1 limitation.
