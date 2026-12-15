# SPARK Manifest revision 2 — wire specification draft

Status: proposed field definitions for the approved scope. Not yet implemented. The existing [revision 1 reference](SPARK-MANIFEST.md) remains authoritative for shipped behavior.

## Compatibility and identity

Keep `schemaVersion: 1` in individual manifests and aggregate catalogs. Add optional integer `manifestVersion: 2` to each revised individual manifest; absent means revision 1. The aggregate keeps its existing kind and repository array; its optional manifestVersion describes the catalog envelope, not a substitute for the inner revisions. Existing required id/name/package array and legacy field types remain unchanged. A revised client must accept legacy manifests and preserve unknown fields through supported edits. An old client can import the legacy projection but ignores additions, cannot enforce new metadata, and can discard it when exporting. Future positive integer feature revisions remain readable: consume supported fields, preserve unknown fields and never activate unrecognized distribution actions. Increment schemaVersion only for intentionally incompatible changes. Feature revisions do not themselves gate access. Almost all metadata is optional; a pasted repository URL without a publisher manifest continues to generate a basic listing.

Catalog identity is canonical repository URL + package id. Internal ID remains archive identity. Framework id is a compatibility family, not a repository identity; installer selection always uses repository + installer id + exact release tag + asset. Forks can share framework identity or declare inheritance. Multiple repositories with the same name and internal ID must remain distinct.

## Repository fields

| Field | Type | Meaning |
| --- | --- | --- |
| manifestVersion | positive integer | Additive feature revision; 2 identifies this specification. Absent means 1. |
| maintainer | string | Manifest maintainer distinct from package author. |
| defaults | object | Shared package metadata (allowed keys listed below). |
| framework | object | Framework definition for a package manager repository. |
| installers | array | USB installer definitions, separate from distribution. |
| frameworkUpdates | array | Revision-2 framework update rules, separate from legacy distribution. |
| artifactChecksums | array | Exact release/asset SHA-256 declarations. |

Existing repository, author, packages and distribution remain unchanged. Defaults apply only to absent fields; explicit empty arrays clear defaults; no implicit array concatenation. Null is not a reset except where the old schema already accepts null. Allowed defaults: author, license, categories, tags, compatibleFrameworks, requiredEquipment, documentation, support, preferredReleaseChannel, visibility. Legacy author fallback remains in effect when no package author or defaults.author exists. Publishers should materialize legacy-visible fields such as author into legacy positions if needed by 1.0.

## Framework and media layout

`framework` contains required id and package (catalog ID of the manager), optional inherits (array of framework IDs), hasUsbInstaller (boolean, default false), and usbLayout (object). usbLayout.packageDirectory is a relative directory, empty string means USB root. usbLayout.updateDirectory is optional and falls back to packageDirectory. Layout specifies destinations, never commands. Unknown layout must not silently fall back to an unrelated framework. Inheritance is transitive, cycle-free, and does not imply identical archive layout, trust policy or update eligibility. Compatibility version comparisons use the declared target framework's version; inherited version equivalence must be established rather than guessed. Different implementations sharing a compatibility ID may have different layouts; always use selected repository's declaration.

`compatibleFrameworks` is an array of objects with required id and optional version constraint using existing supported version syntax. Missing compatibility is unknown, not universally compatible. Filter can expose unknown legacy packages separately. Same family compatibility does not establish trust or safety.

## Installers

Each installers entry: required id (unique per repository), name, assetPattern, extraction, optional minUsbBytes (positive integer), artwork, warnings (array of text), instructions (Markdown), and releaseTags (array of exact tags, optional). framework.hasUsbInstaller must be true and at least one valid installer must exist for wizard eligibility. Missing flag is false; inconsistent flag/mapping is a validation diagnostic. Installer artifact selection must be unambiguous for the chosen release, and disjoint from package/update mappings.

Extraction is a declarative list of {from,to} pairs: exact archive file/directory or empty string for archive root, destination relative to USB root (empty string allowed for directory contents). Copy only declared entries; directory entries include their descendants. No glob extraction, scripts, symlinks, traversal, absolute paths, drive prefixes, reserved Windows paths, duplicate/case-folded destinations or overwrite collisions. Validate complete expanded plan and total bytes before formatting. Verify capacity, identity, backup and hashes before destructive actions and verify output afterwards. Artwork reuses the existing icon/tile/numbered preview conventions; fallback to framework package artwork. Instructions and warnings are inert text/Markdown, not executable or automatic actions.

## Framework updates and checksums

frameworkUpdates entries use assetPattern, package (catalog ID), optional releaseTags. They are revision-2-only and must map the declared framework package. Structural verification must use an independently supported framework archive recognizer; a manifest declaration alone cannot authorize an arbitrary ZIP as a core update. Legacy official update rule remains supported. If an asset has both legacy and revision-2 mappings, they must describe the same update; conflicting rules reject that asset. Fresh installers never appear in these mappings.

