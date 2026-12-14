# SPARK Custom Manifests

Community-maintained metadata and artwork for third-party HMG-API repositories. This branch does not redistribute packages. Downloads remain with original publishers.

Use [Spark-Repositories.json](Spark-Repositories.json) to import the HMG-API-compatible legacy catalog into SPARK 1.0 (Repositories → Import manifest URL). [Spark-Catalog.json](Spark-Catalog.json) is the full modular catalog for SPARK 1.1 and newer, including native NEMESIS packages and the NEMESIS framework. It is not supported by legacy clients. The generated legacy projection excludes native NEMESIS entries; original HMG-API distributions remain available. Individual manifests and artwork under `Repositories/<owner>/<repository>/` are authoritative. After editing any manifest, run `python3 tools/generate_catalog.py` and commit the generated legacy catalog with it. CI checks deterministic output. Keep legacy distribution rules safe: new installer mappings belong in separate additive fields.

Tile Manager mappings follow the publisher's tagged build scripts for v1.0.0–v1.0.7; SPARK must independently inspect release bytes before installation. NEMESIS-specific archives are not mapped by this collection.

Bounce Connection mappings follow the publisher's tagged v0.1.3 build script; NEMESIS-specific archives are not mapped. Release bytes require independent SPARK inspection.

Brake Light Indicator: 27 tagged package manifests checked. Versions v0.1.0 through v0.7.6 credit `Kyle`; v0.7.7 and later credit `lemoyneiv`, used as current author in SPARK. No identity equivalence is assumed. Standalone and wrapper mappings follow published release assets and release notes, corroborated by the v0.10.4 build script. NEMESIS archives excluded; release bytes require independent SPARK inspection.

## Additional community entries

- Comfort & Startup: eight published releases. Tagged build scripts identify standalone packages and HMG-API USB wrappers; v1.2.0 and v1.2.1 universal NEMESIS USB wrappers explicitly contain an HMGAPI/updates member. NEMESIS-only assets are not mapped.
- Button Mapper and Light Studio: all six published tags each checked for the standalone ZIP and explicit HMGAPI/updates wrapper path. NEMESIS-only assets excluded.
- Projection Turn-by-Turn: development beta, no published releases; empty distribution. Version-specific conflict with wireless-carplay-aa <3.0.0-beta.1 from upstream mod.json.
- HMG-API: existing signed framework update mapping remains; revision 2 adds framework identity, USB update directory, documentation and lifecycle metadata. The USB Entry installer is declared for 1.1+; actual availability depends on matching published assets, and execution requires installer-engine support. The legacy HMG-API NEMESIS edition is separate from native updates. No framework binary is classified as a signed mod.
- Wireless CarPlay + Android Auto: five publisher releases, exact standalone signed mod ZIP names. ADB: two publisher releases, exact standalone signed mod ZIP names. Historical copies hosted by the framework repository are not mapped to these repositories.

All mappings are based on publisher release metadata, tagged manifests and/or build scripts; actual downloaded release archive contents and signatures still require independent SPARK verification. No package binaries are redistributed. Artwork is community-created vector artwork rendered as PNG (256×256 transparent icons; 600×200 opaque tiles). No fabricated screenshots.
