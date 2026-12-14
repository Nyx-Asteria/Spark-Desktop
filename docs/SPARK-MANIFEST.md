# SPARK manifest reference

A manifest tells SPARK **what to display** in Package Hub and **which files to pick** from a GitHub release. It’s plain JSON, not a script. Your actual mod still needs its own `mod.json` inside its package ZIP.

[Start with one package](#start-with-one-package) · [Full template](#full-template) · [Field reference](#field-reference) · [Catalogs](#catalogs-with-more-than-one-repository)

## Start with one package

Use this when your release contains one installable ZIP named like `ambient-demo-1.2.0.zip` and no other asset matches `ambient-demo-*.zip`.

```json
{
  "schemaVersion": 1,
  "repository": "https://github.com/example/ambient-demo",
  "packages": [
    {
      "id": "ambient-demo",
      "name": "Ambient Demo"
    }
  ],
  "distribution": [
    {
      "assetPattern": "ambient-demo-*.zip",
      "format": "standalone",
      "packages": [
        "ambient-demo"
      ]
    }
  ]
}
```

1. Copy the [starter JSON](examples/Spark-Manifest.json) to the root of your repository’s default branch as `Spark-Manifest.json`.
2. Change the repository URL, package name, and ID. Replace the asset pattern with your **uploaded release filename**, or a pattern that matches only the intended ZIP.
3. In SPARK, open **Repositories → Add** and paste your repository URL. If it’s already added, use **Refresh** on that repository. Open the listing in **Package Hub** and verify the selected release.
4. Publish an installable package as a release asset. GitHub’s automatic source archives are not your package.

Want to try a real listing first? The [Tile Manager example](examples/Tile-Manager.v1.0.7.manifest.json) maps one asset from the [published v1.0.7 release](https://github.com/lemoyneiv/hmgapi-tile-manager/releases/tag/v1.0.7). Add that JSON link to SPARK and look for the release in Package Hub. No USB is needed to browse it. If that repository is already added, SPARK skips the duplicate rather than replacing your source.

The starter URL and filenames above are placeholders. Artwork is optional. When no publisher manifest exists, SPARK can make a listing from GitHub metadata, but that doesn’t tell it which assets are installable.

## Full template

[Open the complete, copyable JSON](examples/Spark-Manifest.full.json). It includes every publisher and package field recognized by this build, all ten screenshot slots, examples of both relationship forms, and rules for standalone ZIPs, wrappers, and bundles. For a small mod, start with the short example and add only what you need.

Keep the asset patterns **mutually exclusive**. The full template uses exact names so the standalone ZIP cannot also match the wrapper rule. Its standalone, wrapped, and bundled assets demonstrate alternative layouts; you don’t have to ship all three.

## Field reference

### At the top of the file

| Field | Required? | What it does |
| --- | --- | --- |
| `schemaVersion` | Yes | Use the number `1`. |
| `repository` | For URL/catalog imports | The public `https://github.com/owner/repo` for the releases. Optional for a publisher file auto-discovered from its own repo; if given there, it must match that repo. |
| `author` | No | Default author for packages that don’t name one. |
| `packages` | Yes | One or more package entries (up to 256). |
| `distribution` | For asset mapping | Rules connecting release filenames to packages. Omit it for a listing with no declared download mapping. |

### Inside each package

| Field | What it does |
| --- | --- |
| `id` | **Required.** Stable catalog ID used by distribution rules. Unique in the manifest, ignoring case. Use up to 128 ASCII letters, digits, periods, underscores, or hyphens. |
| `name` | **Required.** Nonblank display name. |
| `internalId` | Actual ID in the installable ZIP’s `mod.json`. Set it when that ID differs from `id`. When omitted, SPARK uses `id` to associate the ZIP. |
| `author` | Package author, overriding the top-level author. |
| `forkBy` | Maintainer of this fork, separate from the original author. |
| `upstreamRepository` | Plain HTTPS GitHub repo URL for the original project. This is attribution; it doesn’t change where SPARK fetches releases. |
| `description` | Short summary for the listing. |
| `longDescription` | Longer package details; supports Markdown. Use `\n` for line breaks inside JSON. |
| `icon` | Small square image for the package. |
| `tile` | Wide package artwork. |
| `preview_0` through `preview_9` | Ten optional screenshot slots. Missing slots don’t shift later ones. Use the numbered fields, not a `previews` array. |
| `preferredArtwork` | Editor accepts a hint such as `"tile"` or `"preview"`. It isn’t required and shouldn’t be relied on to force an image placement in this build. |
| `requires` | Package relationships for dependency review. See below. |
| `conflicts` | Package relationships that identify conflicting packages. |
| `replaces` | Array of old package IDs that this package declares it replaces. This is not permission to delete existing USB files. |

**Artwork:** Put images in the repository and use paths like `assets/icon.png`, or use a supported direct GitHub image URL. Use PNG, JPEG, or WebP under 4 MiB per file. Start with a square icon, wide tile, and a 16:9 preview. An `artwork` object containing `icon`, `tile`, and numbered previews is also accepted on import; the flat fields in the example are the exported form and take precedence. Missing artwork doesn’t stop a package from being listed.

**Not manifest settings:** The current SPARK schema has no standalone package `version` or `license` field, custom log-category declaration, or install scripts. Release versions come from GitHub and the archive’s own metadata; a description can link to licensing or document compatibility.

### Dependency and conflict entries

Use a string such as `"example.palette >=1.0"`, or use an object:

| Object field | What it does |
| --- | --- |
| `id` | **Required.** The other package’s actual package ID. |
| `version` | Optional version constraint, e.g. `">=1.0 <2.0"`. Omit when any version is acceptable. |
| `reason` | Optional explanation for the person reviewing the packages. |
| `repository` | Optional GitHub repository restriction for the matching package. |
| `bundled` | Optional Boolean. Use `true` on a requirement only when the required package must come from the same physical bundle. Don’t set it for a dependency a user can install separately. |

Keep release-specific requirements consistent with `mod.json`. SPARK reviews these relationships; adding text to the catalog doesn’t change an archive’s contents.

### Rules inside distribution

| Field | What it does |
| --- | --- |
| `assetPattern` | Case-sensitive match against the GitHub release asset’s **filename**, not a URL or path. `*` matches any number of characters, `?` one. Avoid matching the same asset with multiple rules. |
| `format` | `standalone`, `wrapper`, `bundle`, or the special `framework-update`. |
| `packages` | Array of catalog `id` values delivered by this asset. IDs must exactly match your entries. |
| `members` | For wrappers and bundles: one object per package with `package` (catalog ID) and `path` (exact relative path inside the outer ZIP). Use forward slashes; don’t start with `/` or use `..`. |

| If the release contains… | Use this format |
| --- | --- |
| One installable ZIP, with its own `mod.json` at the root | `standalone`: one package ID, no member paths. |
| An outer ZIP containing one installable package ZIP | `wrapper`: map the inner file, such as `HMGAPI/updates/my-mod.zip`. |
| An outer ZIP containing several installable package ZIPs | `bundle`: map each inner file separately. |
| The official Open-HMG self-update ZIP | `framework-update`: reserved for `Open-HMG/HMG-API`, package ID `hmgapi`, and pattern `hmgapi-*-update.zip`. No members. It does not map fresh installers. |

The [official Core update example](examples/Open-HMG.update.manifest.json) shows the special fourth format separately because it isn’t valid in a third-party publisher manifest.

Matching a filename isn’t the same as verifying the ZIP. SPARK still inspects the archive and checks its identity before transferring it. A manifest cannot authenticate a package, supply trusted author keys, or bypass integrity checks. SPARK checks for signature material and warns if it is missing; HMG-API validates signatures and author trust. Test-key and release-key signature material receive the same transfer treatment. No manifest schema change is needed.

## Catalogs with more than one repository

A community catalog wraps individual manifests in a single file. Copy the [two-repository example](examples/Spark-Repositories.json). Each inner manifest needs its own `schemaVersion`, explicit `repository` URL, and `packages`.

| Catalog field | Value |
| --- | --- |
| `schemaVersion` | `1` |
| `kind` | Exactly `"spark-repositories"` |
| `repositories` | List of individual manifests, with no duplicate repository URLs. |

Open [Using repository manifests](guides/repositories.md) for the import, linking, and troubleshooting steps.

---

Implementation: [manifest parser and release mapping](../desktop/src-tauri/src/sources.rs), [relationship fields](../desktop/src-tauri/src/relations.rs), [artwork loader](../desktop/src-tauri/src/artwork.rs).

## Regression fixture

The [live test manifest](https://github.com/Nyx-Asteria/Spark-Desktop/blob/Test-Manifest/Spark-Test-Manifest.json) provides custom artwork, ten screenshots, relationship examples and specific upstream release mappings. It uses the HMG-API repository identity and synthetic metadata; do not deploy its packages to a head unit as a test. Use an isolated source configuration rather than replacing your normal HMG-API listing. The offline fixture in `desktop/tests/fixtures/manifest` covers additional distribution layouts.
