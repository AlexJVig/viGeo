# Release 0.1

Milestone M14 is the first release of viGeo, version 0.1.0. This page says what
the release holds, how it is made and checked, what cannot be undone once it is
made, and why the public page is on GitHub Pages. It is the page to follow at
the release. A step that has not happened when this is read is marked "at the
release".

Every step that leaves this machine needs the owner's go, each one apart: each
push, the merge of the pull request, turning on GitHub Pages, each run of the
workflow that deploys the page, the publish on crates.io, the tag with its
GitHub release, and the text of the repo's "About" box. Nothing is merged into
`main` or published before the first cycle run that sees edition 100 of the
FAA's charts, dated 12/24/2026, has been read. A sheet that changed is
corrected first ([chart-cycle.md](chart-cycle.md)). The commits of M14 are on
GitHub since 2026-12-22, on the branch `claude/m14-release-0.1`, in a pull
request into `main` that is not merged. The chart cycle builds viGeo from
`main`, so it does not run this program until the merge.

## What release 0.1 holds

- **Nine crates at 0.1.0.** They are published together: `vigeo` (the program),
  `vigeo-core`, `vigeo-faa-charts`, `vigeo-format-geotiff`,
  `vigeo-format-pmtiles`, `vigeo-format-png`, `vigeo-proj`, `vigeo-tiles` and
  `vigeo-warp`. Seven of them were on crates.io at 0.0.2 since 2026-11-28.
  `vigeo-format-pmtiles` and `vigeo-faa-charts` are new there. The program
  depends on both, so both must be published for it to install.
  (Since 2026-12-24 two of the nine are on crates.io at 0.1.0, ahead of the
  others: `vigeo-core` and `vigeo-format-geotiff`, as they are with the
  reading of elevation files ([elevation.md](elevation.md)). The owner said
  so that day. The reader went on to 0.1.1 the same day, with a repair, and
  has a version of its own in its manifest since then. The program's
  manifest asks for 0.1.0 or later of it, and the lock file has 0.1.1. The
  other seven are published from a tree that has those two
  crates as published, and are named one by one, as under "If the upload
  stops": `cargo publish --workspace` would stop at a crate that is there
  already.)
  [crates.md](crates.md) says what each crate does.
- **The program, from crates.io.** `cargo install vigeo --locked` is the one
  way to install it. The crates name Rust 1.100 as the lowest version, which is
  the one version that was tested (see "The Rust version" below).
- **A GitHub release, `v0.1.0`,** with notes and nothing else: what viGeo is,
  the install line, the address of the public page, the comparison in three
  lines, "not for navigation" and a link to the changelog. GitHub adds the
  source by itself. The chart cycle's releases hold the tiles, and are not
  releases of the program.
- **The public page,** on GitHub Pages: the Washington sectional of edition 99,
  tiled by viGeo and by GDAL, in two maps that move together, with the tiling
  page of the browser in the same site (`site/`, `browser/`, `scripts/page.sh`
  and `.github/workflows/page.yml`).
- **The README,** written for a stranger, and the workflow that plays the
  stranger (`.github/workflows/stranger.yml`).

**No built programs.** 0.1 has no program file to download, for these reasons:

- A built program must carry the notices of all that is in it. For Rust's
  standard library, and on Linux for musl and LLVM's libunwind, the Rust project
  has no page that says what a program must carry, and its own list
  (`COPYRIGHT-library.html`) names neither musl nor libunwind.
  [THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md) says in its second part
  what the program holds, and what it does not cover.
- A macOS program that was fetched with a browser and is not notarized is
  refused by Gatekeeper. `spctl` said "rejected" for our own build. Notarizing
  needs Apple's developer program, 99 USD a year.
- It needs a release workflow. No program for Linux on x86-64 and none for
  Windows was ever built here.
- The "done when" of M14 is that a stranger can install viGeo and tile a chart
  from the README alone, and `cargo install` does that.

