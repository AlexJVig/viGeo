# Speed and memory

viGeo tiles a sectional on all the machine's cores and stays under a fixed
amount of memory. This page says how, what the budget is, and how viGeo
compares with GDAL on the same chart and the same machine.

## How the work is shared out

The top zoom is made in blocks of 8 by 8 tiles: the tiles that lie under
one tile three zooms out.

- **A thread makes a whole block.** It reads the block's part of the chart
  once, cuts the block's tiles from that, crops them, and averages the three
  zooms below them, down to the block's own tile. For a sectional those are
  zooms 12 to 9.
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

`vigeo tile` takes one thread for every core, and no more than 16 by itself.
`--threads <number>` sets any other number.

## One read for a block

An FAA chart is stored one whole row to a strip, and a row is compressed, so
it has to be decoded from its start to get at any part of it. Before this
milestone every tile read its own part of the chart, and each row was
decoded about 80 times in a run. That was a third of the whole time.

Now a block's part of the chart is read once and held in memory, and its 64
tiles are cut from that. A row is decoded about twelve times. The held part
is about 1,500 by 1,500 pixels of one byte each, a little over 2 MB.

Reads that fall outside the held part go to the file as before, so holding
changes how fast a tile is made and never what is in it.

A block's part can be much larger than that. The IFR chart of the sample
set is in full color, at three bytes a pixel, and lies turned in its file,
so a block that is square on the web map needs a box of the file nearly
twice its own size. Its part would be about 19 MB, and on 8 threads the
program held 327 MB. So a part of more than 4 MB is not held whole: it is
held a quarter of the block at a time, or a sixteenth. With that the same
run holds 92 MB. The four VFR charts of the sample set come out as before,
to the byte.

When several charts are merged, a thread holds a part of each chart that
reaches its block. The charts that reach a block share the 4 MB, and a
chart that does not reach it holds nothing meanwhile. Two sectionals
merged hold 204 to 217 MB on 16 threads: [neighbors.md](neighbors.md).

## Memory

The budget is **256 MB** for a sectional, by the program's own count, on any
machine. The owner set it on 2026-12-01, from these measurements on the
cropped Washington sectional:

| Threads | Held at most, by viGeo's count | By the system |
|---|---|---|
| 1 | 20 MB | 24 MB |
| 2 | 32 MB | 44 MB |
| 4 | 54 MB | 74 MB |
| 8 | 105 MB | 120 MB |
| 16 | 195 MB | 210 MB |

CI's Linux machine, with four cores, held 194 MB on 16 threads. The count
does not depend on the number of cores, only on the number of threads.

That is about 8 MB, and 12 MB more for each thread. A thread's 12 MB are the
held part of the chart, the pixels of a few tiles on their way down the
zooms, and the block's finished tiles until they are taken. None of it
grows with the size of the chart.

The budget is why the program takes no more than 16 threads by itself.

**How it is counted.** Every request the program makes for memory passes
through a counter on its way to the system, and the last line the program
prints gives the most it held. The count is the same on every system. It
leaves out what the program does not ask for: its own code, the threads'
stacks, and what the system keeps in hand. The system's figure for the
process is 4 to 20 MB more.

**The ceiling test.** `scripts/compare.sh` has viGeo make its file on 16
threads, whatever the machine has, because that is where it holds the most.
A test then requires that run to have stayed under the budget. It runs with
the comparison, on every change.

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

**The run of 2026-12-21.** This is the table of `scripts/benchmark.sh 5`,
five runs for each line, made after M13. It ran from 20:50 to 21:37, US
Eastern time, on a Mac with eight cores, four fast and four slow, and 16 GB
of memory, with GDAL 3.13.3. The program is that of commit 008170d.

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

