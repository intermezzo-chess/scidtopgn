# The documentation site

This directory builds the [scidtopgn documentation site](https://intermezzo-chess.github.io/scidtopgn/) with [Eleventy](https://www.11ty.dev/) and the [LibDoc](https://github.com/ita-design-system/eleventy-libdoc) starter. GitHub Pages publishes it from `main`.

The pages here are the only copy of the user guides, the SCID format reference, and the compatibility documentation. The files in `docs/` that held them before, and `SCID_DATABASE_FORMAT.md`, are link pages that point here. Contributor documents, such as `CONTRIBUTING.md`, `docs/RUST.md`, and `docs/RELEASING.md`, the dated reports in `docs/`, and the format audit stay in the repository and aren't part of the site.

## Commands

The site needs Node.js 24, as `.nvmrc` says; CI reads the version from it. Rust work needs none of this. From this directory:

| Command | What it does |
|---------|--------------|
| `npm ci` | Installs the exact packages of `package-lock.json` |
| `npm run dev` | Serves the pages at <http://localhost:8080/scidtopgn/>, under the same prefix as production, and rebuilds them on change. It doesn't build the API reference, so its links fail here |
| `npm run build` | Builds the site as it is published into `_site/`: the pages, and the library's Rustdoc in `_site/api/`, built with `cargo doc` with warnings denied. `npm run build -- --no-api` builds only the pages |
| `npm run check` | Checks the built site without the network, as described below. Run `npm run build` first |

`npm run build` uses the `cargo` on the `PATH`; set `RUSTUP_TOOLCHAIN` to choose the toolchain, as CI does. It puts Rustdoc's build in `target/site-doc`, apart from the usual `target/doc`.

## Writing pages

Each page is a Markdown file under a section's directory: `getting-started/`, `cli/`, `library/`, `format/`, and `compatibility/`, with `index.md` at the top. Its front matter gives:

```yaml
title: "Export games"                    # the page's title and heading
description: "..."                       # for search results and link previews
permalink: cli/export/index.html         # its URL, below /scidtopgn/; never change one that is published
eleventyNavigation:
    key: "Export games"                  # its name in the menu, unique on the site
    parent: "CLI"                        # the key of the page it is under
    order: 1                             # its place among its parent's pages
```

Each section's `<section>.11tydata.json` gives its pages the layout `scidtopgn_page.liquid`, makes Eleventy read them as plain Markdown, so `{{` and `{%` in a page are text, not templates, and dates each page by its last commit (`date: git Last Modified`), which LibDoc shows as "Last modified". A page outside these directories, such as `index.md`, sets all three in its front matter. The dates need the repository's full history, so the workflows check it out with `fetch-depth: 0`.

- **Links between pages** are absolute paths without the prefix, such as `/cli/export/` or `/format/si4/entries/#name-ids`. Eleventy adds `/scidtopgn` when it builds. The API reference is below `/api/scidtopgn/`.
- **Heading IDs** are made by LibDoc, not GitHub: every character that isn't a letter or a digit becomes `-`, so `Names that aren't UTF-8` is `#names-that-aren-t-utf-8`. Code in a heading adds `code` to its ID, so headings have none. Check an ID in the built page before linking to it.
- **Links to files of the repository** are absolute GitHub URLs on `main`, such as `https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md`, because the site isn't served from the repository.
- **Every code block names its language.** Use `text` for diagrams, hex dumps, pseudocode, and output.
- **`rust` blocks are run as doctests** by `cargo test`. A page with one must be listed in the `site_examples` module of `crates/scidtopgn/src/lib.rs`. Rustdoc's hidden `# ` lines would show on the site, so write each example in full, with a `main` that returns a `Result`, and use `tempfile` for files. An example that can't run says why, and is marked `no_run` or `ignore`.
- **`console` blocks are run as command-line sessions** by `crates/scidtopgn-cli/tests/site_examples.rs`, on Unix: lines starting with `$ ` are commands, and the lines after each are what it writes to stdout and stderr together. A page's commands run in order, in a temporary directory of its own holding copies of the fixtures in `tests/data`, and each must exit with status 0. Show a failure's status with `; echo "exit status $?"`. Use `bash` blocks for commands that aren't run, such as those on a user's own database.
- Pages moved from `docs/` keep their checked text. Change what they say only when it is wrong, with the evidence.

## What the check covers

`npm run check` reads `_site/` and the Markdown, and reports:

- a link, image, script, style sheet, CSS `url()`, or search index entry that doesn't resolve to a file under `/scidtopgn/`, or a fragment that names no element of its page, including in the API reference;
- a link to a file of this repository on GitHub's `main`, including each page's edit link, whose file isn't in the checkout;
- a link to the published site from the repository's Markdown or Rust sources, such as the link pages in `docs/`, that this build doesn't have;
- a page without a permalink, a code block without a language, and a page with a `rust` block that `lib.rs` doesn't run, or the other way round.

It doesn't check external links. CI's **Docs** job builds the site and runs the check on every pull request.

## Deployment

`.github/workflows/pages.yml` builds the site with `npm run build` on each push to `main`, and on manual runs, and deploys `_site/` to GitHub Pages. Only its deploy job can write to Pages. Pull requests build and check the site in `ci.yml`, but never deploy it.

Each page names the commit it was built from, from `GITHUB_SHA` in CI or `git rev-parse HEAD` locally (`_data/scidtopgn.js`).

## LibDoc

The site started from LibDoc **v0.15.1**, from <https://github.com/ita-design-system/eleventy-libdoc>, tag `v0.15.1`, commit `4772705839286769e233c7a447396979644cf3f5`. The release tarball's SHA-256 is `6d1940974457b3393e337eedd25bb49d79d5725f6ba2f744372d741642805745`. LibDoc is under the MIT license, in `LIBDOC-LICENSE`.

These files are LibDoc's, copied unchanged unless listed below: `.eleventy.js`, `_data/libdoc*`, `_includes/libdoc_*.liquid`, `_includes/sandbox.liquid`, and `core/`.

### Local changes

- `core/assets/css/ds__defaults.css`: the three `url('/core/assets/icons/…')` icons are `url('../icons/…')`, relative to the style sheet, so they load below `/scidtopgn/`. LibDoc's absolute URLs miss the prefix.
- `package.json`: renamed `scidtopgn-site`, private, with the `dev`, `build`, and `check` scripts and `engines`. The dependencies are LibDoc's.
- `package-lock.json`: LibDoc's, with only the root package's name, license, and `engines` changed.
- `settings.json`: this project's title, links, base path, and highlighted languages. `htmlBasePathPrefix` is `/scidtopgn` without a final `/`, because LibDoc adds paths such as `/core/…` to it, and `productionUrl` and `developmentUrl` are `/scidtopgn/`, so that pages link below the prefix.
- `.eleventyignore` leaves out LibDoc's blog, tag, and feed templates in `core/`, and this README.
- Left out: LibDoc's demonstration pages (`hello-*.md`), `sandboxes/`, its `assets/`, and its README.

### Added for scidtopgn

- `_includes/scidtopgn_page.liquid`: LibDoc's page layout with a note on what the site documents and the commit it was built from, and the system's monospace font for code blocks, because LibDoc's font has no box-drawing characters and joins hyphens.
- `_data/scidtopgn.js`: the repository and the commit for that note.
- `<section>/<section>.11tydata.json`: each section's layout, Markdown-only reading, and dates.
- `assets/scidtopgn.png`, `assets/scidtopgn.gif`, and `favicon.png`: copies of the repository's `assets/`, because Eleventy copies only files below this directory, and its image plugin would otherwise download them at each build.
- `scripts/build.mjs` and `scripts/check.mjs`: the build and the check.
- `.nvmrc`, `.gitignore`, and this README.

### Upgrading LibDoc

LibDoc is upgraded by replacing its files, as its README describes:

1. Download the new release's tarball from <https://github.com/ita-design-system/eleventy-libdoc/releases>, and record its tag, commit, and SHA-256 above.
2. Replace LibDoc's files listed above with the release's, and `LIBDOC-LICENSE` with its `LICENSE`.
3. Apply the local changes above again, unless the release made one unnecessary.
4. Compare the release's `package.json` and `package-lock.json` with the ones here. Copy its dependencies into `package.json`, then copy its lock file and change only the root package's name, license, and `engines`. Check that `npm ci` leaves it unchanged.
5. Compare its `settings.json` and `.eleventyignore` with the ones here for new settings and templates.
6. Run `npm ci`, `npm run build`, and `npm run check`, and look through the pages in `npm run dev`: the menu, search, both color schemes, and a wide table.