**The Rust version.** Only Rust 1.100.1, which `rust-toolchain.toml` pins, was
ever used to build viGeo. By reading, the lowest version is 1.88: `weezl 0.2.1`
asks for it, and the code uses `as_chunks` and one let chain, both of 1.88. No
older Rust was run. The crates name 1.100 for three reasons. It is the one
version that was tested. From Cargo 1.100, `cargo install` uses the lock file in
the package by itself, and an older Cargo does that only with `--locked`. The
lock file holds `weezl`, `miniz_oxide` and `adler2` at the versions that give
the tested bytes: another `miniz_oxide` may compress a tile into other bytes.
And a stranger with an older Rust gets one line from Cargo that names the
version. The words of that line were not run. Lowering the number later breaks
nothing, and raising it would. `rust-toolchain.toml` does not apply to
`cargo install` of a crate, so the stranger's Rust is whatever rustup gives
them.

## How the release is made

The steps are in this order. Each has its check. Rules behind the order:

- Publish on crates.io before the tag. If the publish shows a fault, the fix is
  a new commit, and a tag made earlier would have to move.
- Publish from a clean tree, at a commit that is pushed and whose CI passed. The
  tag goes on that same commit.
- The crates' READMEs are final before the publish, because crates.io keeps
  each README as it is at that moment. Each crate has its own README, with full
  addresses only: a link without one would break there.

1. **Read edition 100's run.** The first cycle run that sees edition 100 is read
   to the end. Check: it passed, or the sheet that changed was corrected and the
   run passed again.
2. **Merge the pull request** that holds the commits of the release, with the
   owner's go. CLAUDE.md has Claude's advice on the kind of merge. Check: CI
   passes, all jobs. (The owner made this step himself on 2026-12-22, with
   "Rebase and merge", before step 1. Step 1 is still to come. By Claude's
   reading it comes before step 7, the publish. The changelog has the ids
   that the commits have on `main`.)
3. **Put the page on the web.** With the owner's go, set the source of GitHub
   Pages to "GitHub Actions" in the repo's settings. Then, with the owner's go,
   start the workflow "Public page" by hand from `main`. Check: the deploy ends
   within its limits. The tile file on the page has the SHA-256 of the sample's
   tile file, which the README states. Range requests work in Chromium, in
   Safari and in Firefox, or the fallback of "The public page" below is taken.
   The tiling page works at the public address.
4. **The release commit:** the last numbers in the README, and the changelog's
   date. Push it with the owner's go. Check: CI passes.
5. **The stranger, before the publish.** Start the workflow "Stranger" by hand
   with the source `commit`. It installs the program from the commit it runs
   at, in place of crates.io, which does not have 0.1.0 yet. Check: every
   required machine prints the README's SHA-256, and the zip file has the
   SHA-256 that the README states for it. The run is one workflow on
   fresh machines, and it uses the README's own commands, cut out of README.md
   by `scripts/readme-block.sh`. The Windows job may fail without failing the
   run.
6. **The dry run,** at the commit that was pushed:
   `cargo publish --workspace --dry-run --locked`. Check: exit status 0, and all
   nine crates packed and built. On 2026-12-21, in a scratch copy at 0.1.0, it
   ended with exit status 0, in this order: `vigeo-core`, `vigeo-faa-charts`,
   `vigeo-format-png`, `vigeo-format-geotiff`, `vigeo-proj`, `vigeo-tiles`,
   `vigeo-warp`, `vigeo-format-pmtiles`, `vigeo`. The program built from that
   copy tiled the Washington sectional into the snapshot's bytes, so the version
   number does not reach the tiles. `vigeo-faa-charts` must not have
   `publish = false`: `--workspace` passes over such a crate without an error,
   and the program could not be published without it.
7. **The publish,** with the owner's go: `cargo publish --workspace --locked`.
   Cargo checks and builds all nine crates before it uploads the first. The
   upload is not one step (see "If the upload stops" below). The owner's token
   stays his: if Cargo says it is not logged in, he runs `cargo login`. The
   limits of crates.io allow all nine in one go: 5 new crates may come at once
   and 30 new versions, and this release has two new crates and seven new
   versions. Check: crates.io lists nine crates at 0.1.0, each crate's page
   shows its README, and docs.rs has built the eight libraries.
8. **The stranger, after the publish.** Start the workflow "Stranger" with the
   source `crates.io`. It runs the README's install line as it stands. Check:
   every required machine prints the README's SHA-256. This is the "done when"
   of M14.
9. **The tag and the GitHub release,** with the owner's go, on the commit that
   was published: `gh release create v0.1.0 --target <commit> --latest`, with
   the title and the notes file. Check: the label is on the new release (see
   "The Latest label" below), and the next scheduled run of the cycle passes.
