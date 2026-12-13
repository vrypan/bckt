# Changelog

## [0.8.3]

### Fixed

- **Listing pages load attachments from the site being viewed.** Since 0.8.2,
  images and downloads in post bodies used the full `base_url` on the
  homepage, numbered pages, tags, and archives, so `bckt dev` loaded them from
  the live site and unpublished ones were broken. Listings now use
  root-relative URLs (`/2026/01/01/post/image.png`), including the subpath
  when `base_url` has one. Feeds keep absolute URLs; individual post pages are
  unchanged.

The next `bckt render` updates existing listing pages; `--force` isn't needed.

## [0.8.2]

A correctness release: stale output, invalid feeds, and a few ways to lose
work are fixed. Two upgrade steps are worth knowing about; see **Upgrading**.

### Fixed

- **Obsolete generated files are removed.** Deleting, renaming, or
  `.bcktignore`-ing a post, or removing an attachment, page, or `skel/` file,
  used to leave its old output in `html/`, even after `render --force`. bckt
  now records which files it generated and removes only those that are no
  longer produced; files you put in `html/` yourself are never touched.
  Partial renders (`--posts`, `--static`) only reconcile what they build. A
  failed render is retried safely: the next successful render cleans up
  whatever the failed one wrote and rewrites everything.
- **RSS feeds are valid XML.** All bundled themes inserted item titles,
  excerpts, links, and enclosure attributes unescaped, so an `&` in a title
  broke the feed. They now use the new `xml_escape` filter.
- **CDATA splitting no longer drops a character.** A literal `]]>` in a post
  body came out of feed readers as `]>`.
- **Homepage pagination stays current.** Adding or removing posts left older
  numbered pages with stale page totals and prev/next links until a forced
  render.
- **Attachment links work on listing pages.** Images and downloads in post
  bodies were post-relative, so they broke on the homepage, numbered pages,
  tags, and archives. Listings now use absolute attachment URLs; individual
  post pages are unchanged.
- **`archive_years` changes refresh every page.** A new year or changed
  per-year count now invalidates cached post and listing pages, not only the
  archives. Body-only edits stay incremental.
- **An empty site renders an empty homepage** instead of keeping the last one.
- **`bckt dev` watches `pages/`**, so editing a standalone page rebuilds and
  live-reloads.
- **`bckt init --demo` preserves existing files.** Rerunning it overwrote
  `bckt.yaml` and matching posts/pages; now existing files win, then demo
  content, then theme defaults.
- **Theme installs no longer destroy the current theme on failure.** A
  corrupt archive, empty source, or copy error used to leave you with no
  theme; the new theme is now staged completely before the old one is
  replaced, and restored if the swap fails.
- **`bckt-new` rejects invalid dates.** An unparseable `--date` was written to
  front matter as-is (breaking the next render) while the directory used
  today's date. It now errors and creates nothing.
- **Generated front matter is valid YAML.** `FrontMatter::render` quotes every
  scalar field, writes tags as a list (a comma inside a tag no longer splits
  it), and escapes newlines and control characters.
- **`parse_offset` no longer panics** on multibyte input such as `+€a`; it
  returns an error and `parse_datetime` returns `None`.

### Added

- `xml_escape` template filter for XML text and attributes. Unlike `|e`, it
  also escapes values marked safe, such as `base_url`.

### Upgrading

- **Leftover files from before this release** (old attachments, pages,
  static files, or output from a site whose cache was deleted) can't be
  identified safely. Remove them once with `bckt clean && bckt render`.
- **Installed themes are not updated automatically.** To get the RSS
  escaping fix, reinstall and reapply your theme
  (`bckt themes install <theme> --force`, then
  `bckt themes use <theme> --force`), or apply the same `xml_escape` edits to
  your own `rss.xml`. See `docs/templates.md`.

## [0.8.1]

### Fixed

- **`bckt dev` no longer rebuilds in an endless loop on Linux.** The inotify
  backend reports every file *open* in the watched directories, so the
  renderer's own read-only opens of `posts/`, `templates/`, and `skel/` during
  a rebuild retriggered the watcher, which triggered another rebuild, forever.
  The watcher now ignores access events; real edits still trigger rebuilds
  (a save always emits a modify event too). macOS was never affected —
  FSEvents does not report opens.

### Changed

