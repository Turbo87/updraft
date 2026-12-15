# Website

Status: Current website and deployment

The `site` directory contains the download page for the nightly APK. It is
static HTML without a build step. The `website.yml` workflow deploys the
directory to GitHub Pages at <https://turbo87.github.io/updraft/> when a change
to it reaches `main`.

The download button links to the APK of the
[`nightly` release](android.md#nightly-release). The page reads the build date
and the file size from the GitHub API in the browser of the visitor. A new
nightly build does not need a new deployment.

The logo and icon files are copies from [`docs/brand`](../brand/README.md).
`qr.svg` contains the URL of the page. Replace it when the URL changes.

`og-image.png` is the image that link previews show. Its size is 1200 x 630
pixels. It does not name the release channel, because "Nightly" is not part of
the brand name. The `og:url` and `og:image` tags in `index.html` need absolute
URLs. Update them when the URL changes.

Use a local HTTP server to preview the page:

```console
python3 -m http.server --bind 127.0.0.1 --directory site
```