10. **The page once more,** started from `main`, when `main` is at the tagged
    commit, and the text of the "About" box, each with the owner's go.
11. **Closing.** What the runs showed goes into the changelog and into
    `CLAUDE.md`, and is pushed with the owner's go.

**The stranger's workflow.** `.github/workflows/stranger.yml` runs by hand only.
It gets Rust the way the README says (`rustup update stable`, unless the input
`rust` names a version), installs the program, runs the README's first example
in an empty folder outside the checkout, and holds the tile file against the
README: the SHA-256 must be the one the README states, and the length must be the
snapshot's. It holds the zip file against the README too: the README's SHA-256
for the zip is GitHub's record of the release file, and the zip that the
workflow downloads must have it. It runs on Linux on x86-64, Linux on Arm and
macOS on Arm. A failure on one of these fails the run. It also runs once on
Windows, where a failure does not fail the run. Nothing is repaired for Windows
in 0.1. A green run shows that the README's commands work on those three
systems, with the Rust that `rustup update stable` gave that day. It shows
nothing about an older Rust, a real Raspberry Pi, a phone or Windows.

## If the upload stops

The publish is not atomic. Cargo checks and builds every crate first, and then
uploads them in order of their dependencies. If the upload stops in the middle,
whether by a rate limit or by the network, some crates are on crates.io and some
are not. Cargo then prints "the following crates have not been published yet:"
and a list. Do not run `cargo publish --workspace` again: before it uploads, it
checks that no crate is on crates.io at that version, and it stops with "already
exists" for the first one that is. Name the remaining crates, in the order of
the list, with `-p`:

    cargo publish --locked -p vigeo-warp -p vigeo-format-pmtiles -p vigeo

(The names are an example.) This was read in Cargo's source at the tag
`rust-1.100.0` and in its changelog. It was not run: no workspace has stopped
midway here.

## What cannot be undone

| Step | Can it be undone? |
|---|---|
| `cargo publish`: nine crates at 0.1.0 | **No.** A version can be yanked, which hides it from new projects and removes nothing. The two new names stay ours for good once the program depends on them: a crate that another crate depends on cannot be deleted. A single version cannot be deleted. The rule for that, RFC 4015, was accepted on 2026-11-30 and is not built (issue 15353 is open). |
| The docs on docs.rs | No. docs.rs builds them from the publish by itself. |
| The tag `v0.1.0` and its release | In practice no. Nothing on GitHub stops a delete or a move here, but git's own manual says not to move a tag that others may have. The release's text can be edited at any time. Immutable releases are off for this repo, and stay off: a deleted immutable release gives up its tag's name for good. |
| Each push, and the merge of the pull request | No. The merge is a push to `main` too. The history is public, and it is not rewritten. A later commit can correct it. |
| The public page and the file on it | It can be taken down. Copies that others or search engines made stay. |
| The repo's "About" box, the Pages setting | Yes, both. |

## The Latest label

A GitHub release can carry the label "Latest". `releases/latest` on GitHub and
`releases/latest/download/<file>` follow it. Nothing in this repo reads the
label: the cycle finds its sets by the `charts-` at the start of a tag, and
`scripts/fetch-sample.sh` uses fixed tags.

The release `v0.1.0` takes the label, with `--latest` on `gh release create`.
The cycle's releases keep it away from themselves: `cycle.yml` makes each as a
draft with `--latest=false` and publishes it with
`gh release edit ... --draft=false --latest=false`. The API's own default is
that a newly published release takes the label. On 2026-12-21 the label was
still on `sample-chart-washington-99`, although the five `charts-2026-10-29`
releases had all been published after it, with the commands of `cycle.yml`. Two
later sample releases, `sample-chart-new-york-99` and
`sample-chart-western-aleutian-islands-99`, left it alone too, but the commands
that made them are not recorded. The flag did not hold once. On 2026-12-01 four
sample-chart releases were made with `gh release create --latest=false`, and
the label still moved to the first of them. It was put back with
`gh release edit sample-chart-washington-99 --latest`. Why it moved is not
known. Neither GitHub's documentation nor the source of `gh` explains it, and
GitHub's own pages give three different wordings of the rule. So the label is
read back after every release step:

    gh release list
    gh api repos/AlexJVig/viGeo/releases/latest --jq .tag_name

