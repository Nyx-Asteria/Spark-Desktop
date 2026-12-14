# SPARK 1.1 development handoff

## Current state
- Repository: Nyx-Asteria/Spark-Desktop
- Working branch: 1.1.0; created directly from 1.0.0 at 1d558da3a42fd5d4b113d996331cc0203401a52e.
- Current phase: 1 (stability fixes); modal selection fix implemented; updater UI idle/feedback/request deduplication and Windows console suppression implemented; repository refresh recovery implemented with a persisted queue and regression coverage. Runtime WebView acceptance and CI pending.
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
Verify Phase 1 regression tests and CI; physically verify modal selection, updater coordination and Windows child-process visibility, and refresh recovery in the first RC. Phase 2 is a user-guided specification decision, not a license to adopt all proposed fields. Phase 3 migrates community manifests; Phase 4 adds auth before the first RC.

## Testing / handoff record
- CI: Phase 1 implementation checks not yet verified.
- RC: none published for 1.1 yet.
- Manual results: none yet.
- Known blockers: installer artifact layouts/instructions require actual framework distributions; exact v2 field names not yet approved.
- At each RC checkpoint record head SHA, workflow/artifact URLs, passed/failed checks, manual test procedure, user feedback, known regressions, remaining work and decisions. Update this file after meaningful milestones and before switching chats.
