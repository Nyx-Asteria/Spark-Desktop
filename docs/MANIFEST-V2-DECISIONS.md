# SPARK Manifest revision 2 — approved feature scope

Status: feature scope approved; wire format, field names, validation, examples and implementation pending. This is a development decision record, not a reference for currently shipped capabilities.

## Approved decisions (42)

### USB installers
1. Installer availability flag.
2. Separate installer artifact mapping.
3. Declarative installer extraction rules.
4. Framework-specific installation instructions displayed after media preparation.
5. Informational installer preparation warnings.
6. Minimum USB capacity.
7. Installer-specific artwork.

### Framework compatibility
8. Stable framework identity, independent of repository and internal package ID.
9. Package framework compatibility.
10. Inherited framework compatibility.
11. Framework version requirements.
12. Generalized framework updates with existing integrity and trust safeguards.
13. Framework-specific USB directory structure.

### Vehicle equipment
18. Required vehicle equipment, informational when vehicle configuration is unknown.

### Logging
19. Manifest-defined log categories; only Car Report and Unknown remain permanent built-in categories.
20. Custom log directory and filename patterns.
21. Short/detailed log and session identification.
22. Custom log display names.
23. Custom log severity mappings (retain Status, Warning and Error as canonical levels).
24. Manifest-defined log export groups.

### Package organization
25. Categories.
26. Tags.
27. Lifecycle status.
28. Lifecycle explanation.
29. Catalog visibility/filtering, not access control.

### Distribution and releases
30. Version-specific metadata overrides.
31. Optional artifact checksums (integrity, not publisher authentication).
32. Preferred release channel, subordinate to explicit user preferences.
34. Explicit release exclusions.

### Relationships
35. Optional dependencies.
36. Alternative dependencies.
37. Dependency feature explanations.
38. Replacement package recommendations, without automatically deleting or treating another identity as an alias.

### Attribution and documentation
39. Manifest maintainer attribution.
40. Documentation links.
41. Support links.
42. Package license.
43. Informational package-specific installation warnings.
44. Package-specific setup instructions.

### Infrastructure
45. Manifest revision 2 with existing client readability.
46. Formal machine-readable JSON Schema.
47. Repository-level shared defaults.

## Rejected decisions (7)
14. Head unit compatibility field.
15. General minimum firmware version field.
16. Vehicle model compatibility field.
17. Regional compatibility field.
33. Minimum SPARK version field.
48. Custom extension metadata field.
49. Manifest-provided translations.

Do not introduce rejected features indirectly under different field names. Existing supported platform scope remains unchanged.

## Compatibility requirement
The user explicitly requires SPARK 1.0 and earlier clients to read newer manifests while ignoring unsupported features where possible. The 1.0.0 Rust parser rejects schemaVersion other than 1 for individual and aggregate manifests, with a regression test. Retain the existing wire schemaVersion: 1 for compatible documents; a separate manifestVersion: 2 revision marker is proposed, not yet finalized. Use additive sections for new installer and generalized update data; do not place unsupported format values or incompatible structures into old fields. Preserve valid legacy fields and safe legacy mappings. Verify the actual 1.0 parser against representative new manifests and document limitations, including older editors dropping unknown fields and older clients not enforcing new metadata. Do not claim old clients can execute new installer or framework features. If a particular artifact cannot be safely represented in 1.0, keep it out of its legacy installable mappings and verify discovery fallback behavior.

## Design constraints
- Repository-scoped catalog identity remains independent of internal package identity and framework compatibility. Multiple publishers/forks with the same name and internal ID can coexist. Test same-identity framework listings and independent release/artifact selection.
- Metadata is declarative; no publisher-supplied executable commands. Paths must remain confined to validated USB destinations and archive contents.
- Preserve explicit confirmation, backup, integrity, provenance, and transaction safety checks. Informational warnings do not bypass these.
- Defaults and overrides need deterministic precedence; version-specific metadata must match the selected release. Preserve unknown fields when editing/exporting in 1.1 where practical.
- Existing v1 relationships, replaces, artwork, distribution formats and repository catalogs remain supported. Prefer extending existing structures over duplicating fields.
- Phase 2 finalizes field definitions, compatibility contract, JSON Schema, examples, parser/storage and validation. Features integrate alongside dependent phases; Phase 7 completes anything outstanding. Do not claim implementation just because the scope is approved.

## Long-term evolution policy
Feature scope can anticipate future applications or features that may never ship. Recognizing or retaining a field does not require implementing its behavior in SPARK 1.1. Nearly all fields are optional; adding a bare repository URL continues to generate a basic manifest/listing. Feature revisions are additive and must not be rejected solely for being newer. Reserve schemaVersion increments for genuinely incompatible wire changes. Known fields keep their semantics within a wire schema; unknown fields remain inert and should survive roundtrips where practical.
