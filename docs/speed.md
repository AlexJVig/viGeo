# Speed and memory

viGeo tiles a sectional on all the machine's cores and stays under a fixed
amount of memory. This page says how, what the budget is, and how viGeo
compares with GDAL on the same chart and the same machine.

## How the work is shared out

The top zoom is made in blocks of tiles: as many as fit in 2,048 pixels a
side, and at most 8 by 8. With tiles of 512 pixels, the default, a block is
4 by 4 tiles, the tiles that lie under one tile two zooms out. With tiles of
256 pixels it is 8 by 8 tiles, under one tile three zooms out. Before M15 it
was always 8 by 8 tiles of 256 pixels.

- **A thread makes a whole block.** It reads the block's part of the chart
  once, cuts the block's tiles from that, crops them, and averages the
  zooms below them, down to the block's own tile. For a sectional those are
  zooms 11 to 9 (12 to 9 with tiles of 256 pixels).
- **One thread takes the blocks in order.** It writes their tiles, and makes
  the last zooms from the blocks' own tiles: zooms 8 to 5, which are 52
  tiles for a sectional.
- **The order does not depend on the threads.** Blocks are taken in tile
  order whichever thread finished first, so the file is the same bytes with
  one thread or with sixteen. Tests check that, on small charts in every
  test run and on the real chart against the snapshot.
- **No thread runs far ahead.** A thread does not start a block that is more
  than two blocks per thread beyond the last one taken. That bounds what
  waits its turn when one block is slow.

The threads are the standard library's, and they live in the program. The
crates know nothing of them.

`vigeo tile` takes one thread for every core, and by itself no more than 16
with tiles of 256 pixels or fewer, 8 with 512, and half as many for each
doubling after that. `--threads <number>` sets any other number.

## One read for a block

An FAA chart is stored one whole row to a strip, and a row is compressed, so
it has to be decoded from its start to get at any part of it. Before this
milestone every tile read its own part of the chart, and each row was
decoded about 80 times in a run. That was a third of the whole time.

Now a block's part of the chart is read once and held in memory, and its
tiles are cut from that: 64 of them with tiles of 256 pixels, 16 with 512.
A row is decoded about twelve times. The held part is about 1,500 by 1,500
pixels of one byte each, a little over 2 MB. A block covers 2,048 pixels of
the web map a side whatever the tile size, so the held part does not change
with it. (The twelve was counted in M9, with tiles of 256 pixels.)

Reads that fall outside the held part go to the file as before, so holding
changes how fast a tile is made and never what is in it.

A block's part can be much larger than that. The IFR chart of the sample
set is in full color, at three bytes a pixel, and lies turned in its file,
so a block that is square on the web map needs a box of the file nearly
twice its own size. Its part would be about 19 MB, and on 8 threads the
program held 327 MB. So a part of more than 4 MB is not held whole: it is
held a quarter of the block at a time, or a sixteenth. With that the same
run holds 92 MB. The four VFR charts of the sample set come out as before,
to the byte. (This was measured in M10, with blocks of 8 by 8 tiles of 256
pixels, which cover the ground of a block of 4 by 4 tiles of 512.)

When several charts are merged, a thread holds a part of each chart that
reaches its block. The charts that reach a block share the 4 MB, and a
chart that does not reach it holds nothing meanwhile. Two sectionals
merged held 204 to 217 MB on 16 threads in M11, with tiles of 256 pixels,
and 198.6 MB on 8 threads with tiles of 512 in the comparison of M15:
[neighbors.md](neighbors.md).

## Memory

The budget is **256 MB** for a sectional, by the program's own count, on any
machine. The owner set it on 2026-12-01, from these measurements on the
cropped Washington sectional, made in M9 with tiles of 256 pixels:

| Threads | Held at most, by viGeo's count | By the system |
|---|---|---|
| 1 | 20 MB | 24 MB |
| 2 | 32 MB | 44 MB |
| 4 | 54 MB | 74 MB |
| 8 | 105 MB | 120 MB |
| 16 | 195 MB | 210 MB |

In M9 CI's Linux machine, with four cores, held 194 MB on 16 threads. The count
does not depend on the number of cores, only on the number of threads.

That is about 8 MB, and 12 MB more for each thread, in M9. A thread's
memory is the held part of the chart, the pixels of a few tiles on their way
down the zooms, and the block's finished tiles until they are taken. None of
it grows with the size of the chart. Since M15 a thread holds about 11 MB
with tiles of 256 pixels and about 21 MB with 512: see "Tile size and
memory" below.

The budget is why the program takes no more than 16 threads by itself with
tiles of 256 pixels, 8 with 512, and half as many for each doubling after
that.

