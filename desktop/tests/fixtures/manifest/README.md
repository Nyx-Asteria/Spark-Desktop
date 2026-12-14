# Schema 1 fixture

Offline parser and distribution mapping test only. The example repository is intentionally fictional. Artwork paths and release asset names are placeholders, not downloadable assets. Do not add to the community catalog. Framework-update is restricted to Open-HMG/HMG-API and covered separately by the existing framework mapping test. Live artwork, signed/unsigned archives, installation and updater behavior require additional fixtures or physical validation.

Run `python3 desktop/tests/fixtures/manifest/generate.py` from the repository root to generate twelve distinct PNG files and six deterministic inert release archives. The prerelease UI archive includes deliberately invalid signature material to exercise presence detection only. No executable mod code or genuine signing keys are included. Never install these on a vehicle. Generated files are local test inputs; a live GitHub release fixture and rendering validation are not supplied by this generator.