artifactChecksums entries use exact tag, asset (filename), sha256 (64 hex digits). Unique tag/asset pair. Check GitHub digest independently if present; disagreement fails integrity verification. No wildcard digest, no trust override.

## Package additions

| Field | Type / values |
| --- | --- |
| compatibleFrameworks | array of {id, version?} |
| requiredEquipment | array of nonblank strings; informational |
| categories | array of stable lowercase category IDs |
| tags | array of nonblank strings |
| lifecycle | {status: active / experimental / maintenance / deprecated / discontinued, explanation?} |
| visibility | normal / development / hidden; default normal; filter can reveal all |
| preferredReleaseChannel | stable / prerelease; recommendation only, user preference wins |
| excludedReleases | array of exact GitHub tags; exclude from normal choices, show unavailable existing references without deleting data |
| optionalDependencies | array of existing relationship objects/strings; object may include reason for feature explanation |
| alternativeDependencies | array of {anyOf: relationship array, reason?}; each group needs one eligible alternative |
| recommendedReplacement | {id, repository?, reason?}; informational successor |
| license | nonblank string, SPDX expression when appropriate |
| documentation | array of {label,url} HTTPS links |
| support | array of {label,url} HTTPS links |
| installationWarnings | array of nonblank text |
| setupInstructions | Markdown string |
| logs | array of log category objects |
| releaseOverrides | array of exact-tag override objects |

Existing requires/conflicts/replaces remain unchanged. Optional dependency reason describes enabled features. Alternative groups are additional requirements, not replacements for existing requires. Match repository scope, internal identity, version and bundle evidence using existing relation logic; do not resolve ambiguous candidates by name alone. Never let manifest declarations override actual archive constraints.

## Logs

Each package logs entry: id (stable within package), name, files (array), optional severityMappings (object with canonical keys status, warning, error and arrays of literal prefixes), optional exportGroups (array of {id,name,files: array of file rule IDs}). Each files entry: id, directory (safe relative USB directory), pattern (filename glob using existing * and ? semantics), name (optional display name), type (short / detailed / diagnostic / crash / other), sessionPattern (optional filename template containing one {session} token; token matches a nonempty bounded alphanumeric/hyphen/underscore session value). No arbitrary regex or recursive directory glob. Match only regular files under the selected volume, preserve existing export limits and do not sweep unrelated files. Category identity includes repository/package/category; handle overlapping matches deterministically without duplicate exports. Built-in Car Report and Unknown remain; legacy paths can be represented by rules. Severity matches literal line prefixes, canonical rendering remains Status/Warning/Error; no arbitrary code or styling.

## Release overrides

Each releaseOverrides entry: exact tag, fields (object). One per tag per package. Allowed fields: compatibleFrameworks, requiredEquipment, requires, conflicts, replaces, optionalDependencies, alternativeDependencies, installationWarnings, setupInstructions, lifecycle. Arrays replace, objects replace; no changes to identity, provenance or trust policy. Precedence: repository defaults < package fields < exact selected release override. Use tag equality, not guessed ordering or broad version range. Archive constraints still apply. For release-specific asset layouts use exact releaseTags on revision-2 installer/update rules; ordinary package distribution release scoping requires a separate additive mapping mechanism (see below), never an ignored new condition on a legacy rule.

Proposed `packageDistributions` (repository array): existing distribution rule shape plus required releaseTags array for scoped rules. Revision 2 maps selected tag against this array first for the affected package; legacy distribution remains a safe projection only. A conflicting mapping for the same tag/asset/package fails closed. A package with unsafe legacy fallback must not be advertised as a legacy-transferable package without evidence of actual 1.0 behavior.

## Validation and rollout

Use existing 2 MiB input and 256 package/rule bounds; define bounded arrays, text and paths in formal schema and runtime validation. Validate references, unique IDs, exact tags, glob overlaps on actual release assets, cycles and destination confinement at runtime. JSON Schema is structural, not a substitute for those checks. Prefer additive changes to typed storage and explicit field preservation across publisher discovery, linked refresh, import, local override, export, artwork sync and community migration. Do not automatically execute links or Markdown content. No rejected fields from the decision record.

Acceptance: legacy individual/aggregate import; revision-2 individual/aggregate import in old parser; safe legacy asset discovery; new-field roundtrip and editor removal references; same-name forks; invalid paths and ambiguous mappings; release overrides and defaults; actual installer archive fixtures. No claims of full legacy behavior until tests pass. Field names and exact-tag override/scoping choices are draft design decisions; implementation and formal JSON Schema follow.

## Draft schema and examples

- [JSON Schema](schemas/spark-manifest-revision-2.schema.json)
- [Minimal package](examples/Spark-Manifest.v2.json)
- [Comprehensive package metadata](examples/Spark-Manifest.v2.full.json)
- [Two same-identity framework publishers and a compatible package](examples/Spark-Repositories.v2.json)