**How it is counted.** Every request the program makes for memory passes
through a counter on its way to the system, and the last line the program
prints gives the most it held. The count is the same on every system. It
leaves out what the program does not ask for: its own code, the threads'
stacks, and what the system keeps in hand. The system's figure for the
process is 4 to 20 MB more.

**The ceiling test.** `scripts/compare.sh` has viGeo make its file on 8
threads, whatever the machine has, because that is the most the program takes
by itself with tiles of 512 pixels, the default. (Before M15 it was 16
threads, with tiles of 256 pixels.) A test then requires that run to have
stayed under the budget. It runs with the comparison, on every change.

## Tile size and memory

(Added on 2026-12-22, for M15.) M15 made 512 pixels the default tile size.
A thread holds more with larger tiles, so the program takes fewer threads by
itself, and the budget of 256 MB holds. These are the program's own count for
the cropped Washington sectional into one PMTiles file, from runs made for
M15. The count is not a time. The Mac was busy during the runs (load averages
of 14 to 83), so no time is given.

| Tile size | Threads | Held at most |
|---|---|---|
| 128 pixels | 16 | 49.7 MB |
| 256 pixels | 1 | 17.4 MB |
| 256 pixels | 8, by itself on this Mac | 92.8 MB |
| 256 pixels | 16 | 170.5 MB |
| 512 pixels, the default | 1 | 40.6 MB |
| 512 pixels | 2 | 61.8 MB |
| 512 pixels | 8, by itself on this Mac | 187.7 MB |
| 512 pixels | 16, with `--threads 16` | 335.4 MB |
| 1,024 pixels | 1 | 129.5 MB |
| 1,024 pixels | 4 | 309.8 and 315.9 MB, in two runs |
| 2,048 pixels | 1 | 453.2 MB |
| 2,048 pixels | 2 | 697.2 and 702.6 MB, in two runs |

- **A thread holds about 11 MB with tiles of 256 pixels and about 21 MB with
  512.** That is read from the table: 17.4 MB on one thread and 92.8 MB on 8
  for 256, 40.6 MB and 187.7 MB for 512. The program's help text says it.
- **The rule for the threads is the table's.** By itself the program takes at
  most 16 threads with tiles of 256 pixels or fewer, 8 with 512, 4 with 1,024
  and 2 with 2,048. It keeps the budget for 256 and 512 only. With 1,024 pixels
  it held 309.8 to 315.9 MB on 4 threads, and with 2,048 pixels 453.2 MB on one
  thread. With 512 pixels on 16 threads, asked for with `--threads`, it held
  335.4 MB.
- **Where the 8 threads at 512 come from.** Before M15's code was written,
  a build with blocks of 8 by 8, 4 by 4 and 2 by 2 tiles ran six sets at 512
  pixels (Washington, New York, Point Barrow, L-34, the terminal area chart
  and the merged pair). With blocks of 8 by 8 tiles, as the program had
  them, the sets held 256 to 338 MB on 8 threads. With blocks of 4 by 4 they
  held 171 to 199 MB on 8 threads, and 309 to 375 MB on 16, which is over the
  budget for every set. So the program takes blocks of 4 by 4 and 8 threads
  at 512. The bytes of the files did not depend on the block.
- **On 8 threads with the default size** the seven sample charts held 168.9
  to 195.4 MB in the comparison's runs, and the two sectionals merged 198.6
  MB. The Washington sectional held 179.3 to 190.7 MB in the runs made for
  M15: one run moves by about 10 MB from the last, with the order in which
  the threads finish.
- **All 56 charts of the cycle**, tiled on the Mac on 8 threads, held 159.3
  to 200.7 MB (Bethel the most).
- **The bytes do not depend on the number of threads.** The Washington
  sectional on 1, 2, 8 and 16 threads came out as the same file, 148,954,035
  bytes, with the SHA-256 that the README has.

**The size of the tiles.** M15 also changed how a tile's PNG is written, and
that is what made the files smaller. The sizes of the tiles' PNG bytes, in
bytes, with the program before M15 and now, at both tile sizes:

| | Before, 256 | Before, 512 | Now, 256 | Now, 512 |
|---|---|---|---|---|
| Washington | 243,680,518 | 244,698,487 | 148,239,421 | 148,937,606 |
| New York | 392,915,186 | 393,959,880 | 247,254,262 | 248,305,196 |
| Point Barrow | 325,976,285 | 325,391,383 | 199,670,663 | 199,838,279 |
| Hawaiian Islands | 58,523,335 | 59,021,342 | 34,035,701 | 34,538,593 |
| Terminal area chart | 146,520,867 | 147,534,526 | 88,595,232 | 89,141,611 |
| IFR low L-34 | 59,369,978 | 59,900,991 | 35,455,573 | 36,643,676 |
| Western Aleutian Islands East | 42,476,465 | 41,260,114 | 26,687,301 | 26,760,381 |
| The seven charts | 1,269,462,634 | 1,271,766,723 | 779,938,153 | 784,165,342 |
| Washington and New York merged | 622,366,145 | 624,314,735 | 386,630,564 | 388,306,137 |

