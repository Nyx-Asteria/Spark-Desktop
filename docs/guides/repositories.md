# Using repository manifests

[All guides](../README.md) · [Manifest field reference](../SPARK-MANIFEST.md)

A **repository** is where a project publishes releases. A **manifest** tells SPARK how to list those packages and match release files. A **catalog** is one manifest that groups several repositories.

## Import the community catalog

1. Open **Repositories**.
2. Paste this URL into the Add box:

   ```text
   https://raw.githubusercontent.com/Nyx-Asteria/Spark-Desktop/Custom-Manifests/Spark-Repositories.json
   ```

3. Click **Add** and review the imported repositories. Approve the import. SPARK enables and refreshes new repositories one at a time, then updates Package Hub. Existing sources are unchanged. If GitHub limits requests, choose Continue Import when access is available or Finish Later. Other failures also offer Skip, which leaves that repository disabled.

You can add a regular GitHub repository URL in the same box. For a standalone manifest, use its direct HTTPS JSON link or its GitHub JSON file link. Don’t paste a GitHub release, branch, or ZIP link into this box.

## Add, refresh, or link?

| Choose | When to use it |
| --- | --- |
| **Add** | Bring in a repository or import a manifest, including missing repositories. Existing sources aren’t replaced just because you import the same catalog again. |
| **Refresh** | Refresh one repository, including its linked manifest when applicable, release metadata and artwork. |
| **Refresh Pending** | Resume an interrupted refresh queue, or retry enabled sources without discovery or with release errors. |
| **Refresh All** | Resume an interrupted refresh queue, or refresh every enabled repository. It does not re-add deleted sources. |
| **Link existing imports** | Associate matching repositories you already imported with the community catalog. Review changes before applying them. This doesn’t import missing repositories. |

## Try or edit your own listing

- **Publish it:** Put `Spark-Manifest.json` at the root of your public repository’s default branch. Start with the [single-package example](../SPARK-MANIFEST.md#start-with-one-package).
- **Apply a local override:** Use the pencil next to a repository to open the manifest builder. Edit the fields or JSON, then choose **Apply locally**. That updates SPARK’s listing without editing GitHub.
- **Share it:** Save the JSON from the builder. If you host it for URL import, include the explicit `repository` field and share a direct HTTPS link to the JSON. Use the [catalog example](../examples/Spark-Repositories.json) for more than one repository.

## Fix common problems

| You see | Check |
| --- | --- |
| Invalid JSON | Use double quotes and remove comments or trailing commas. Start with a [known-good example](../SPARK-MANIFEST.md). |
| Repository unavailable | Use the public `https://github.com/owner/repo` URL. Links to private releases or redirects aren’t a supported substitute. |
| No matching asset | Compare the exact uploaded filename with `assetPattern`. Check capital letters, wrapper suffixes and overlapping rules. |
| An image is missing | Check the relative path on the default branch, or a supported direct GitHub image URL. Use PNG, JPEG, or WebP. |

For a failed batch refresh, choose **Continue Refresh** to retry the current repository, **Skip** to advance, or **Finish Later** to retain the current position. Either refresh button resumes the saved queue (including after restarting SPARK); completed repositories are not fetched again. Removed or disabled repositories are skipped. A new batch can start after the saved queue finishes. The USB Library metadata-only check does not consume the saved full-refresh queue.

If you finish an interrupted import later, enable remaining disabled repositories as needed and use Refresh Pending. GitHub requests are unauthenticated in 1.0; repeated refreshes can exhaust the API allowance. USB Library's Check for updates uses a lighter release metadata check.