**The machine was not quiet.** Before the start, browsers, programs run by
Node and the virtual machine in which Docker runs its containers, which
held other work as well, were using the processor, and none of that is part
of this benchmark. What ran during the runs was not looked at, so it is not
known. The Mac's load average (the figure for one minute, on eight cores)
was 88.95 at 20:41, 31.16 just before the start and 12.55 at the end.
In 19 samples of the processor between 20:42 and 20:49, the idle share was
0.0 to 70.46 percent, and under 2 percent in 10 of them. At the end of each
of the 20 runs on the Mac itself the load was 11.89 to 28.46. In the
container's virtual machine, at the end of each run, it was 2.41 to 11.93.

**The five runs behind each line.** The table has the fastest run of each
line, and the script's lines for the single runs have all five. The run of
2026-12-21 was made with a copy of the script that had those lines before
they were in the repo, the same in all else but for how the lines are
written. The times are in seconds, in the order the runs were made.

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

The memory moves less than the time. On one thread, viGeo's own count was
the same in all five runs of every line. On eight threads it was 99.2 to
110.9 MB over all the lines, and the system's figure for viGeo in the
container was 93 to 105 MB. GDAL's system figure was 145 to 152 MB on eight
threads and 443 to 456 MB on one. Each system figure of the table is within
4 MB of the same line on 2026-12-01.

What they say, for the same work, the whole sheet into a folder of tiles:

- **With all cores the two are close, and this run does not tell which is
  faster.** viGeo took 24.1 seconds and GDAL 22.9. The five runs of viGeo's
  line range from 24.10 to 40.02 s, and GDAL's from 22.94 to 39.24, and the
  two sets of five were made at different times of the run. viGeo's own line
  for one PMTiles file, which is more work than a folder, took 14.51
  seconds, and on 2026-12-01 the folder was the faster of the two. How much
  of that is the machine's and how much is the programs' is not known.
- **On one thread the two took the same time**: 67.0 seconds for viGeo
  and 66.9 for GDAL. On 2026-12-01 GDAL was faster, 49.6 seconds against
  67.7. GDAL's program did not change between the two days, and its line is
  17.3 seconds slower now. Why is not known.
- **viGeo holds less memory**: 95 MB against 150 MB on eight threads, and
  19 MB against 456 MB on one.

The two do not do quite the same work. GDAL projects some positions and
fills in the rest, within an eighth of a pixel, and viGeo projects every
one. GDAL's tiles here are not the ones the comparison checks viGeo
against: those are made with exact positions, in several passes, and take
longer.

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
and 9.6 and 45.0 on 2026-12-21.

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
- **PNG encoding.** It belongs with the choice of tile format, which is
  still open.

The table of shares above is of the program as it was in M9. No new sample
was taken after the change that M13 made, which the next part tells. So the
shares are not known for today's program.

## Since M13: the projection math

(Added on 2026-12-18. The text above stays as it was in M9, except the part
"Compared with GDAL", which was made again on 2026-12-21.)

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
  `ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`.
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
  M13, with `scripts/benchmark.sh 5`. The table of 2026-12-01 is kept there,
  as the earlier run. Two of the new table's lines are the same work as the
  table here: the cropped chart into one PMTiles file, "on this machine".
  They are 39.7 s on one thread and 7.5 s on 8, the smallest of five runs
  each (41.8, 39.7, 62.0, 42.1 and 52.5 s, and 9.0, 8.0, 7.5, 9.2 and
  8.0 s). Against the smallest of three above, 36.0 s and 7.2 s, that is
  3.7 s more on one thread and 0.3 s more on 8. Both lie inside the spread
  of the three runs above, 36.0 to 41.4 s and 7.2 to 10.5 s. The two tables
  differ in more than the day: the program is that of commit 008170d and not
  that of step 1 of M13, the time there is the program's own figure and here
  it is `/usr/bin/time`'s, and the load on the Mac there was 11.89 to 28.46
  (here it was not noted, and browsers were open). The lines "in the
  container" are not held against this table: they run on Linux in a virtual
  machine, and their time is `/usr/bin/time`'s.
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

Both wrote 6866 tiles and skipped 253 empty ones, in a file of 243.7 MB. The
Arm machine is not a Raspberry Pi, and the numbers are its own. The Mac's
runs are on another machine. They are not set against these.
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
- A smaller tile format.
