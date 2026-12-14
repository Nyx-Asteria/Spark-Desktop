# SPARK 1.1 development handoff

## Current state
- Repository: Nyx-Asteria/Spark-Desktop
- Working branch: 1.1.0; created directly from 1.0.0 at 1d558da3a42fd5d4b113d996331cc0203401a52e.
- Current phase: 3 (community catalog); Phase 2.5 initial logging implementation passes automated checks; Phase 1 stability fixes; modal selection fix implemented; updater UI idle/feedback/request deduplication and Windows console suppression implemented; repository refresh recovery implemented with a persisted queue and regression coverage. Frontend and native CI passed; physical WebView acceptance pending.
- Approved manifest scope: [Manifest revision 2 decisions](MANIFEST-V2-DECISIONS.md) (42 approved, 7 rejected; wire specification draft available: [MANIFEST-V2-DRAFT.md](MANIFEST-V2-DRAFT.md); schema and examples committed; metadata retention implemented; validation and integration pending).
- Roadmap: [SPARK 1.1 roadmap](ROADMAP-1.1.md).
- Keep 1.0.0 and main untouched. Do not squash history unnecessarily.

## Product scope
SPARK Desktop serves automotive package managers such as HMG-API and Nemesis. Avoid describing the product as HMG-API-exclusive; retain HMG-API-specific terminology where describing its actual implementation. Do not claim unimplemented support as shipped.

## Starting points
- UI: desktop/ui/app.js, desktop/ui/theme.css, desktop/ui/index.html.
- Updater: desktop/src-tauri/src/app_update*.rs; docs/APP-UPDATER.md; desktop/tests/app-update.test.js.
- Repository import/refresh: inspect desktop/ui/app.js and backend sources.rs; existing interrupted import is the behavioral reference.
- Manifest: docs/SPARK-MANIFEST.md and docs/examples; desktop/src-tauri/src/sources.rs, relations.rs, artwork.rs; desktop/ui/manifest-edit.js; desktop/tests/fixtures/manifest.
- Existing v1 schema already has schemaVersion, versioned relationships, replaces and a restricted framework-update mapping. Do not duplicate these concepts.

## Immediate next work
Design the revision 2 wire format and validate compatibility against the actual 1.0 parser. Preserve all approved decisions and do not introduce rejected fields. Native validation passed (49274631494); physically verify Phase 1 fixes in the first RC. Phase 2.5 integrates manifest-driven logs before Phase 3 migrates community manifests. Phase 4 adds auth; Phase 4.5 integrates referenced catalogs before the first RC.

## Referenced catalog integration
Use authoritative per-repository manifest references instead of copied metadata. Support authenticated resolution, mixed inline/reference entries, isolated failures, identity checks, refresh and safe retention of existing source state. Use synthetic public fixtures; external authorized test data is maintained separately.

## Testing / handoff record
- CI: Phase 1 cumulative frontend checks passed at b85022b (run 49250977114); native 49274631494 and frontend 49274588692 passed; legacy parser fixture still pending.
- RC: none published for 1.1 yet.
- Manual results: none yet.
- Known blockers: installer artifact layouts/instructions require actual framework distributions; exact v2 field names not yet approved.
- At each RC checkpoint record head SHA, workflow/artifact URLs, passed/failed checks, manual test procedure, user feedback, known regressions, remaining work and decisions. Update this file after meaningful milestones and before switching chats.

## Revision 2 implementation checkpoint
Repository and package metadata retention is implemented in sources.rs; new fields are inert until validated and integrated. Source-local state remains separate. Individual and inner catalog manifest fields roundtrip; aggregate envelope extras are not persisted. Rust tests added for example metadata retention; native compilation and tests pending. Positive integer future feature revisions now remain readable; breaking schemaVersion changes still reject. Unknown metadata remains inert. Nearly all fields remain optional and generated repository listings remain supported. Defaults, field-level validation, editor reference cleanup and compatibility tests remain outstanding.

## Metadata validation checkpoint
Added manifest_metadata.rs and connected it to manifest parsing. Known metadata is checked for types, bounds, local references, safe relative paths and log export references; unknown fields remain stored. Added a non-mutating defaults/selected-tag resolver and unit tests. Resolution is not yet wired into UI/transfer decisions. Runtime cross-repository inheritance graphs, actual archive extraction collision checks, scoped mapping semantics, editor integration, and native CI remain pending.

## Editor checkpoint
Package removal now cleans both legacy and release-scoped distributions and framework update references, and requires explicit raw JSON reassignment/removal of a framework definition before deleting its package. Unrelated metadata and dependency relationships are retained. Raw editing prevents delayed artwork updates from replacing the user's JSON. Frontend tests passed (49274588692); advanced revision 2 metadata is editable in raw JSON, dedicated form controls deferred to feature integration.

## Phase 2.5 initial integration
Removed package-specific log classification, category lists, artwork aliases and diagnostic grouping from the frontend. Manifest log rules now drive exact-directory classification, session grouping, labels and severity mapping; only Car Report and Unknown are built in. Ambiguous matches go to Unknown. The initial implementation uses existing native supported text formats. Timestamped directory patterns and manifest export-group buttons remain outstanding; legacy definitions must migrate in Phase 3. Frontend CI pending. Phase 2 legacy parser fixture remains outstanding.

## Modular catalog decision
Phase 3 includes relative references and directory inclusion for one manifest per community package, plus generated flattened legacy catalog at the existing URL. The catalog's actual repository/ref and child manifest provenance must be retained. Phase 4.5 still covers authenticated publisher references. Frontend run 49281002179 failed because the navigation VM fixture excluded the new logLabel helper; fixture extraction corrected. Revalidation pending.

## Log collection checkpoint
Added directory session tokens and manifest-defined export-group buttons scoped to selected detected session/collection. Added synthetic timestamped collection coverage, including nested directories and export subset selection. Native/frontend CI pending. Directory templates are deliberately bounded and non-recursive; arbitrary mod subdirectory discovery may need additional explicit rules or a bounded segment-pattern extension during Phase 3.

Frontend run 49281431118 reached the USB library suite after passing navigation; fixed a stale duplicate-session assertion left behind during fixture migration, retaining coverage with manifest-classified file records. Native run 49281431122 was in progress at this checkpoint.

## Phase 2.5 automated acceptance and Phase 3 audit
Frontend 49281675568 and native 49281431122 passed. Begin Phase 3 while retaining the pending actual 1.0 parser fixture and physical USB acceptance. Custom-Manifests already has ten individual manifests under Repositories/<owner>/<repository>/ with artwork; retain that layout instead of relocating assets. Existing Spark-Repositories.json is the flattened public entry point. Some child artwork URLs still use the old repository name; verify and correct during migration. Existing fetch_manifest_url returns validated inline JSON and linked refresh stores only catalog URL; modular resolution must preserve child provenance, validate same-origin references and avoid discarding old cached metadata on failure. No changes to Custom-Manifests until generation and resolution contracts are tested.