The tile size moves the size by 0.2 percent for the seven charts (1,269.5 MB to
1,271.8 MB before, 779.9 MB to 784.2 MB now). The PNG writer makes it 38 percent
smaller, at 512 pixels. For all 56 charts of the cycle the tiles went from
15,384,251,341 bytes to 9,510,950,203, which is 61.82 percent, from 57.16
percent (Anchorage) to 67.09 percent (Juneau) for one chart. The Washington
sectional's tiles by zoom, in the new form, are in
[zoom-levels.md](zoom-levels.md). The pixels did not change:
[comparison.md](comparison.md), check 11, and the README have how that was held.

## Compared with GDAL

```sh
scripts/benchmark.sh
```

This times both programs on the Washington sectional. Both run inside
GDAL's container, so they share the machine, its cores and its files. viGeo
is built for Linux for that, which needs Rust's Linux target and no C
toolchain. The chart and the tiles are on the container's own file system.
Every run is made three times, or as many times as the number that is given
(`scripts/benchmark.sh 5`), and the fastest is kept. The table is printed on
the standard output. A line for each single run is printed on the error
stream. It starts with "# " and has the time of the run, its memory, the
clock time and the load.

Since M15 `scripts/benchmark.sh` gives GDAL the tile size that viGeo uses, so
both cut tiles of 512 pixels at the same zooms. The run of 2026-12-22 is the
first that was made so, and the README has its numbers. It is first below.
The runs of 2026-12-21 and of 2026-12-01 follow it. They were made with tiles
of 256 pixels, and their times are not set against the new ones: the tiles
differ, and so did the load on the Mac.

**The run of 2026-12-22, with tiles of 512 pixels.** This is the table of
`scripts/benchmark.sh 5`, five runs for each line. It ran from 17:13 to
17:34, US Eastern time (exit status 0), on the same Mac, with eight cores,
four fast and four slow, and 16 GB of memory, with GDAL 3.13.3. It was made
with the repo's own script, at commit `824ba24`. The program is that of the
same commit.

| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 6.27 s | 169 MB | 181.0 MB |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 32.65 s | 39 MB | 40.7 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 8.46 s | 176 MB | 185.3 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 32.46 s | 39 MB | 40.6 MB |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 15.52 s | 188 MB |  |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 39.87 s | 519 MB |  |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 5.72 s | 172 MB | 185.7 MB |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 28.80 s | 39 MB | 40.6 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 6.1 s | | 183.9 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 30.1 s | | 40.7 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 5.3 s | | 180.5 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 25.9 s | | 40.6 MB |

After each line of the container, the script said what the line's last run
wrote. For the whole sheet both programs wrote 2,235 tiles of 512 pixels, at
zooms 5 to 11. For the cropped chart viGeo wrote 1,827.

**The machine was not quiet.** Other work kept the Mac busy that day. Its
load averages were 4.71, 7.37 and 14.37 just before the start, and 4.47, 7.16
and 10.22 at the end. What ran during the runs was not looked at. At the end
of each of the 20 runs on the Mac itself the load, the figure for one minute,
was 4.47 to 16.21. In the container's virtual machine, at the end of each of
the 40 runs there, it was 1.07 to 5.16. The container's clock is UTC, so the
lines of its runs say 22:13 to 22:28. The runs on the Mac itself came after,
from 17:28 to 17:34.

**The five runs behind each line.** The times are in seconds, in the order
the runs were made. The last column is the load, the figure for one minute,
at the end of each of the five runs: the virtual machine's for the lines in
the container, the Mac's for the others.