All revision-2 examples are synthetic, not deployable packages or real installer layouts. The example checksum is a placeholder. Schema checks structure only; runtime and old-client transfer safety tests remain required. Existing v1 examples are unchanged.

## Referenced catalogs (additional approved scope)

Support a reference-only catalog or a mixed catalog without copying authoritative publisher manifests. Proposed additive top-level `manifestReferences` array contains repository (canonical GitHub URL), optional manifestPath (default Spark-Manifest.json), and optional ref (default branch if omitted). Keep existing inline `repositories` entries unchanged. New clients resolve each reference through the same authenticated repository client used for individual discovery. Validate resolved repository identity, reject duplicate identities across both lists, bound request count and manifest size, and isolate unavailable references without replacing cached metadata. Do not follow nested catalogs or arbitrary credential-bearing URLs. Never embed credentials in catalog or exported metadata. Refresh must fetch the referenced manifest again, not a copied snapshot in the catalog. A legacy client cannot resolve references; a reference-only catalog is a documented exception to old-client import compatibility unless it includes a valid inline legacy projection. Do not fabricate inline entries merely to satisfy an old parser. Final field naming and validation remain implementation work. Integration follows GitHub authentication and precedes RC milestone A.

### Modular community catalogs
Relative references (`manifestReferences` entries with `path`) resolve against the catalog file's directory in the same repository and ref; mutually exclusive with external `repository` references. Optional `manifestIncludes` entries specify a relative directory and bounded glob such as `*/Spark-Manifest.json`. Expand deterministic sorted matches using repository contents, not arbitrary filesystem traversal or URLs; reject parent traversal, nested catalogs and duplicate repository identities. Bound aggregate requests and bytes. Resolve community artwork relative to its declaring manifest's provenance rather than the package publisher when explicitly community-hosted. Keep the existing public legacy catalog URL as a generated flattened inline projection; new clients can import a separate modular entry point. Generate legacy output from authoritative individual files, never manually maintain two copies. Implementation in Phase 3; external authenticated references in Phase 4.5.

### Directory-based log collections
A log file rule's `directory` may contain one `{session}` token within a single path segment, e.g. `Exports/Export-{session}/config`. This captures a bounded collection ID, groups files across subdirectories of the same captured root, and does not recurse or match arbitrary directories. A rule uses either the directory token or filename sessionPattern, not both. Export group buttons include only the detected rule IDs from the selected session/collection; absent files are not invented. File read and export remain subject to native path/type/size guards.

The existing community repository layout is `Repositories/<owner>/<repository>/Spark-Manifest.json` with adjacent artwork; retain it. A modular index can include `*/*/Spark-Manifest.json` under `Repositories` with fixed-depth matching. The legacy flattened catalog stays at Spark-Repositories.json; the modular entry point is separate.

### Installer capability versus release availability (approved 2026-12-14)
`framework.hasUsbInstaller` describes capability, not whether a release exists. List frameworks with valid definitions even when no matching published asset is found; show Not yet released after successful release discovery, Unable to check availability on fetch failure, and Unavailable for ambiguous or invalid assets. No static release-status field. Optional installer `mediaLayout` declares filesystem (`exfat`) and partitionTable (`mbr`); omitted fields retain approved defaults, never infer unsupported layouts. Phase 5 must verify the selected physical disk and partition scheme before formatting, explicitly confirm destructive repartitioning if necessary, and verify media and actual archive before enabling transfer. No format based solely on manifest claims.

### External publisher reference runtime (1.1)
Implemented `manifestReferences` entries with `repository` (plain canonical GitHub URL), optional `manifestPath` (defaults to `Spark-Manifest.json`), and optional `ref` (defaults to the publisher's current default branch). Mutually exclusive with relative `path`. Each publisher is resolved to its own immutable commit, verified regular tree entry and matching manifest repository identity; relative artwork is pinned to the publisher commit. Mixed catalogs share count/byte limits and reject duplicate identities. Public catalogs fetch file bytes anonymously; the separate private resolver uses authenticated Contents API. Currently any unavailable/invalid reference aborts the catalog fetch rather than publishing a partial snapshot; existing cached metadata remains unchanged. Private resolver IPC/storage and per-reference partial refresh remain pending.

### Proposed repository release cache policy
Optional repository-level `cacheReleases`: `onDemand`, `latest`, or `all`. Visibility remains authoritative GitHub metadata rather than manifest-controlled `isPrivate`. Proposed default is `all` for private repositories and existing on-demand behavior for public repositories. The policy applies to eligible mapped release assets after exclusions, not every attachment. Can be declared in publisher or community manifests. Pending implementation and cache lifecycle review.

### Unpublished catalog listings
An imported manifest may explicitly declare `unpublished: true` for a planned publisher. The listing is metadata-only and cannot declare distribution, installer, update or checksum entries. It displays no releases without querying the absent publisher; refresh still retrieves the linked catalog and resumes ordinary discovery when the declaration is removed. Never infer this state from a GitHub 404 or access failure. No private publisher identities are bundled.
