# The chart cycle

The FAA reissues its charts every 56 days. The chart cycle is what turns an
edition into published tiles with nobody's hand in it: it asks the FAA which
edition of each chart is in effect, fetches the charts, tiles each one,
compares the tiles with GDAL's, and publishes them with a manifest. If one
chart fails its comparison, nothing is published.

It covers the charts viGeo has a crop boundary for, thirty so far. Its
workflow has had a schedule since 2026-12-02: one run a day, and four a
day by the owner's decision of 2026-12-04. The schedule of one a day
started two runs, both on 2026-12-04, and neither published: they found
nothing new. Its first set was published by hand on 2026-12-02, as the
release
[`charts-2026-10-29`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29),
with the six charts there were then.

## The steps

| Step | Made by | What it does |
|---|---|---|
| Look | `scripts/cycle-look.sh` | asks the FAA for each chart's edition in effect |
| New? | `scripts/cycle-new.sh` | holds the answers against the set that was published last |
| Chart | `scripts/cycle-chart.sh <chart>` | fetches one chart, tiles it and compares the tiles with GDAL's |
| Manifest | `scripts/cycle-manifest.sh` | checks that the set is complete, and writes its manifest |
| Publish | the workflow | makes a GitHub release of the tile files and the manifest |

The four scripts run on any machine that has cargo, Docker, curl, unzip and
jq. `.github/workflows/cycle.yml` runs them on GitHub and does the
publishing.

```sh
scripts/cycle-look.sh
scripts/cycle-chart.sh washington
scripts/cycle-manifest.sh
```

`cycle-chart.sh` takes one chart, and the manifest wants all of them. The
charts go to `testdata/current/` and everything else to `out/current/`.
Git ignores both.

## The charts

`vigeo charts` lists the charts of the cycle. A chart is in it when its
entry in `crates/faa-charts/charts.txt` has a `served` line, which says
where the FAA serves it. All thirty charts with a boundary have one:

| Name in the cycle | Chart | Its file in the FAA's zip |
|---|---|---|
| `washington` | Washington sectional | `Washington SEC.tif` |
| `new-york` | New York sectional | `New York SEC.tif` |
| `point-barrow` | Point Barrow sectional | `Point Barrow SEC.tif` |
| `hawaiian-islands` | Hawaiian Islands sectional | `Hawaiian Islands SEC.tif` |
| `baltimore-washington-tac` | Baltimore-Washington terminal area chart | `Baltimore-Washington TAC.tif` |
| `enr-l34` | IFR enroute low chart L-34 | `ENR_L34.tif` |
| `charlotte` | Charlotte sectional | `Charlotte SEC.tif` |
| `cincinnati` | Cincinnati sectional | `Cincinnati SEC.tif` |
| `detroit` | Detroit sectional | `Detroit SEC.tif` |
| `atlanta` | Atlanta sectional | `Atlanta SEC.tif` |
| `jacksonville` | Jacksonville sectional | `Jacksonville SEC.tif` |
| `halifax` | Halifax sectional | `Halifax SEC.tif` |
| `montreal` | Montreal sectional | `Montreal SEC.tif` |
| `lake-huron` | Lake Huron sectional | `Lake Huron SEC.tif` |
| `green-bay` | Green Bay sectional | `Green Bay SEC.tif` |
| `chicago` | Chicago sectional | `Chicago SEC.tif` |
| `st-louis` | St. Louis sectional | `St Louis SEC.tif` |
| `memphis` | Memphis sectional | `Memphis SEC.tif` |
| `new-orleans` | New Orleans sectional | `New Orleans SEC.tif` |
| `miami` | Miami sectional | `Miami SEC.tif` |
| `omaha` | Omaha sectional | `Omaha SEC.tif` |
| `kansas-city` | Kansas City sectional | `Kansas City SEC.tif` |
| `wichita` | Wichita sectional | `Wichita SEC.tif` |
| `dallas-ft-worth` | Dallas-Ft Worth sectional | `Dallas-Ft Worth SEC.tif` |
| `houston` | Houston sectional | `Houston SEC.tif` |
| `san-antonio` | San Antonio sectional | `San Antonio SEC.tif` |
| `brownsville` | Brownsville sectional | `Brownsville SEC.tif` |
| `cheyenne` | Cheyenne sectional | `Cheyenne SEC.tif` |
| `twin-cities` | Twin Cities sectional | `Twin Cities SEC.tif` |
| `billings` | Billings sectional | `Billings SEC.tif` |