| Program | Work | Threads | The five runs | Smallest | Largest | Load, one minute, at the ends of the five runs |
|---|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 6.60, 6.27, 6.27, 6.29, 6.42 | 6.27 | 6.60 | 1.43 to 3.40 |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 32.65, 32.65, 35.07, 45.84, 38.60 | 32.65 | 45.84 | 1.15 to 2.33 |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 9.58, 12.54, 10.93, 9.25, 8.46 | 8.46 | 12.54 | 2.27 to 5.16 |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 35.09, 34.00, 32.50, 32.46, 34.76 | 32.46 | 35.09 | 1.26 to 3.32 |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 15.76, 16.72, 16.69, 16.04, 15.52 | 15.52 | 16.72 | 1.75 to 2.93 |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 42.91, 41.58, 40.48, 39.87, 40.82 | 39.87 | 42.91 | 1.07 to 2.13 |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 5.95, 5.72, 5.89, 6.07, 6.02 | 5.72 | 6.07 | 1.70 to 4.17 |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 30.64, 28.90, 28.80, 29.74, 30.75 | 28.80 | 30.75 | 1.26 to 2.92 |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 7.2, 6.9, 7.2, 6.1, 6.6 | 6.1 | 7.2 | 5.54 to 16.21 |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 30.5, 30.1, 31.6, 31.7, 34.3 | 30.1 | 34.3 | 6.71 to 12.29 |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 5.5, 5.9, 6.3, 8.0, 5.3 | 5.3 | 8.0 | 7.22 to 10.26 |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 26.2, 27.2, 29.7, 25.9, 25.9 | 25.9 | 29.7 | 4.47 to 7.11 |

On one thread, viGeo's own count was 40.6 or 40.7 MB in every run. On eight
threads it was 179.9 to 190.5 MB over all the lines, and the system's figure
for viGeo in the container was 161.8 to 175.9 MB. GDAL's system figure was
188.5 to 189.8 MB on eight threads and 516.2 to 519.7 MB on one.

What they say, for the same work, the whole sheet into a folder of tiles:

- **viGeo was faster in every run, with all cores and with one thread.**
  With eight threads viGeo took 8.46 to 12.54 seconds and GDAL 15.52 to 16.72.
  With one thread viGeo took 32.46 to 35.09 seconds and GDAL 39.87 to 42.91.
  The runs of the two do not overlap in either case. On 2026-12-21, with
  tiles of 256 pixels, the runs with one thread overlapped.
- **viGeo held less memory with one thread,** 39 MB against 519 MB by the
  system's figure. **With eight threads the two are close:** 176 MB against
  188 MB. viGeo holds about 21 MB for each thread with tiles of 512 pixels,
  where it held about 11 MB with tiles of 256.
- **It does not say that M15 made viGeo faster.** The times of 2026-12-21 are
  of other tiles and of a Mac under more load. No run of the earlier program
  was made beside this one.

**Two runs on 2026-12-21.** The benchmark was made twice that day, each time
with `scripts/benchmark.sh 5`, after M13. The first ran from 20:50 to 21:37,
US Eastern time, on a Mac that other work kept busy, and its times were
rough. A rule was set then, before any second run: repeat when all three
load averages of the Mac are below 4, and take the run that started at the
lower one-minute load. The Mac did not get quiet. The owner said "Yes, run
it again". At 23:00 the load averages were 20.02, 29.63 and 37.26, and the
processor was 0.17 percent idle, so the run was not started. He was told
that, and said "run it now". So the second run was made at the load there
was. It ran from 23:04 to 23:37. Its one-minute load at the launch was
19.41, and the first run's was 29.98. By the rule, the second run is the
main one: it comes first of the two, and the README had its numbers until
2026-12-22, when it took those of the run above. The first run is kept
after it.

**The second run.** This is the table of `scripts/benchmark.sh 5`, five runs
for each line. It ran from 23:04 to 23:37, US Eastern time (1,938 s, exit
status 0), on a Mac with eight cores, four fast and four slow, and 16 GB of
memory, with GDAL 3.13.3. It was made with the repo's own script, at commit
7b0995a. The program is that of the same commit.

| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 16.22 s | 97 MB | 104.1 MB |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 49.88 s | 19 MB | 19.6 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 10.66 s | 99 MB | 103.7 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 47.16 s | 19 MB | 19.2 MB |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 12.46 s | 147 MB |  |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 46.21 s | 459 MB |  |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 7.36 s | 94 MB | 100.2 MB |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 39.15 s | 19 MB | 19.6 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 9.2 s | | 105.3 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 42.6 s | | 19.6 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 7.0 s | | 107.0 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 37.0 s | | 19.6 MB |

**The machine was not quiet.** Before the start, the system's kernel, the
window server, browsers, programs run by script runtimes and the virtual
machine in which Docker runs its containers were using the processor, and
none of that is part of this benchmark. What ran during the runs was not
looked at, so it is not known. The Mac's load average (the figure for one
minute, on eight cores) was 19.09 at 23:04:16 and 19.41 at the launch, and
7.60 at the end. In five samples of the processor just before the start, the
idle share was 0.52 to 20.4 percent. Three containers of other work were
running before the start and one after the end. When the other two went is
not known. At the end of each of the 20 runs on the Mac itself the load was
6.45 to 30.18. In the container's virtual machine, at the end of each of the
40 runs there, it was 1.05 to 9.54. The container's clock is UTC, so the
lines of its runs say 04:05 to 04:27, which is 23:05 to 23:27 US Eastern
time. The runs on the Mac itself came after, from 23:27 to 23:37.