- `atproto_tid` builds its output string via infallible ASCII conversion
  instead of UTF-8 validation with a panic path. Output is byte-identical;
  the frozen test vector is unchanged.

## [0.8.0]

This release makes `bckt` usable as a library so companion tools can write
posts that bckt will render, without reimplementing the on-disk format. There
are no changes to rendering, themes, or the CLI.

### Added

- **`post` module, published as a library API**: the on-disk post contract —
  slug derivation (`slugify`), front matter (`FrontMatter`, `yaml_quote`), date
  parsing (`parse_datetime`, `parse_offset`, `date_prefix`, `format_rfc3339`),
  and project layout (`find_project_root`, `post_dir`, `post_file`) — is now a
  public module rather than binary-private helpers. Companion tools depend on
  it directly instead of duplicating the format.
- **`render` feature (on by default)**: gates the render pipeline, templates,
  themes, dev server, and CLI. A tool that only writes posts depends on bckt
  with `default-features = false` and pulls in 9 crates instead of 170 —
  `anyhow` and `time` and their transitives, nothing else. Both binaries
  declare `required-features = ["render"]`, so default builds and releases are
  unchanged.
- CI now builds, lints, and tests `--no-default-features`. Nothing in a normal
  build exercises that path, so it would otherwise rot silently and only
  surface when a companion tool failed to build against a published bckt.

### Changed

- `slugify` was duplicated between `utils.rs` and `bckt-new`, and
  `find_project_root` between `config/project.rs` and `bckt-new`; each collapses
  to one implementation in `post`. The surviving implementations match the
  previous behaviour exactly — permalinks and tag URLs are unaffected.
  `src/config/project.rs` is removed and `config::find_project_root` re-exports
  `post`'s.
- `bckt-new` writes one blank line between the front matter and the body
  instead of two. Cosmetic; rendered output is identical.

## [0.7.7]

### Added

- **`atproto_tid(date, slug)` template function**: derives a deterministic
  13-character atproto record key (TID) from a post's publication date and
  slug, so a bckt blog can be mirrored to Bluesky at a predictable record key —
  bckt computes the key at build time and both the page and the poller agree on
  it without runtime coordination. The mapping is frozen: the output becomes a
  live PDS record key and a URL embedded in deployed pages, so it will not
  change across versions. Not byte-compatible with `goat` (blake3 vs sha256).
  Documented in `docs/custom_filters.md` alongside `now`.

### Documentation

- README: removed a dead "(see Extras)" link left over from the deleted Extras
  section, linked the Getting Started guide from the Documentation section, and
  fixed a typo and some spacing.
- Post image examples no longer show an `images/` subfolder inside the post
  directory — attachments are referenced relative to the post folder and the
  common layout is flat (`![](photo.jpg)`). Subfolders still work and this is
  now noted explicitly.

## [0.7.6]

### Changed

- **`bckt-new` names the content file after the slug**: new posts are now
  scaffolded as `posts/<YYYY>/<YYMMDD-slug>/<slug>.md` (previously the Markdown
  file repeated the dated directory name, `<YYMMDD-slug>.md`). The post
  directory is unchanged. Existing posts are unaffected — any `.md`/`.html`
  filename is still discovered.

### Documentation

- Updated the Getting Started guide and reference docs to match the `bckt-new`
  filename change, and corrected pre-existing inaccuracies (install version,
  `bckt-new` prompt session, attachment map ordering, `base_path` asset refs).
- Fixed `themes/AGENTS.md`: removed the stale top-level theme `assets/`
  directory (assets are served from `skel/assets/`), corrected the
  `bckt themes use` mechanism, and dropped references to the non-existent
  `themes download` command and unused `theme.yaml`.

## [0.7.5]

This release is mostly performance work on the render pipeline plus a few
correctness fixes. Several changes alter cache-key/digest formulas, so the
first render after upgrading re-renders everything once and then settles into
fast incremental rebuilds.

### Added

- **Duplicate permalinks are now a hard error**: two posts resolving to the
  same `/YYYY/MM/DD/slug/` (via a front-matter `slug:` override or a copied
  post directory) previously let one silently overwrite the other, so a post
  vanished from the site with no diagnostic. The build now fails, naming the
  colliding permalink and both source directories, so the collision gets fixed
  rather than hidden.

### Fixed