A chart's name in the cycle is the name of the FAA's zip file, in small
letters and with dashes. A chart without a boundary would be tiled whole,
legend and all, so it stays out until it has one. The FAA has 53
sectionals. The first six charts, which are the sample set, have four of
them. The other 49 are the second block of this milestone, and come in
groups: the five from Charlotte to Jacksonville are the first group, the
nine after them the second, the ten after them the third, and 25 are
still to come.
[cropping.md](cropping.md) says how their boundaries are measured.

A chart that is new in the list is new to the cycle as well. The next run
on the schedule after it reaches GitHub tiles every chart and publishes a
whole set with it.

## Asking the FAA

The FAA has a lookup service at `https://external-api.faa.gov/apra`. It
needs no credentials. Asked for a chart with `edition=current`, it answers
with the number and the date of the edition in effect, and with the address
of the chart's zip file on `aeronav.faa.gov`. The date is part of that
address, so every edition has an address of its own.

`cycle-look.sh` asks once for each chart and writes
`out/current/editions.json`. The cycle is named after the newest edition's
date, as year-month-day: `2026-10-29` now.

Found while building:

- For a sectional, the service does not know which charts exist. Asked for
  a chart called "Nowhere", it answers with an edition and an address that
  leads to nothing. So an answer counts only once the chart has been
  fetched from its address.
- For a terminal area chart it does know: an unknown name gets no answer.
  It gives the zip file's name in capital letters, and the FAA's server
  gives the file under that name too.
- For the IFR enroute charts one question lists every zip file of a series,
  and the script picks the chart's by its name.
- On 2026-12-02 all six addresses it gave were there, and each file had the
  length of the copy kept on this repo.
- The script takes only addresses on `https://aeronav.faa.gov/`.

## One chart

`cycle-chart.sh` does three things for a chart.

**It fetches the zip file** from the address the FAA named and unpacks it.
No checksum is known for a new edition beforehand. So the script takes the
SHA-256 of the zip file and of the chart file and writes them down, beside
the chart and later in the manifest. A chart that is there already, from
the same address and with the same checksum, is not fetched again.

**It tiles the chart and compares the tiles with GDAL's**, by running
`scripts/compare.sh` with `VIGEO_EDITION=current`. These are the checks of
[comparison.md](comparison.md), with the same thresholds:

| Check | In a cycle run |
|---|---|
| Positions agree with GDAL's | yes, with GDAL's positions made fresh |
| Both sides hold the same tiles | yes |
| Every pixel agrees with GDAL's | yes |
| GDAL's lower zooms are viGeo's average of the zoom above | yes |
| No chart pixel lies outside the boundary | yes |
| The places measured on the sheet are cut away or kept | yes |
| The file is the sheet the boundary was measured on | yes |
| Memory stays within 256 MB on 16 threads | yes |
| One side moved by one pixel makes a check fail | yes |
| Snapshot of viGeo's earlier output | no: a new edition has none |
| Pictures in the docs | no: they belong to the pinned edition |
| Positions of the Hawaiian sheet's inset charts | no: their reference is saved for the pinned edition |

GDAL's side is made fresh in every run, from the same chart file, by GDAL
3.13.3 from its pinned container image.

**It leaves the tile file**, if every check passed, as
`out/current/tiles/<chart>.pmtiles`, with the chart's entry for the
manifest beside it. If a check fails, the script fails and leaves nothing
there.

## What the tiles say about themselves

The FAA has said that tailored versions of its charts are to keep all
notations and symbology of the originals. These tiles are cropped to the
chart's main body: the legend, the notes and scales in the margins, and any
inset maps are left out. The owner's answer to that, of 2026-12-02: the
tiles say so themselves, and say where the full sheet is.

Each tile file carries three texts in its metadata, which map viewers show:

- `name`: the chart, such as `Washington SEC`.
- `description`: "The FAA's chart Washington SEC, edition 99, dated
  10/29/2026, as map tiles. The chart is cropped to its main body. The
  legend, the notes and scales in the margins, and any inset maps are left
  out. The FAA's full sheet is at (the zip file's address). Not for
  navigation. Tiled by viGeo, (this repo's address)."
- `attribution`: "FAA chart. Not for navigation."

`vigeo tile` has two options for the last two, `--description` and
`--attribution`. The program itself knows nothing of editions or of the
FAA's addresses. The script makes the texts.

## The manifest

`cycle-manifest.sh` makes a set of the charts' tile files. A set is
complete when

- every chart of `editions.json` has its tile file and its entry, in the
  edition and from the address named there,
- every tile file has the length and the SHA-256 its entry gives,
- and no tile file is there that belongs to no chart.

Anything less fails, and no manifest is written. A chart whose comparison
failed has left no tile file. That is how one failed comparison blocks the
whole set.

`manifest.json` holds the cycle, a notice, the commit of viGeo that made
the tiles, and an entry for each chart:

```json
{
  "name": "hawaiian-islands",
  "chart": "Hawaiian Islands SEC",
  "editionNumber": 99,
  "editionDate": "10/29/2026",
  "source": {
    "url": "https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Hawaiian_Islands.zip",
    "sha256": "919bc6a0…",
    "file": "Hawaiian Islands SEC.tif",
    "fileSha256": "480a89ea…"
  },
  "tiles": {
    "file": "hawaiian-islands.pmtiles",
    "bytes": 58540032,
    "sha256": "e459df15…",
    "format": "png",
    "tileSize": 256,
    "minZoom": 5,
    "maxZoom": 12,
    "count": 2863,
    "bounds": [-160.93671, 18.37697, -154.11538, 23.61729]
  },
  "leftOut": "The legend, the notes and scales in the margins, and any inset maps are left out.",
  "comparison": {
    "with": "GDAL 3.13.3",
    "passed": true,
    "positions": "the farthest from GDAL's is 1.514e-10 of a chart pixel, at -17425000 2250000",
    "structure": "2863 tiles on both sides, zoom 5 to 12",
    "pixels": "251576 of 187629568 differ from GDAL's, in 217 tiles; 0 of them have chart on one side only",
    "boundary": "0 of 126689078 chart pixels at the highest zoom lie outside it",
    "memory": "164.6 MB held at most on 16 threads, of a budget of 256 MB"
  }
}
```

`source` is the FAA's zip file and the chart file in it. `bounds` is the box
the tiles cover: west, south, east, north. The lines under `comparison` are
what the checks printed. The pixels that differ are all below full detail,
where GDAL takes some means that end in one half down: comparison.md has
that.

## Publishing

A set is published as one GitHub release, named after the cycle:
`charts-2026-10-29`. The release holds one PMTiles file for each chart and
`manifest.json`. A set that is made again within a cycle, because a chart
was added or viGeo changed, gets a number after the date:
`charts-2026-10-29-2`.

The release is made as a draft, which nobody else sees, and is published
only when every file is in it. A draft that could not be finished is
removed.

A release takes up to 1000 files of up to 2 GiB each, with no limit on the
whole. The first six charts' files are 1.2 GB together, and all twenty are
5.3 GB. The largest is 393 MB. GitHub's file server answers requests for a
part of a file, which is how a PMTiles file is read. But it does not send
the header a web page on another site needs to read from it. So the files
are for download, and for apps. A map page in a browser needs another
host, which is M14's question.

There is no merged file yet: each chart has its own. Which chart lies on
top where two overlap needs a rule first, and that is for later.

## The workflow

`.github/workflows/cycle.yml` has three kinds of job.

1. **Ask the FAA for the editions.** One job. It also fetches the manifest
   of the set published last and says which charts are new.
2. **Tile and compare**, one job for each chart, side by side. Each fetches
   its chart from the FAA, runs `cycle-chart.sh`, and hands its tile file
   on. A job whose comparison fails hands on nothing.
3. **Publish the set.** One job, and only if every chart's job passed. It
   collects the tile files, runs `cycle-manifest.sh`, and makes the release.

Only the publishing job may write to the repo, and only to make releases.
The other jobs can read and no more. The workflow uses no secret beside
the token GitHub gives every run.

It was turned on in steps, by the owner's decision of 2026-12-02, each
step when the owner said so. All three were taken that day.

- **By hand only**, at first. The workflow starts from its "Run workflow"
  button on GitHub's Actions page. It tiles and compares, and publishes
  nothing unless "publish" is ticked. That stays as it is.
- **The first run that publishes**, by hand.
- **The schedule**: one run a day at first. On 2026-12-04 the owner made it
  four runs a day. A run on the schedule does nothing more when every
  chart is published in its edition in effect. When one is not, it tiles,
  compares and publishes all of them.

An edition is published on the day the FAA's lookup service names it as the
one in effect, and not before. A run by hand has a second switch,
"fail-on-purpose", for the section after the next.

## The schedule

GitHub starts the scheduled runs by itself, on its own machines, from the
workflow as it stands on the main branch. Nobody's computer has to be on.

- **The hours are 04:17, 10:17, 16:17 and 22:17 UTC.** There was one run a
  day, at 10:17 UTC, until 2026-12-04. The owner decided on that day on
  four runs each day. The four hours lie six hours apart. 10:17 stays one
  of them, as it lies after the 09:01 UTC at which the FAA's editions are
  said to take effect on their date. That was looked
  for on the FAA's pages on 2026-12-02 and not found there, so it is not
  confirmed. At what hour the lookup service changes over is not known
  either. If it does so after 10:17 UTC and before 22:17 UTC, a later run
  of the same day is to find the new edition, where one run a day would
  have found it a day late.
- **GitHub does not promise the hour.** It may start a scheduled run late
  when it is busy, most of all at the full hour, and it may drop one. A
  dropped run now costs up to six hours, where it cost a day: the next one
  finds the same new edition. The first two runs, under the schedule of
  one a day, did not start at the set hour, and none started on
  2026-12-03: see "On GitHub". That is why four runs a day were put to the
  owner. A run that finds nothing new takes about half a minute: 30 and 26
  seconds were seen. No run has started on the new schedule yet, so
  whether GitHub keeps these hours better than it kept the one is not
  known.
- **One run goes at a time.** The workflow's `concurrency` group lets one
  run go at once, so two runs cannot publish the same set.
- **A new chart is published like a new edition.** A chart that gets a
  `served` line in `charts.txt` is not in the published set. So the first
  scheduled run after it reaches the main branch tiles, compares and
  publishes a whole new set, with a number after the date. A chart is to
  reach the main branch only when it is meant to be published.
- **A run that fails sends the owner a mail**, up to four times a day
  until the cause is dealt with. A run that finds nothing new tells
  nobody. It shows on the Actions page only.
- **GitHub may turn the schedule off** in a repo with no activity for 60
  days. See "Not checked yet".

## A failed comparison blocks publishing

With `VIGEO_FAIL_ON_PURPOSE=1`, the pixel check holds viGeo's tiles one
pixel east of where they are. That is the smallest mistake in position
there is, and the check must fail on it.

Tried on this Mac on 2026-12-02, with the Hawaiian chart:

```sh
VIGEO_FAIL_ON_PURPOSE=1 scripts/cycle-chart.sh hawaiian-islands
scripts/cycle-manifest.sh
```

The first command failed: 11.3 percent of the pixels at full detail
differed from GDAL's. It left no tile file for the chart, and took away the
one from the run before. The second then refused the set, with the other
five charts' files all there: "hawaiian-islands has no tiles: its
comparison failed or did not run". It wrote no manifest.

In the workflow the same happens across jobs: the chart's job fails, and
the publishing job does not start. That was tried on GitHub with
publishing asked for: the fourth run, under "On GitHub" below. On a
schedule, a chart that fails keeps failing on every run until the cause is
dealt with, and the set published before stays the newest one.

## Does a boundary hold from one edition to the next?

A boundary is measured on one edition of a chart. The cycle applies it to
every later one. To see whether that can work, edition 98 of the Washington
sectional, dated 09/03/2026, was tiled with the boundary that was measured
on edition 99:

```sh
VIGEO_EDITION=edition-98 scripts/compare.sh washington
```

- The two editions' files have the same size, 16708 by 12341 pixels, the
  same origin, pixel size and projection. They differ in their color table
  and in what is drawn.
- Every check passed. Both sides hold the same 6,866 tiles, and no pixel
  of zoom 12 differs from GDAL's. Positions agree within 2.6e-10 of a chart
  pixel.
- The boundary leaves the same 319,712,439 pixels of zoom 12 as on
  edition 99.
- Looked at in pictures, at zoom 12: the south-west corner lies on the two
  border lines, the cut-out covers the Norfolk inset with no trace of its
  frame at two opposite corners, and no blank paper shows at the
  north-east corner. All four places look as they do on edition 99.

So for this chart the boundary held over one change of edition. That is one
chart and one pair of editions.

**What the comparison cannot see.** Every comparison is between viGeo and
GDAL, and both are given the same boundary. If the FAA moved an inset on a
sheet, or redrew a sheet with another outline, both sides would cut in the
old place, agree with one another, and pass. The tiles would then show a
piece of legend or inset, or miss a piece of chart.

**The sheet check.** So one check holds the chart's file against the file
its boundary was measured on. It must have the same size in pixels, and its
four corners must lie in the same places, to about a meter. The chart list
has those numbers for each chart, in a `sheet` line. A chart whose file
differs fails, and with it the whole set, on every run, until somebody has
looked at the new sheet. Then either the new file's line goes into the
list, or the boundary is measured again. The failure names both files'
numbers and says so. [comparison.md](comparison.md) has the check. It was
built on 2026-12-02, when the owner said so, before a scheduled run could
publish an edition that nobody had looked at.

Edition 98 of the Washington sectional passes it: the file is 16708 by
12341 pixels with its corners where edition 99's are.

**It is a sign and no proof.** A sheet of the same size and in the same
place can still have an inset in another place, or a legend that has
grown. Nothing in the cycle looks at what is drawn.

## Tried here

On 2026-12-02 the four scripts ran on this Mac for the six charts, in the
editions in effect, which are the sample set's:

| Chart | Edition | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|---|
| Washington sectional | 99 | 6,866 | 244 MB | 2.6e-10 | 0 | 189 MB | 103 s |
| New York sectional | 99 | 8,531 | 393 MB | 2.5e-10 | 0 | 173 MB | 112 s |
| Point Barrow sectional | 99 | 9,650 | 326 MB | 1.9e-10 | 0 | 172 MB | 125 s |
| Hawaiian Islands sectional | 99 | 2,863 | 59 MB | 1.5e-10 | 0 | 165 MB | 70 s |
| Terminal area chart | 6 | 3,886 | 147 MB | 3.1e-10 | 0 | 157 MB | 54 s |
| IFR low L-34 | 6 | 4,661 | 59 MB | 1.0e-10 | 0 | 155 MB | 66 s |

The six files are 1.23 GB together. Each holds the sample set's tiles, byte
for byte, with the same directories: the two files of a chart differ in
their metadata only. The time is for the whole step: viGeo's tiling takes 5
to 15 seconds of it, and GDAL's side and the comparing take the rest.

The charts were on the disk already, from the sample set, and were not
fetched again for this. The fetching was tried by itself, from a zip file
on the disk: a chart is unpacked and stamped, a second run leaves it alone,
and a missing zip file or one without the chart in it fails.

### With the first five of the other sectionals

On 2026-12-02 the Charlotte, Cincinnati, Detroit, Atlanta and Jacksonville
sectionals got their boundaries, and the scripts ran on this Mac for
them, in edition 99. The lookup service was asked for all eleven charts.
The five chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Charlotte sectional | 6,500 | 245 MB | 2.3e-10 | 0 | 204 MB | 113 s |
| Cincinnati sectional | 7,072 | 392 MB | 2.7e-10 | 0 | 179 MB | 120 s |
| Detroit sectional | 8,446 | 348 MB | 2.3e-10 | 0 | 182 MB | 118 s |
| Atlanta sectional | 6,604 | 384 MB | 1.6e-10 | 0 | 204 MB | 103 s |
| Jacksonville sectional | 5,277 | 189 MB | 1.3e-10 | 0 | 168 MB | 86 s |

Each passed every check, the places measured on its sheet among them. The
five files are 1.56 GB together. viGeo's tiling took 8 to 16 seconds of
each step. The numbers are of one run each, on a machine that was busy
with other work: an earlier run of the same five took up to 147 seconds a
chart and held up to 207 MB.

The manifest script then found the set complete, with the six tile files
that were there from before: eleven charts, 2.79 GB.

### With nine more of the other sectionals

On 2026-12-03 the Halifax, Montreal, Lake Huron, Green Bay, Chicago,
St. Louis, Memphis, New Orleans and Miami sectionals got their boundaries.
The scripts ran on this Mac for them, in edition 99: for Halifax on
2026-12-03, for the other eight on 2026-12-04. The lookup service was
asked on 2026-12-03, for all twenty charts, and not again on 2026-12-04.
The nine chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Halifax sectional | 9,148 | 252 MB | 1.9e-10 | 0 | 156 MB | 197 s |
| Montreal sectional | 9,466 | 369 MB | 1.5e-10 | 0 | 171 MB | 124 s |
| Lake Huron sectional | 9,431 | 302 MB | 1.9e-10 | 0 | 155 MB | 192 s |
| Green Bay sectional | 9,740 | 292 MB | 1.9e-10 | 0 | 157 MB | 218 s |
| Chicago sectional | 8,461 | 353 MB | 8.9e-11 | 0 | 176 MB | 155 s |
| St. Louis sectional | 7,036 | 323 MB | 1.1e-10 | 0 | 178 MB | 112 s |
| Memphis sectional | 6,590 | 308 MB | 1.3e-10 | 0 | 193 MB | 140 s |
| New Orleans sectional | 5,510 | 204 MB | 1.7e-10 | 0 | 203 MB | 89 s |
| Miami sectional | 5,578 | 139 MB | 1.5e-10 | 0 | 177 MB | 93 s |

Each passed every check, the places measured on its sheet among them. The
nine files are 2.54 GB together. viGeo's tiling took 9 to 29 seconds of
each step. The numbers are of one run each, on a machine that was busy
with other work. For Montreal and Lake Huron the run is their second, as
told next.

Montreal and Lake Huron failed one check on their first run on
2026-12-04, the one that looks up the places measured on the sheet, and
passed the other 20. The script that measures the places had taken the
east edge's two places on row 15 of the sheet, in its north-east corner.
The north edge has blank paper there, 32 pixels deep on Montreal and 27 on
Lake Huron. So the place that was to be chart was blank paper, and the
cut-out takes it away, as it should. The places were wrong and the
boundaries were right. The script now takes no place in the corner where
the north and the east strip meet. It also tests every place against the
cut-outs before it writes them: a place that must be there may lie in no
cut-out, and a place on blank paper must lie in one. The two places of
each chart are now on row 86 (Montreal) and row 75 (Lake Huron).
Measuring all fourteen sheets of both groups again gave the same limits
and cut-outs, with no character changed, and the same places but for
those four lines. On their second run both charts passed all 21 checks,
and their tile files have the same sizes as on the first run.

The manifest script then found the set complete, with the eleven tile
files that were there from before: twenty charts, 5.33 GB. The largest of
the twenty files is New York's, 393 MB.

### With ten more of the other sectionals

On 2026-12-04 the Omaha, Kansas City, Wichita, Dallas-Ft Worth, Houston, San
Antonio, Brownsville, Cheyenne, Twin Cities and Billings sectionals got
their boundaries. The scripts ran on this Mac for them, in edition 99, on
2026-12-04. The lookup service was asked on 2026-12-04, for all thirty
charts. The ten chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Omaha sectional | 9,167 | 341 MB | 9.3e-11 | 0 | 164 MB | 256 s |
| Kansas City sectional (failed, see below) | 7,019 | 284 MB | 2.7e-10 | 1 | 168 MB | 201 s |
| Wichita sectional | 7,127 | 240 MB | 7.0e-10 | 0 | 179 MB | 157 s |
| Dallas-Ft Worth sectional | 6,619 | 277 MB | 1.2e-10 | 0 | 175 MB | 149 s |
| Houston sectional | 5,709 | 217 MB | 1.4e-10 | 0 | 174 MB | 165 s |
| San Antonio sectional | 5,781 | 251 MB | 1.5e-10 | 0 | 187 MB | 121 s |
| Brownsville sectional | 5,412 | 203 MB | 1.2e-10 | 0 | 179 MB | 100 s |
| Cheyenne sectional | 9,184 | 375 MB | 9.8e-11 | 0 | 173 MB | 246 s |
| Twin Cities sectional | 10,314 | 323 MB | 1.1e-10 | 0 | 156 MB | 350 s |
| Billings sectional | 10,334 | 294 MB | 7.7e-11 | 0 | 158 MB | 312 s |

Nine of the ten passed every check, the places measured on their sheets
among them. The nine files that were kept are 2.52 GB together. viGeo's
tiling took 13 to 30 seconds of each step. The numbers are of one run each.
Kansas City's row is that of its run that failed: its tile file was not
kept.

Kansas City failed one check, `the_same_pixels_as_gdal`, and passed the
other 20. One pixel of 339,738,624 at full detail differs from GDAL's. It is
in tile 12/1026/1552, at column 99 and row 48 of the tile. viGeo's pixel is
184, 152, 152 and GDAL's is 168, 136, 136: two mauve tints, 16 apart in each
channel. The pixel's center falls on the sheet at column 16474.634489 and
row 884.999999999999, by PROJ's own program, run on the operation that
GDAL's reference is made with. That is 1.2e-12 of a pixel from the line
between sheet rows 884 and 885. To have the position without the rounding of
doubles, it was worked out again with 70 digits. With the projection's
parameters as that operation has them, to 15 figures, the center lies
2.0e-12 of a pixel from the line. With the parameters as the doubles nearest
to the chart's degrees and minutes, it lies 9.9e-11 from it. All three times
it is on the side of row 884. viGeo's pixel has the color of sheet pixel
(16474, 884) and GDAL's has the color of (16474, 885). The four pixels
around it lie at least 0.026 of a pixel from such a line. At zoom 11, the
pixel that is averaged from it differs by 4, where 1 is allowed, and it is
the only pixel on that zoom that differs by more than 1. The check goes
through the zooms from 5 up and stops at the first that fails, which is why
its message names zoom 11. Zoom 12 fails too: one pixel differs there, by 16
at most, where none may.

The check on positions allows a millionth of a chart pixel. On the grid of
that check the two programs agree within 2.8e-10 of a chart pixel on this
chart. This center lies closer than that to the line between two pixels, by
each of the three calculations, so the two programs may well fall on
different sides of the line. The calculations put the center on the side of
the pixel that viGeo takes. Why GDAL comes out on the other side was not
checked in the arithmetic of either program. The check allows no differing
pixel at full detail, so it fails. Nothing was changed for it. What to do
about such a pixel is for the owner to decide, since the threshold is his.
Until then the third group is not pushed, because a chart that fails keeps
the whole set from being published.

The manifest script then found the set incomplete and wrote no manifest:
Kansas City has no tiles, because the script keeps none for a chart that
fails. The twenty-nine tile files that are there, the twenty from before and
the nine of this group, are 7.85 GB together.

## On GitHub

The runs by hand below had the first six charts, and so had the two runs
on the schedule. The fourteen charts added since were pushed on
2026-12-04, after all the runs told of here. The ten charts of the third
group are not on GitHub yet.

On 2026-12-02 the workflow ran seven times on GitHub, started by hand. The
fifth run published a set. The first two runs were on commit a5fc909, the
next four on a306405, and the seventh on bd52eab.

**The first run** took 4 minutes 36 seconds. The first job named the same
six editions, found no set published, and called all six new. Each chart's
job fetched its chart from the FAA, at the address the lookup service had
given, and each chart file had the checksum that the sample set pins. All
six charts passed every check.

| Chart | The job took | of which viGeo's tiling | Memory |
|---|---|---|---|
| Washington sectional | 3 min 19 s | 32 s | 203 MB |
| New York sectional | 3 min 54 s | 47 s | 183 MB |
| Point Barrow sectional | 3 min 09 s | 34 s | 172 MB |
| Hawaiian Islands sectional | 2 min 18 s | 17 s | 170 MB |
| Terminal area chart | 1 min 57 s | 18 s | 168 MB |
| IFR low L-34 | 2 min 43 s | 36 s | 158 MB |

Five jobs handed on their tile files. The sixth, the terminal area
chart's, failed after its checks had passed, on a mistake in
`cycle-chart.sh`. The script copies five of the checks' lines into the
manifest, and it looked for each at the start of a line. The checks run
side by side, and the test program had written the start of a line of its
own in front of one of them. The script now finds a line wherever it
stands, which was tried on that job's own output. With one job failed, the
publishing job did not start.

**The second run** was made to fail on purpose and took 5 minutes 16
seconds. All six chart jobs failed at the pixel check, with their other 17
checks passing. None handed on a tile file, and the publishing job did not
start.

**The third run** was on commit a306405, with the corrected script, and
took 5 minutes 3 seconds. All six chart jobs passed and handed on their
tile files, 1.23 GB together. The slowest, Point Barrow's, took 4 minutes
35 seconds. The most memory was Washington's again, 204 MB.

Publishing was off in these three runs, so the publishing job would not
have started in any case. What they show is that a chart's job fails when
its comparison fails or its tile file cannot be made.

**The fourth run**, on commit a306405 too, was asked to publish and made to
fail on purpose, both at once. It took 4 minutes 35 seconds. All six chart
jobs failed at the pixel check, with their other 17 checks passing, and
none handed on a tile file. The publishing job was skipped. After the run
the repo had the same six releases and the same six tags as before it, and
no draft of a release. The one file the run kept was the FAA's answers.

Two things about that run:

- GitHub's record of a run does not say what was ticked when it was
  started. That this run was asked to publish is known from the command
  that started it, `gh workflow run cycle.yml -f publish=true -f
  fail-on-purpose=true`. That it was made to fail is in each chart job's
  own output.
- The switch fails every chart. A run that is asked to publish with one
  chart failing and the others passing is not tried on GitHub. The
  workflow's condition asks for every chart's job to have passed, and
  behind it the manifest script refuses a set with a chart missing, which
  was tried on the Mac.

**The fifth run published.** It was started with "publish" ticked, when
the owner said so, and took 5 minutes 23 seconds. All six chart jobs
passed. Then the publishing job ran for the first time, for 28 seconds. It
collected the six tile files, the manifest script found the set complete,
and the release was made as a draft, filled, and published as
[`charts-2026-10-29`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29).

Checked afterwards, from what GitHub says about each file of a release,
which is its length and its SHA-256. The tile files were not fetched for
it.

- The release holds seven files: six tile files and `manifest.json`. Each
  tile file has the length and the SHA-256 the manifest gives for it. The
  six are 1,227,130,404 bytes together.
- The manifest names viGeo's commit a306405, and gives every chart's
  comparison as passed. The release's tag stands on that commit.
- The release is not the one GitHub calls the latest.
- The six tile files are the same bytes as the six made on the Mac
  earlier that day, by their SHA-256. The Mac is an Arm machine with
  macOS, and GitHub's machines are x86-64 with Linux.

**The sixth run** had nothing ticked and took 3 minutes 48 seconds. Its
first job found the published set, read its manifest, and said that
nothing is new: every chart is published in its edition in effect. That is
the answer at which a run on the schedule would stop. A run by hand tiles
and compares in any case, and all six charts passed again. Nothing more
was published.

**The seventh run** was the first with the sheet check, and had nothing
ticked. It took 4 minutes 9 seconds. All six charts passed, each with 20
checks now. The sheet check gave the numbers it gives on the Mac: each
file has its listed size, and no corner lies farther than 4.6e-7 of a
degree from its listed place. Nothing was published.

**The first runs on the schedule.** The schedule, then one run a day,
reached GitHub on 2026-12-02, set to 10:17 UTC. No run started on
2026-12-03. Two runs started on 2026-12-04, at 07:10 UTC (run 47287056717)
and at 19:11 UTC (run 47405748871), both on commit bd52eab. Each took
about half a minute: 30 and 26 seconds. In each, the first job found the
published set ("The set published last is charts-2026-10-29.") and said
that nothing is new (`new=false`). The tiling jobs and the publishing job
were skipped, and nothing was published. Neither run started at the set
hour. GitHub's record does not say which due time each run belongs to, so
how late each was is not known. This was read with `gh` on 2026-12-04.

## Not checked yet

- **The schedule of four runs a day.** No run has started on it yet.
  Whether GitHub keeps its hours better than it kept the one is not known.
- **A run on the schedule that finds something new.** The two runs of
  2026-12-04 found nothing new, and stopped there, as the workflow's
  conditions say. A run on the schedule that tiles, compares and publishes
  has not happened. The first is due after the push of 2026-12-04, which
  brings the fourteen new charts to GitHub.
- **Publishing with one chart failing** and the others passing. See the
  fourth run above.
- **A second set within one cycle**, which is to get a number after the
  date, and **the step that removes a draft** that could not be finished.
  Neither has happened. The first run on the schedule after the fourteen
  new charts reach GitHub is to make such a set, `charts-2026-10-29-2`,
  with twenty charts.
- **A set of twenty or thirty on GitHub.** None has been made, and no run
  on GitHub has had more than six charts, so nothing is known about one
  with twenty or thirty. The largest so far had six chart jobs side by
  side and 1.2 GB.
- **The third group on GitHub.** Its ten charts are measured and compared
  with GDAL on the Mac. Nine pass and Kansas City fails one check, and
  the group waits for the owner's review and for his word on that. It is
  not pushed. The first run on the schedule after the push finds ten
  charts new, and publishes a whole set with thirty charts if every chart
  passes.
- **Kansas City's pixel.** One pixel at full detail differs from GDAL's,
  as told above, and what to do about it is not decided. That the two
  programs round its position to different sides of the line between two
  pixels is inferred, and was not checked in the arithmetic of either. How
  often a chart has such a pixel is not known: the other twenty-nine
  charts of the list have none at full detail, each in the edition it was
  compared in. Until the owner has decided, the third group stays out of
  the cycle on GitHub.
- **When "the edition in effect" changes.** Edition 100 is dated
  12/24/2026. On 2026-12-02 the lookup service named it as the next one and
  its files were not on the server yet. Whether the service changes over on
  that date, and at what hour, is to be seen then.
- **Whether a boundary holds on edition 100**, for every chart of the
  cycle. The sheet check will say whether each file has the size and the
  place of the edition its boundary was measured on, and no more than
  that.
- **GitHub's rule on idle repos.** GitHub turns a scheduled workflow off in
  a public repo that has had no activity for 60 days, and sends a notice
  first. Its documentation does not say what counts as activity. A cycle is
  56 days, so a quiet repo could lose its schedule between two editions.

## Not in this milestone

- One merged file for a region, and the rule for which chart lies on top.
- The tile format and the tile size. The files are large because averaged
  tiles compress poorly as PNG.
- A host that a web page can read the tiles from, and the map page (M14).
- Terminal area charts, helicopter charts and IFR charts beyond the two
  that have a boundary.
- A chart that crosses the 180° meridian, which the Western Aleutian
  Islands sectional does.