**The five runs behind each line.** The table has the fastest run of each
line, and the script's lines for the single runs have all five. The times
are in seconds, in the order the runs were made. The last column is the
load, the figure for one minute, at the end of each of the five runs: the
virtual machine's for the lines in the container, the Mac's for the others.

| Program | Work | Threads | The five runs | Smallest | Largest | Load, one minute, at the ends of the five runs |
|---|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 22.26, 36.62, 16.22, 18.41, 16.74 | 16.22 | 36.62 | 5.07 to 9.54 |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 59.38, 73.11, 74.29, 60.68, 49.88 | 49.88 | 74.29 | 1.59 to 4.24 |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 11.61, 10.66, 11.20, 11.65, 11.49 | 10.66 | 11.65 | 2.97 to 5.91 |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 52.48, 60.77, 65.29, 66.07, 47.16 | 47.16 | 66.07 | 1.09 to 3.42 |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 13.69, 12.46, 13.53, 15.90, 14.36 | 12.46 | 15.90 | 2.09 to 4.23 |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 52.84, 48.77, 48.89, 46.92, 46.21 | 46.21 | 52.84 | 1.05 to 2.39 |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 7.92, 7.36, 7.83, 11.42, 8.10 | 7.36 | 11.42 | 1.69 to 4.41 |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 41.47, 39.81, 39.15, 40.53, 52.03 | 39.15 | 52.03 | 1.10 to 2.61 |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 17.3, 9.3, 9.2, 16.9, 15.4 | 9.2 | 17.3 | 10.20 to 30.18 |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 43.8, 43.7, 55.0, 42.6, 43.9 | 42.6 | 55.0 | 6.45 to 16.36 |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 8.2, 9.2, 9.6, 7.0, 7.2 | 7.0 | 9.6 | 8.17 to 17.10 |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 37.0, 41.1, 65.0, 38.0, 41.1 | 37.0 | 65.0 | 7.60 to 16.48 |

The memory moves less than the time. On one thread, viGeo's own count was
the same in all five runs of every line. On eight threads it was 99.4 to
110.7 MB over all the lines, and the system's figure for viGeo in the
container was 92.5 to 101.7 MB. GDAL's system figure was 146.8 to 156.2 MB on
eight threads and 452.1 to 460.5 MB on one. Each system figure of the table
is within 4 MB of the same line on 2026-12-01, and within 5 MB of the first
run of this day.

What they say, for the same work, the whole sheet into a folder of tiles:

- **With all cores viGeo was faster in this run.** viGeo took 10.66 seconds
  and GDAL 12.46. The five runs of viGeo's line range from 10.66 to 11.65 s,
  and GDAL's from 12.46 to 15.90. The two ranges do not overlap: viGeo's
  slowest run was 0.81 s faster than GDAL's fastest, and the two fastest are
  1.80 s apart, which is 14 percent of GDAL's time. The two sets of five were
  made one after the other, not mixed: viGeo's from 23:12 to 23:13 and
  GDAL's from 23:18 to 23:19 US Eastern time. What the Mac did between them
  is not known. On 2026-12-01 the two took about the same time.
- **On one thread this run does not tell which is faster.** viGeo took
  47.16 seconds and GDAL 46.21. The five runs of viGeo's line range from
  47.16 to 66.07 s, and GDAL's from 46.21 to 52.84, so the ranges overlap,
  and the two fastest are 0.95 s apart. viGeo's five runs are further apart
  (66.07 over 47.16, 1.40 times) than GDAL's (1.14 times). On 2026-12-01
  GDAL was faster, 49.6 seconds against 67.7.
- **viGeo holds less memory**: 99 MB against 147 MB on eight threads, and
  19 MB against 459 MB on one.

The same program moves with the machine. GDAL's program did not change
between the three days. Its line on eight threads took 13.89 s on
2026-12-01, 22.94 s in the first run of 2026-12-21 and 12.46 s in the second,
and its line on one thread 49.56, 66.88 and 46.21 s. What moved it is not
known.

Against the other two tables, line by line:

- **The first run of 2026-12-21.** Eleven of the twelve lines are faster in
  the second run, by 0.40 to 20.67 s. The one that is not is viGeo's whole
  sheet into one PMTiles file on eight threads in the container: 16.22 s
  against 14.51, which is 1.71 s more. Its five runs, 16.22 to 36.62 s, are
  the widest apart of this run (2.26 times), and the load in the virtual
  machine at those five runs went up to 9.54, where at the other lines in
  the container it went up to 5.91 at most. Why that line did not follow the
  others is not known.