- **Errors print their full cause on exit**: a wrapped failure — notably
  `bckt dev`'s "initial render before dev server failed" — now shows the
  underlying reason (e.g. which duplicate permalink) instead of only the
  outermost message.
- **Panic on malformed timezone offsets**: a front-matter date whose trailing
  offset held a multibyte character (e.g. `+1½0`) panicked with a char-boundary
  error and crashed the whole build; it now reports the normal "invalid offset"
  error naming the file.
- **Listing pages no longer re-render nondeterministically**: post attachment
  metadata was serialized from a `HashMap` in per-process-random order, so tag
  and archive pages re-rendered a shifting random subset on every incremental
  build (churning mtimes). Attachment ordering is now stable.

### Performance

- **Rendered markdown is cached**: unchanged posts skip comrak entirely on
  incremental rebuilds, keyed by a content hash, and each content file is read
  once per render instead of twice. This is the largest win for big blogs and
  the `bckt dev` loop.
- **The search index is rewritten only when it changes**: its digest previously
  included a per-render timestamp, so the (usually largest) output file was
  reserialized and rewritten on every render, defeating mtime-based deploys.
- **Feeds and the sitemap are rewritten only when their content changes**, and
  stale `rss-<tag>.xml` files are removed when a tag leaves `rss_tags`.
- **Each post's summary is built once per render** and shared across the
  homepage, tag, archive, and feed renderers instead of 4–6 times — each build
  previously re-ran `fs::metadata` on every attachment and rescanned each body.
- **`date_format` parsing is cached** instead of re-parsed for every formatted
  date.
- **Static-asset (`skel/`) change detection hashes metadata** (path + length +
  mtime) instead of reading every file's bytes on every render.
- **The dev-server watcher is debounced**: a single editor save (which emits
  several filesystem events) now triggers one rebuild instead of two
  back-to-back.

## [0.7.4]

### Added

- **`archive_years` template global**: every template (index, posts, tag/archive
  pages, and standalone `pages/`) now receives an `archive_years` list sorted
  newest-first. Each item exposes `year` (int) and `count` (int, number of posts
  that year), making it straightforward to build a year navigator in shared
  sidebar chrome without extra context plumbing.

### Fixed

- **Homepage and paginated pages now re-render when a post's body changes**:
  incremental rebuilds (`bckt render`) previously compared only post identifiers
  (date + slug) when deciding whether to regenerate index pages. Editing a
  post's body left the homepage showing stale content until `--force` was used.
  The cache now hashes the full rendered summaries, consistent with how tag and
  year/month archive pages already worked.
- **`bckt-new` no longer tags new posts with `en`**: when `--tags` was omitted
  and the prompt was accepted without input, new posts were silently written with
  `tags: en` (a copy-paste leftover from the language-default logic). The default
  is now empty — posts have no tags unless the user supplies them.

## [0.7.3]

### Changed

- **`BCKT_THEME_PATH` renamed to `BCKT_SHARE_PATH`**: it now points to a bckt
  data root containing `themes/` and `demo/` subdirectories, rather than a
  themes directory directly. Release archives and the Homebrew formula now
  preserve this `share/bckt/{themes,demo}/` layout.
- Theme and demo lookup now derives a single data root from the executable's
  on-disk layout (Homebrew keg vs. tarball/zip) instead of probing multiple
  candidate paths, so no non-existent path is ever searched.

## [0.7.2]

### Added

- **`bckt init --demo <name>`**: populate a new project with sample posts and
  pages. Two demo sets ship with the release — `microblog` (short notes, good
  for `micro`/`microx`) and `articles` (long-form posts, good for `modern`,
  `bckt3`, `plain`, `rntz`). Demo content is resolved from `demo/<name>/`
  on the theme search path.
- **`themes/AGENTS.md`**: guidance file for AI coding agents building or
  modifying bckt themes. Reference it in your prompt with the GitHub URL.

### Changed

- **`BCKT_THEME_PATH` renamed to `BCKT_SHARE_PATH`**: it now points to a bckt
  data root containing `themes/` and `demo/` subdirectories, rather than a
  themes directory directly. Release archives and the Homebrew formula now
  preserve this `share/bckt/{themes,demo}/` layout.
- Theme and demo lookup now derives a single data root from the executable's
  on-disk layout (Homebrew keg vs. tarball/zip) instead of probing multiple
  candidate paths, so no non-existent path is ever searched.