At the release the second line must print `v0.1.0`. Today it prints
`sample-chart-washington-99`, which holds one file, `Washington.zip`.

## The public page

The page needs a host that answers requests for a part of a file (a PMTiles file
is read a few bytes at a time) and, for a page on another site, sends a
cross-origin header. The tile file is 148,954,035 bytes, and GDAL's 1,827 tiles
beside it are 225,040,634 bytes: the site is about 0.38 GB (the page's files add
up to 376,611,578 bytes, by `scripts/page.sh` on 2026-12-22). Before M15 the
tile file was 243,696,947 bytes and GDAL's 6,866 tiles beside it were
224,645,672 bytes: the site was about 0.47 GB. Seven sample charts would then
have been 2.45 GB, and all 56 charts about 31 GB, twice viGeo's 15.4 GB for the
56 tile files. Those two sums were not made again: viGeo's 56 tile files are
9.51 GB since M15, as measured on the Mac, and GDAL's side for the other charts
was not measured.

**GitHub Pages, of this repo, is the host.** It needs nothing new: no account, no
cost, no secret and no domain, only one setting in the repo. The page and the
tiles share one address, `https://alexjvig.github.io/viGeo/`, so no
cross-origin header is needed at all. The deploy job needs `pages: write` and
`id-token: write`. It holds one chart and no more: a page with every chart needs
a store such as R2, and is left for after 0.1.

| Host | Cost | Limits | What the owner must do |
|---|---|---|---|
| GitHub Pages | 0, for a public repo | A site of 1 GB at most. A soft limit of 100 GB of traffic a month. A deploy must end in 10 minutes. No limit for one file is listed. Meant "primarily as a showcase" for projects. | One setting in the repo. |
| Cloudflare R2 | 10 GB free, then 0.0185 USD a GB a month. No fee for traffic. | The free `r2.dev` address is for development and is rate-limited. A real address needs a domain in the same Cloudflare account, or a Worker. | A new Cloudflare account. A bucket, a cross-origin rule, a token, three secrets in GitHub. |
| Source Cooperative | "to be announced" | In beta. Publishing needs to be accepted first. | An application, and a wait of unknown length. |
| Hugging Face, a dataset | 0, "best-effort" | 3,000 requests in 5 minutes for one visitor. The data must "offer genuine value" for reuse. A folder of 1,827 small files is a poor fit. | An account, and a token as a secret in GitHub. |
| Backblaze B2, Amazon S3, Tigris, Bunny | 0.14 to 0.71 USD a month for all 56 charts. S3 adds 0.09 USD a GB of traffic past 100 GB. Bunny has a minimum of 1 USD a month. | | An account each, and keys as secrets. |

Out: GitHub's release files and the Internet Archive answer requests for a part
of a file, and send no cross-origin header, so a page on another site cannot read
them. Cloudflare Pages and Workers static assets take files of 25 MiB at most,
and Workers static assets answer a range request with the whole file.

These were read on 2026-12-21, each from the service's own pages, and the
numbers are the pages'. The monthly sums for all 56 charts are Claude's
arithmetic from those prices.

**Three risks of GitHub Pages, and how each is met.**

1. Whether a file of 149 MB, in a site of 0.38 GB, deploys within the 10
   minutes: **not verified.** A test deploy would be public. The first deploy
   shows it (step 3). If it fails, the answer is R2, and the plan changes.
2. Pages compresses a compressible file when the browser accepts gzip, and then
   answers a range request with bytes of the compressed stream. That was seen
   with `curl`, on a Pages site that serves such a file. Chromium does not ask
   for gzip with a range request, and got the plain bytes: that was seen in the
   Claude app's browser. Safari and Firefox: **not verified.** What Pages does
   to a `.pmtiles` file or a `.wasm` file by name was not tested. If one browser
   fails, viGeo's tiles go on the page as a folder as well, which needs no
   ranges.
3. All Pages sites of one GitHub account share one origin, `alexjvig.github.io`.
   The browser's private storage belongs to the origin, so a tile file that the
   tiling page leaves there could be read by a page of another repo of the same
   account, and the other way round. Only a domain of its own would change that,
   and none is planned.

**Not verified for the hosts that were not taken:** whether R2's subscription
needs a card; whether R2's cross-origin rule holds at an `r2.dev` address; the
price of Source Cooperative and how long its acceptance takes; whether Hugging
Face accepts map tiles in a dataset.