- **2026-12-01.** Every line is faster. The least change is viGeo's whole
  sheet into one PMTiles file on eight threads in the container: 16.35 s
  then and 16.22 s now. The others are 1.43 to 38.20 s faster. GDAL's two
  lines, whose program did not change, are 1.43 s and 3.35 s faster too. How
  much of the change in viGeo's lines is M13's and how much is the machine's
  is not known. M13's own runs, made on one day, are the measure of M13:
  see [the part for M13](#since-m13-the-projection-math).

The two do not do quite the same work. GDAL projects some positions and
fills in the rest, within an eighth of a pixel, and viGeo projects every
one. GDAL's tiles here are not the ones the comparison checks viGeo
against: those are made with exact positions, in several passes, and take
longer.

**The first run of 2026-12-21.** It is kept, with its table and its five
runs, for three reasons. The changelog and the part for M13 name its
numbers. It was the first of the two. And with the second it shows how far
one line moves between two runs of the same program on the same day. It ran
from 20:50 to 21:37, US Eastern time (2,811 s), with the program of commit
008170d, and the one-minute load at its launch was 29.98. It was made with a
copy of the script that printed the lines of the single runs before they
were in the repo. The copy was the same in all else but for how the lines
are written. The second run was made with the repo's own script.

| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 14.51 s | 96 MB | 102.9 MB |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 65.27 s | 19 MB | 19.6 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 24.10 s | 95 MB | 99.2 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 67.04 s | 19 MB | 19.2 MB |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 22.94 s | 150 MB | |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 66.88 s | 456 MB | |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 9.88 s | 99 MB | 105.1 MB |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 42.67 s | 19 MB | 19.6 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 9.6 s | | 104.0 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 45.0 s | | 19.6 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 7.5 s | | 110.9 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 39.7 s | | 19.6 MB |

The Mac was not quiet then either. The load average, the figure for one
minute, was 88.95 at 20:41, 31.16 just before the start, 29.98 at the launch
and 12.55 at the end. In 19 samples of the processor between 20:42 and 20:49,
the idle share was 0.0 to 70.46 percent, and under 2 percent in 10 of them.
At the end of each of the 20 runs on the Mac itself the load was 11.89 to
28.46. In the container's virtual machine, at the end of each run, it was
2.41 to 11.93. What ran during the runs was not looked at, so it is not
known. The times are in seconds, in the order the runs were made.

| Program | Work | Threads | The five runs | Smallest | Largest |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 38.97, 24.81, 15.12, 14.51, 29.02 | 14.51 | 38.97 |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 98.76, 241.76, 72.47, 65.27, 128.86 | 65.27 | 241.76 |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 39.77, 40.02, 34.24, 35.82, 24.10 | 24.10 | 40.02 |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 67.04, 70.66, 105.34, 122.43, 72.20 | 67.04 | 122.43 |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 23.72, 22.94, 29.35, 24.93, 39.24 | 22.94 | 39.24 |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 116.36, 71.96, 67.56, 74.70, 66.88 | 66.88 | 116.36 |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 9.90, 9.88, 10.63, 11.73, 11.54 | 9.88 | 11.73 |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 47.28, 48.85, 51.20, 42.67, 44.56 | 42.67 | 51.20 |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 12.5, 11.7, 12.9, 10.5, 9.6 | 9.6 | 12.9 |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 48.7, 48.4, 45.0, 52.0, 52.6 | 45.0 | 52.6 |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 9.0, 8.0, 7.5, 9.2, 8.0 | 7.5 | 9.2 |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 41.8, 39.7, 62.0, 42.1, 52.5 | 39.7 | 62.0 |

The memory moved less than the time: on one thread viGeo's own count was the
same in all five runs of every line, and on eight threads it was 99.2 to
110.9 MB over all the lines. Each system figure of the table was within 4 MB
of the same line on 2026-12-01.

What it said, for the whole sheet into a folder of tiles: with all cores,
viGeo took 24.10 seconds and GDAL 22.94. The ranges of the five runs,
24.10 to 40.02 s and 22.94 to 39.24, overlap, so that run did not tell which
was faster. On one thread the two took 67.04 and 66.88 s, and their ranges,
67.04 to 122.43 s and 66.88 to 116.36, overlap too. viGeo held less memory:
95 MB against 150 on eight threads, and 19 MB against 456 on one.

**The earlier run, of 2026-12-01.** It is kept here because the
[M13 part](#since-m13-the-projection-math) holds numbers against it, and
because the changelog has only some of its lines.

| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 16.35 s | 98 MB | 104.5 MB |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 88.08 s | 19 MB | 19.6 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 14.27 s | 99 MB | 105.5 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 67.69 s | 18 MB | 19.3 MB |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 13.89 s | 151 MB | |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 49.56 s | 460 MB | |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 15.45 s | 96 MB | 101.1 MB |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 65.26 s | 18 MB | 19.6 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 11.6 s | | 104.0 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 58.2 s | | 19.7 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 14.0 s | | 103.1 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 52.9 s | | 19.6 MB |

This is the script's output of 2026-12-01, with three runs for each line,
on a Mac with eight cores, four fast and four slow, with GDAL 3.13.3. The
viGeo lines are for the program of M9, before M13. Other programs were using
the Mac at the time, which shows: the cropped chart is less work than the
whole sheet and still came out slower in one line, and the two one-thread
lines for the whole sheet in the container are 20 seconds apart. Take the
numbers as rough.

What they said, for the same work, the whole sheet into a folder of tiles:

- **With all cores the two took about the same time**: 14.3 seconds for
  viGeo and 13.9 for GDAL.
- **On one thread GDAL was faster**: 50 seconds against 68.
- **viGeo held less memory**: 99 MB against 151 MB on eight threads, and
  18 MB against 460 MB on one.

Before M9 viGeo took 90 seconds for the whole sheet, on one thread. On this
Mac it took 11.6 seconds on eight cores and 58.2 on one at the end of M9,
and 9.2 and 42.6 in the second run of 2026-12-21 (9.6 and 45.0 in the
first). Those are all with tiles of 256 pixels. With tiles of 512 pixels it
took 6.1 and 30.1 seconds in the run of 2026-12-22.

## Where the time goes now

A ten-second sample of the program on one thread, before and after this
milestone:

| Work | Before | After |
|---|---|---|
| PNG encoding | 17 % | 44 % |
| Projection math | 29 % | 42 % |
| Decoding the chart's rows | 35 % | 7 % |
| File reads and writes, copying bytes | 12 % | 3 % |
| Clearing outside the crop boundary | 4 % | 0 % |
| The rest | 2 % | 4 % |

The shares on the right are of a smaller whole: one thread's work went from
70 seconds of processor time to 53.

Two kinds of work are left, and both were left on purpose.

- **Projection math.** viGeo projects every pixel. GDAL projects some and
  fills in the rest, within an eighth of a pixel. Doing the same would cost
  the pixel-for-pixel match with GDAL that the comparison rests on.
- **PNG encoding.** It belongs with the choice of tile format, which was
  still open then. M15 took it up: each tile is now the smallest PNG that
  keeps every pixel, and the program tries two compressions of a tile that is
  not a palette tile. No sample of the time that costs has been taken.

The table of shares above is of the program as it was in M9. No new sample
was taken after the change that M13 made, which the next part tells, and none
after M15 changed the PNG writer. So the shares are not known for today's
program.

## Since M13: the projection math

(Added on 2026-12-18. The text above stays as it was in M9, except the part
"Compared with GDAL", which was made again on 2026-12-21, in two runs.)

M13 changed the first of the two kinds of work that were left. GDAL's kind
of shortcut, which is to project some positions and fill in the rest, is
still not done: viGeo projects every pixel, and the pixel-for-pixel match
with GDAL stays. What changed is that the projections work out the math of a
latitude once for a row of pixels, and not once for each pixel. A tile's
positions come row by row, and every pixel of a row has the same latitude.
This is no approximation. It is the same function of the same number, called
once where it was called for each pixel, so every position keeps its bits.
M13 also copied the math functions into `crates/proj`, so that the program
gives the same bytes on every platform. A scratch copy that used the `libm`
crate's functions without the row-wise change took 70.40 s of processor time
on one thread where the program of that day took 49.69 s.
[platforms.md](platforms.md) has why the two changes were made together, and
those numbers.

**The Mac, before and after.** The Washington sectional, cropped, into one
PMTiles file, with `vigeo tile`, on a Mac with eight cores. Three runs each
on 2026-12-18, with browsers open on the machine, measured with
`/usr/bin/time -l`. "Before" is the program as it was before M13's first
commit. "After" is the program at the end of step 1 of M13: the copied math
functions, the row-wise change and the square root in `crates/tiles`. The
smallest of three is in bold.

| | One thread, clock | One thread, processor time (user) | 8 threads, clock |
|---|---|---|---|
| Before, three runs | 76.5 s, 59.7 s, 60.8 s | 57.3 s, 53.1 s, 53.9 s | 12.4 s, 14.2 s, 12.3 s |
| After, three runs | 41.4 s, 37.7 s, 36.0 s | 37.3 s, 36.2 s, 35.3 s | 7.2 s, 10.5 s, 8.5 s |
| Smallest of three, before | **59.7 s** | **53.1 s** | **12.3 s** |
| Smallest of three, after | **36.0 s** | **35.3 s** | **7.2 s** |

- **The output is the same file both ways.** It has 243,696,947 bytes and
  the SHA-256
  `ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`. That is
  M13's file, with tiles of 256 pixels. M15's is smaller.
- **The memory is the same within the noise.** The system's peak resident
  memory was about 27 to 35 MB on one thread and 127 to 135 MB on 8, before
  and after. In a run of the commands of CI's job for Arm Linux, made on the
  Mac on 2026-12-18, the program's own count on 8 threads was 104.8 MB at
  most, and the run took 7.3 s. The table "Memory" above has 105 MB.
- **Take the numbers as rough.** The machine had browsers open. The first
  run before took 76.5 s and the other two about 60 s. On one thread the
  "before" runs, 59.7 s at the least, are slower than the 52.9 s that the
  table of 2026-12-01 has for the cropped chart. On 8 threads they, 12.3 s at
  the least, are faster than its 14.0 s. The Mac was in use on both days.
- **The table "Compared with GDAL" was made again on 2026-12-21**, after
  M13, with `scripts/benchmark.sh 5`, twice. The table of 2026-12-01 is kept
  there, as the earlier run. Two of the new tables' lines are the same work
  as the table here: the cropped chart into one PMTiles file, "on this
  machine". In the second run, the main one, they are 37.0 s on one thread
  and 7.0 s on 8, the smallest of five runs each (37.0, 41.1, 65.0, 38.0 and
  41.1 s, and 8.2, 9.2, 9.6, 7.0 and 7.2 s). Against the smallest of three
  above, 36.0 s and 7.2 s, that is 1.0 s more on one thread and 0.2 s less on
  8. On one thread 37.0 s lies inside the spread of the three runs above,
  36.0 to 41.4 s. On 8 threads 7.0 s lies outside it, 0.2 s under its lowest
  run, which is 7.2 to 10.5 s. The first run of the day had 39.7 s and 7.5 s,
  both inside. The tables differ in more than the day: the program is that of
  commit 7b0995a (008170d in the first run) and not that of step 1 of M13, the
  time there is the program's own figure and here it is `/usr/bin/time`'s,
  and the load on the Mac at the end of the runs there was 6.45 to 30.18 (11.89
  to 28.46 in the first run), where here it was not noted, and browsers were
  open. The lines "in the container" are not held against this table: they
  run on Linux in a virtual machine, and their time is `/usr/bin/time`'s.
- **Not timed on Linux, before and after.** The row-wise change was timed on
  the Mac only. The numbers from GitHub below are of the program after the
  change, and there is no run from before it on Linux to hold them against.

**On GitHub, on 2026-12-18.** CI run 50408602332, on commit `3739015`, tiled
Washington in two jobs, and these are the numbers that the program prints at
its end. Each is one run, not the smallest of three.

| Where | Threads | Time | The program's own count of memory, at most |
|---|---|---|---|
| GitHub's Arm Linux machine (`pi` job), the native program with its own settings | 4 | 12.2 s | 56.9 MB |
| GitHub's x86-64 machine (`browser` job), the program in wasm, run by Node v24.24.0 with our host | 1 | 103.0 s | 19.5 MB |

Both wrote 6866 tiles and skipped 253 empty ones, in a file of 243.7 MB. That
was before M15, with tiles of 256 pixels, and it was not made again for the new
form. The Arm machine is not a Raspberry Pi, and the numbers are its own. The
Mac's runs are on another machine. They are not set against these.
[platforms.md](platforms.md) has the rest of the run.

## Not covered yet

- Timings on a phone and on a real Raspberry Pi (M13). Neither was timed.
  The owner named an iPhone 13 Pro Max, which needs a public page on https.
  He did not answer the question about that page. It is open, proposed for
  M14, and not decided. He also named Xcode's simulators, which run on the
  Mac's processor. He named no Raspberry Pi and no Android phone. GitHub's
  Arm Linux machine stood in for a Pi: its time and memory are above, and it
  is not a Pi. [platforms.md](platforms.md) has the times in the browser, in
  Bun and in the simulator, all on the Mac, and what is not checked. With one
  thread the program starts no thread at all, which is what a system without
  threads needs. In wasm it ran on one thread, and `--threads` above 1 fails
  there.
- The memory of the browser's own process, and the time and memory of any
  chart other than Washington on GitHub's Arm machine and in Node.
- A smaller tile format. (M15 took it up. It has no tile format but PNG, and
  no tile that loses a pixel. Each tile is the smallest PNG that keeps every
  pixel.)