- Release workflow now runs manually only (removed automatic push-tag and
  pull-request triggers).
- Themes: replaced hardcoded `px` root font-size with `rem` in `micro`,
  `microx`, `modern`, and `plain` so layouts scale with the user's browser
  font preference.
- `microx`: improved search panel styling for dark mode — `appearance: none`
  on form controls, elevated surface background, focus outline, card-style
  panel with padding, and a text-link style for the "More options" toggle.

## [0.7.1]

### Changed

- `bckt themes install` now resolves bare theme names (e.g. `bckt themes
  install microx`) via the theme search path (`BCKT_THEME_PATH`, executable
  directory, `<prefix>/share/bckt`), in addition to explicit `.zip` and
  directory paths.

## [0.7.0] - 2026-06-16

### Removed

- **`bckt-fc` binary**: the Farcaster companion command was removed. Theme
  rendering of `type: farcaster` posts is unchanged.
- **Remote theme download**: `bckt themes download` and the `--theme-url` /
  `--theme-github` / `--theme-tag` / `--theme-branch` / `--theme-subdir`
  flags are gone. Themes are now installed from local `.zip` archives or
  directories. All network code (and the `ureq` dependency) was removed.
- **`paginate_tags`** config key: it was never read by the renderer.
- **Automatic language detection**: language now comes from the `language:`
  front-matter field, falling back to `search.default_language`. Dropped the
  `whatlang` and `isolang` dependencies.
- **`theme.yaml`** theme metadata files (were never read).

### Added

- **`bckt themes install <path>`**: install a theme from a local `.zip` or
  directory.
- **`bckt init --theme <zip|dir|name>`**: choose the starter theme.
- **Theme search path**: `BCKT_THEME_PATH`, the executable's directory, and
  `<prefix>/share/bckt` (so Homebrew/prefix installs are auto-discovered).
- Theme archives for every bundled theme are attached to releases, and the
  themes are bundled into the release archives.

### Fixed

- **`bckt themes use` no longer destroys `pages/`**: only `templates/` and
  `skel/` are replaced; user pages are preserved.

### Changed

- Theme `assets/` were folded into `skel/assets/`; the renderer no longer
  treats theme assets specially.
- Consolidated `extract_base_path` and `split_csv` into `utils`, and the three
  cache-cleanup functions into one helper.

### Dependencies

- Removed `ureq` and `whatlang`/`isolang`.
- `tempfile` moved to dev-dependencies.

## [0.6.5] - 2026-05-01

### Fixed

- **Memory leak in dev mode**: template strings were kept alive for the entire process lifetime via `Box::leak`. Templates are now managed with `Arc<HashMap>` + minijinja's `set_loader`, so they are freed correctly on each rebuild.
- **Silent attachment errors**: missing attachment files were silently ignored. They are now reported as errors.
- **Tag RSS feed ordering**: posts in tag feeds were reversed before filtering, producing wrong results when tags were a subset of all posts. Filtering now happens before reversing.
- **Unnecessary clones in cache cleanup**: removed redundant `clone()` calls before byte-vector construction in four cache cleanup functions.

### Changed

- Duplicate language detection logic (`language_lookup`, `canonical_language`, `sanitize_language`) consolidated into `src/language.rs`.
- Duplicate `slugify` function consolidated into `src/utils.rs`; `tag_slug` in the listing renderer delegates to it.
- `att_to_absolute` rewritten with slice advancement instead of byte-index arithmetic; attribute value scanning uses `str::find` instead of a character loop.
- `build_attachments_meta` extracted to eliminate duplicate `fs::metadata` calls in post rendering.

### Dependencies

- `anyhow` 1.0.100 → 1.0.102
- `blake3` 1.8.2 → 1.8.5
- `clap` 4.5.48 → 4.5.60
- `comrak` 0.45 → 0.52
- `minijinja` 2.12.0 → 2.19.0 (added `loader` feature)
- `notify` 6.1 → 8.2
- `serde_json` 1.0.145 → 1.0.149
- `tempfile` 3.23.0 → 3.27.0
- `time` 0.3.44 → 0.3.47
- `ureq` 2.9 → 3.3
- `url` 2.5.7 → 2.5.8
- `whatlang` 0.16 → 0.18
- `zip` 0.6 → 8.6
