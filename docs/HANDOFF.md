# SPARK Desktop 1.1 — development handoff (2026-12-14)

## Start here
- Repository: Nyx-Asteria/Spark-Desktop. Development branch: 1.1.0, based on 1.0.0 at 1d558da3a42fd5d4b113d996331cc0203401a52e. Last development checkpoint before this handoff: 68ab537ddafd34a5e32d30a676b88664e01940c4.
- Current work: Phase 3, modular community catalog infrastructure then individual manifest reviews. No 1.1 RC has shipped.
- Read [roadmap](ROADMAP-1.1.md), [approved decisions](MANIFEST-V2-DECISIONS.md), [wire draft](MANIFEST-V2-DRAFT.md), [schema](schemas/spark-manifest-revision-2.schema.json), and this handoff. Do not restart design from scratch.
- Keep main and 1.0.0 untouched; meaningful descriptive commits, no needless squashing. Keep public material generic and framework-independent. Use synthetic public fixtures for unpublished/private scenarios; no nonpublic product identities or repository URLs in public material.
- User wants as much applicable manifest metadata as possible, not speculative filler. Ask only unresolved questions after researching actual publisher evidence. Nearly all fields optional; plain repository URL remains valid. Not all recognized metadata must be used in 1.1 or ever. Target Gen5W_M, HMG-API/Spark 2609xx+; no new vehicle/region/firmware filter fields.

## Work completed and exact checkpoints
### Phase 1 — stability
- 3fd8c901: modal selection suppressed except deliberate copy fields/logs/diagnostics; shared controls tests.
- 6c906170: updater passive polling no longer blocks idle check, immediate status, deduplication, queued checks, Windows no-console helper/restart flags.
- b85022b8: Refresh All/Pending persisted queue, retry current / finish later / skip, resume without repeating completed repos, skip removed/disabled, independent USB metadata checks.
- Frontend run 49250977114 passed. Later native suite passed. Physical WebView/USB acceptance remains RC A.

### Phase 2 — manifest groundwork
- 8a675a46 decisions (42 approved, seven rejected); ee7ddec5 wire draft; 65504344 schema and examples.
- 295cdee2: flattened extra metadata retained at repository/package level; source-local state separate; roundtrip tests. Aggregate envelope unknown fields not retained, nested artwork normalization may drop unknown nested fields. Top author materialized to packages.
- 494831d9: positive additive manifestVersion accepted (future positive revisions readable); schemaVersion remains 1, incompatible schemas reject.
- c81c5ef2: manifest_metadata.rs validation of bounds, known fields, refs, safe paths, checksums, log groups, severity, release overrides; non-mutating defaults/selected-tag resolver exists but not wired to behavior.
- b056ea09: editor removes package references from old/new distribution, requires explicit framework reassignment, preserves raw edits during artwork updates.
- e6c226ca: native workflow covers 1.1.0 and schema fixtures. Native 49274631494 and frontend 49274588692 passed.
- Still outstanding: actual original 1.0 parser/transfer fallback compatibility fixture; do not claim old clients enforce new metadata. Pinned baseline parser explicitly rejects schemaVersion !=1, ignores unknown fields, old editor drops unknowns. Test actual baseline in isolated checkout, additive individual/aggregate examples, safe archive discovery; avoid duplicate slow builds where practical. Formal standards-compliant schema validation also not yet verified (earlier custom structure check only). Cross-repo inheritance/cycles, version-specific mapping, defaults application, actual archive checks and all downstream UI integration are pending. Separate installer/frameworkUpdates/packageDistributions from legacy distribution; no new unsupported format in legacy field. Keep same-name forks independently listed by repository+package ID; internal ID collision warning not conflation. Test exact publisher release selection and compatible inheritance.

### Phase 2.5 — logging (automated green)
- ff237180 removed hardcoded package folders, HMG-API diagnostic category list, artwork aliases; dynamic manifest categories, exact directory and filename matching, session templates, labels, severity prefixes, category identity repository/package/category. Only Car Report and Unknown built in. Ambiguous overlaps go Unknown; no duplicate export. Unknown fallback for recognizable logs.
- 3fad9f25 recorded modular catalog decision and fixed navigation VM harness.
- 88dcf648 directory {session} capture across nested subfolders of one collection root, manifest export groups within selected collection/session, bounded native path/type/size protections retained.
- a842a6d4 fixed orphaned test assertion, retained duplicate Short/Long variant coverage. Frontend run 49281675568 passed; native run 49281431122 passed (native code unchanged in later test/docs commits). Previous failing runs were test harness/fixture issues, corrected.
- 68ab537d marked milestone and audited community tree. Remaining: physical USB test, real manifest migration, legacy raw paths/diagnostic grouping coverage. Existing matcher allows one {session} in a directory segment, no recursive wildcard; filename sessionPattern mutually exclusive. If raw mod subfolders need a bounded segment wildcard, implement schema/runtime/tests rather than hardcoding. Review generic Unknown handling of undeclared JSON/txt; only actual recognized logs should be shown. All configured source definitions currently included, even disabled; document behavior. Verify UI cache/performance and real fixture results. Do not restore package-specific categories.
- User explicitly wants multiple categories per package, including separate Waze maneuver diagnostics from STBT normal Short/Long in same STBT_logs directory. Synthetic tests cover this. New package log naming packageshortname_logs, e.g. NCPU_Session_1_Short.log / Long.log, canonical [Status]/[Warning]/[Error]. Per-category independent file patterns, display name, session grouping, export subsets, severity. Actual separate Waze file must be exported by package; don't claim it exists until verified.