**Sources,** all read on 2026-12-21:

- GitHub Pages: its limits,
  <https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits>;
  what it is,
  <https://docs.github.com/en/pages/getting-started-with-github-pages/about-github-pages>;
  a site from a workflow,
  <https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages>;
  the artifact action, <https://github.com/actions/upload-pages-artifact>.
- PMTiles on GitHub Pages and on R2:
  <https://docs.protomaps.com/pmtiles/cloud-storage>.
- Cloudflare R2's prices and its public addresses:
  <https://developers.cloudflare.com/r2/pricing/> and
  <https://developers.cloudflare.com/r2/buckets/public-buckets/>.
- Cloudflare Pages and Workers assets:
  <https://developers.cloudflare.com/pages/platform/limits/> and
  <https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/>.
- Source Cooperative: <https://docs.source.coop>.
- Hugging Face: <https://huggingface.co/docs/hub/storage-limits>.
- The release files and the Latest label: GitHub's pages on linking to releases,
  <https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases>,
  and on immutable releases,
  <https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases>.
- The cross-origin header of the release files and of the Internet Archive was
  tested with requests to a public file of each, not read from a page.

## Publishing on crates.io

- A publish is permanent, and a yank removes no code:
  <https://doc.rust-lang.org/cargo/reference/publishing.html>.
- A crate file may have 10 MB. The program's package is 1.1 MB packed, the
  largest of the nine.
- New crates: 5 at once, then one in 10 minutes. New versions: 30 at once, then
  one a minute. This is from the source of crates.io, because
  <https://crates.io/docs/rate-limits> needs JavaScript.
- `cargo publish --workspace` is stable since Cargo 1.90
  (<https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html>). It checks all the
  crates before it uploads the first. It passes over a crate with
  `publish = false`, and it stops at a version that exists.
- Version deletion, RFC 4015:
  <https://rust-lang.github.io/rfcs/4015-crates-io-version-deletions.html>.
- `rust-toolchain.toml` does not apply to `cargo install` of a crate:
  <https://rust-lang.github.io/rustup/overrides.html>.

The pages of crates.io answer a plain `curl` with status 403, so their addresses
were not checked from here, and what crates.io shows for a crate was read in its
source and not seen.

## What was tried, and what was not

Tried on 2026-12-21: the dry run of step 6, in a scratch copy at 0.1.0, with the
result above; the program built from that copy, which tiled the Washington
sectional into the snapshot's bytes; the third line of the README's example,
`vigeo tile "Washington/Washington SEC.tif" washington.pmtiles`, run on the Mac
against the program that `cargo install --path` installed from the working tree,
on the chart file that was already there (SHA-256
`e2723abd05f5dbfe961ce57fde2a7f205111dddf31b5e7a3185b873cdf531412`, the one
`scripts/fetch-sample.sh` pins), which gave 243,696,947 bytes with the README's
SHA-256 of that day (M14's file, with tiles of 256 pixels; since M15 the file
has 148,954,035 bytes and another SHA-256); and requests for 16 bytes of a
release file and of other hosts' files, which gave the cross-origin facts above.

Tried on 2026-12-24: the stranger's workflow, once, with the source `commit`,
from `main` at `e58c303` (run 51649813202). That is step 5, made before steps 1
to 4. Linux on x86-64, Linux on Arm and macOS on Arm passed: each got Rust
1.101.0 from `rustup update stable`, installed the program from the commit, ran
the README's three commands as they stand, and made a tile file of 148,954,035
bytes with the README's SHA-256. The zip file that each downloaded has the
SHA-256 that the README states for it. No machine fetched the Rust that
`rust-toolchain.toml` names. Windows failed at the README's second line: the
machine's Git Bash has no `unzip`. The program was built and installed there,
and printed its version, and it tiled nothing.

Not tried: the publish, the tag, the release, the page on the web, the stranger's
workflow with the source `crates.io`, and a chart tiled on Windows. The words of
Cargo's refusal for an old Rust were not run. The `curl` and `unzip` lines of
the README's example were not run on the Mac. The install was not tried on
a machine without a C compiler. GitHub's machines have one, so the workflow
cannot show that part. Whether docs.rs builds the eight libraries with its newer
compiler is not known.