## Phase 3 — modular community manifests (NEXT)
Custom-Manifests already has ten individual manifests and artwork under Repositories/<owner>/<repository>/Spark-Manifest.json; retain layout. Existing Spark-Repositories.json is flattened public legacy entry point. New modular index provisional name Spark-Catalog.json. No modular resolver/generator implemented yet.
1. Implement relative references (manifestReferences entries with path) and directory inclusion (manifestIncludes directory Repositories, pattern */*/Spark-Manifest.json) at fixed depth, deterministic sorted expansion, same repository/ref, no traversal/absolute URLs/recursive nested catalogs, bounded requests and total bytes, duplicate canonical repo identity checks. Preserve source provenance, child artwork context, local edits, enabled state and preferences. Existing fetch_manifest_url validates inline JSON; decode_import is sync; linked refresh stores catalog URL. Design resolution before decode, ensure unavailable children don't replace cached metadata or silently remove sources; visible error handling. Restrict relative/include resolver to supported GitHub origins with verifiable ref; don't leak credentials. External publisher refs Phase 4.5 after auth. Mixed inline/local/external supported eventually.
2. Add generated flattened legacy catalog at existing URL from authoritative files, not manually maintained duplicate. Preserve safe v1 fields and mappings; verify old parser and release fallback. Keep existing clients functional. Use CI/check generator deterministic output and detect stale projection. Separate modular entry point until compatible. Test import/refresh, duplicates, traversal, failures, mixed entries, artwork paths.
3. Audit and upgrade each individual manifest one by one. Verify actual tagged build scripts/mod.json/release assets/license/docs/support, inspect log source and exported file examples; no assumed compatibility, checksums or installer layouts. Correct old HMG-API-Utilities artwork URLs to Spark-Desktop branch after checking paths. Apply all meaningful approved fields, omit unknowns. Existing HMG-API legacy distribution maps hmgapi-*-update.zip to framework-update; no initial installer mapping until actual layout verified. Existing community README may be stale, update from evidence. Retain publisher-specific signed archive verification.
4. Automatically match pasted repository URL to community entry where available, prefer community manifest over generic generation; preserve local edits and user state. Respect publisher/community provenance, don't replace silently where conflict exists.
5. Test against real migrated manifests + synthetic cases, verify old clients and actual 1.0 parser. Keep Custom-Manifests updates meaningful, per repo. No need to wait for all fields to have UI support; recognized inert metadata allowed.

### Review order and exact inventory
1 Open-HMG/HMG-API (start here; complex framework)
2 Nemesis (new entry, identify actual publisher repository before adding)
3 Open-HMG/hmgapi-wireless-cp-aa
4 Open-HMG/projection-tbt
5 lemoyneiv/hmgapi-comfort
6 lemoyneiv/hmgapi-tile-manager
7 DeFlight/gen5w-button-mapper
8 DeFlight/gen5w-light-studio
9 lemoyneiv/brake-indicator-gen5w
10 lemoyneiv/hmgapi-bounce
11 Open-HMG/hmgapi-adb
Then publisher-owned manifests and authorized referenced catalog separately. Avoid inventing repository URLs. Existing branch inventory ten, Nemesis new.

### User-approved per-repository review form
Research first; prefill draft and evidence. Ask only missing independent decisions (a short interactive form when several questions, conversational question for one). Allow partial answers/skip; no 42-question blanket forms. For each repo, show proposed identity/presentation, categories/tags/lifecycle, framework IDs/versions/inheritance/equipment, dependencies/alternatives/conflicts/replacements, release channels/exclusions/overrides, actual asset patterns/checksum evidence, documentation/support/license/setup/warnings, log categories and export rules, framework installer details if relevant. Distinguish verified fact, proposal and unknown. Ask approval/edits for uncertain or subjective fields; don't claim unsupported capabilities. Record reviewed decisions in manifest and handoff. Do not make guesses for destructive installer paths. User is willing to review one by one.

### HMG-API artwork — latest status
User approved concept B (modular panels, dark black/green gradient like 2.0 update screen, white six rounded squares and green center CIRCLE, standalone icon no background). Code-drawn only, no image generation. Icon 256x256 transparent, tile 600x200 opaque, title HMG-API / The Mod Framework. PR Open-HMG/HMG-API#569 App: the 2.0 look; screenshot reference is the updater header, not old wiki logo or alternate launcher colors.
Custom-Manifests commit b055c46e7b6d55adfe11b76c60201e3938da0856 added vector sources and renderer workflow. Workflow 49284630347 SUCCESS, branch now f05aa234e594b8015b6dd6a5458b24dfeaf4a018 after renderer commit. PNG paths unchanged. Important: GitHub renderer SVG was reconstructed from the approved direction rather than byte-identical transfer of the preview; verify actual rendered PNG appearance against approved preview if accessible, don't promise pixel-identical. User approved artwork direction and authorized replacement. No need to ask again unless discrepancy. Check old manifest artwork URLs still reference old name and correct during manifest migration. No community metadata migration committed yet.

## Remaining phases
### Phase 4 — optional GitHub authentication
Higher rate limits, private repos/manifests/artwork/release and installer assets. Secure credential storage/signout, never export secrets. Auth used in existing fetch/discovery workflows; protect redirects/origin, errors and unauthenticated fallback.

### Phase 4.5 — referenced publisher catalog before RC A
User wants separately maintained authorized/private catalog referencing actual publisher manifests rather than duplicating metadata. Support external manifestReferences {repository,manifestPath?,ref?}, default branch/path, mixed inline/local/external, canonical identity, per-ref errors, preserve state and overrides, refresh upstream metadata. No nested catalogs or credentials in documents. Reference-only catalogs cannot be resolved by legacy 1.0. Public docs/examples generic synthetic only; actual private catalog maintained separately after auth. Keep nonpublic names/URLs out of public repository at all times. RC A after 1–4.5; manually verify stability, USB logs and real manifests; detailed handoff, split chat around milestones.

### Phase 5 — USB Library / Installers
Page 1 choose eligible USB, explicit exFAT format acknowledgement, optional backup. Page 2 dynamic framework list based on manifest installer definitions; empty state plus link to repositories. Details reuse Hub with Select instead of Install, no Add to Collection, version selection, compact compatible package dropdown icon/name/author, inherited compatibility. Back navigation all preconfirm pages. Page 3 editable review retains other choices; drive change reconfirm. Explicit confirm/cancel. Download and verify before destructive operations, backup if requested, revalidate device, format exFAT, extract/copy root, validate. Progress dedicated page: large step/bar left and right checklist, keep connected, inspired by HMG-API updater screenshot. Success framework-specific instructions, Start Over, recommend separate package USB, optional second drive exFAT preparation, then Package Hub filtered by framework. Settings default HMG-API, Nemesis, both; independent sorting. Never bypass archive/path/confirmation protections. RC B physical USB acceptance.

### Phase 6 — OOBE
Blur entire app, Welcome to Spark, GitHub connect/skip; add manager repo or import HMG-API/Nemesis; add packages or community catalog with use-at-own-risk/no specific-car guarantee warning or skip; choose default manager/theme; finish Installers or Hub. Command to simulate first launch (proposed --first-launch) and Settings Run setup again; preserve existing data. RC C first launch/upgrade acceptance.

### Phase 7 — remaining integrations, release
Integrate useful approved fields naturally in phases, complete leftovers e.g. categories; not required to implement every recognized future field. Full regression, upgrades, platform validation, docs, manual acceptance, release prep. RC D then stable only on acceptance. RC sequential numbers, multiple RCs per milestone if needed. 2.0 redesign out of scope.

## Code map and validation
- desktop/ui/app.js, usb-library.js, manifest-edit.js, theme.css, index.html; tests desktop/tests/*.test.js. Frontend CI syntax + all tests. Native desktop/src-tauri/src/sources.rs, manifest_metadata.rs, relations.rs, artwork.rs, media.rs, transfer_plan.rs, app_update*.rs. Existing source decode_import/fetch_manifest_url/import_manifest/refresh_linked_manifest/community migration; inspect before changes.
- media.rs native log_path validates path confinement/no links/reparse, text formats log/txt/json/rotation/extensionless Short/Long, max 16 MiB/file, 256 MiB bundle, 1024 files, user-selected export outside USB. Keep protections.
- docs/examples revision 2 minimal/full/aggregate synthetic; checksums placeholders not deployable. Test-Manifest existing synthetic live test; don't install on head unit. No RC yet, manual results none.
- CI links: https://github.com/Nyx-Asteria/Spark-Desktop/actions/runs/49281675568 ; https://github.com/Nyx-Asteria/Spark-Desktop/actions/runs/49281431122 ; https://github.com/Nyx-Asteria/Spark-Desktop/actions/runs/49284630347
- Next chat should implement modular resolver/generator and begin HMG-API review, not spend another turn repeating roadmap. Record actual commits and CI, honest blockers, update handoff throughout.
