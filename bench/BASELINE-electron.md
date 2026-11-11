# Resource baseline: Electron version

Measured on 2026-11-11 as the reference point for the Rust rewrite.
Run the same measurements against the Rust build and fill in the empty column of the comparison table at the bottom.

## Test environment

| | |
|---|---|
| Machine | Apple M1, 8 cores, 8 GB RAM |
| OS | macOS 27.0.1 |
| Electron | 28.3.3 (darwin-arm64) |
| Node (host, for npm) | v26.7.0 |
| App | `main.js`: tray icon with 2 frames, `systeminformation.currentLoad()` polled every 2 s, frame interval 100–1000 ms depending on CPU load |
| System state during test | Mostly idle, so the app sat at the 1000 ms frame interval (30 of 33 polls; 3 at 500 ms) |

## Results

### Memory

| Metric | Value |
|---|---|
| **Physical footprint (total)** | **143 MB** (main 116–120 MB, GPU helper 16 MB, utility helper 12 MB) |
| RSS total, fresh launch (60 s avg) | 299.7 MB (peak 301.3 MB) |
| RSS total, after ~3 min running (60 s avg) | 268.7 MB (peak 269.2 MB) |
| RSS per process (after ~3 min) | main 192 MB · GPU helper 42 MB · utility helper 35 MB |

> **Compare footprints, not RSS.** RSS counts shared Chromium/framework pages several times over. `footprint` (macOS phys_footprint) is what Activity Monitor's "Memory" column shows, so it's the fair number to compare.

### CPU

| Metric | Value |
|---|---|
| **Avg CPU, idle system** | **0.8–1.0 %** of one core (two 60 s runs: 0.82 %, 1.02 %) |
| Peak CPU (1 s sample) | 4.6–5.8 % |
| Accumulated CPU time | ~1.0 s per minute of running (2.87 s after 2 m 44 s) |
| Energy impact (`top` POWER) | 1.5 (main), 0.0 (helpers) |
| Idle wakeups (`top` IDLEW, per 5 s sample) | 30 (main) + 2 + 3 |

### Processes and threads

| Metric | Value |
|---|---|
| Processes | 3 (main, GPU helper, utility helper) |
| Threads (all processes) | 51 |

### Startup (cold, 3 runs)

| Metric | Run 1 | Run 2 | Run 3 |
|---|---|---|---|
| Launch → "Frames loaded" (tray icon visible) | 343 ms | 333 ms | 332 ms |
| Launch → first CPU poll logged | 2408 ms | 2390 ms | 2417 ms |

The CPU-poll time is mostly the 2 s `setInterval` delay, not startup cost.

### Size on disk

| Item | Size |
|---|---|
| Electron runtime (`node_modules/electron/dist`) | 232 MB |
| All of `node_modules` (includes electron-builder dev deps) | 432 MB |
| `systeminformation` | 844 KB |
| App code + assets (`main.js` + `assets/`) | 12 KB + 264 KB |

A packaged `.app` / `.dmg` wasn't built. Run `npm run build-mac` and record its size here if you want a shippable-size comparison.

## How to reproduce

```bash
# 1. launch
node_modules/electron/dist/Electron.app/Contents/MacOS/Electron . > app.log 2>&1 &
P=$(pgrep -f "Electron.app/Contents/MacOS/Electron \.$")

# 2. 60 s sampling of the whole process tree (rss, cpu, threads, nprocs) → CSV
bench/measure.sh $P 60 samples.csv
awk -F, 'NR>1{n++;r+=$2;c+=$3;if($2>mr)mr=$2;if($3>mc)mc=$3}END{printf "avgRSS=%.1fMB peakRSS=%.1fMB avgCPU=%.2f%% peakCPU=%.1f%%\n",r/n/1024,mr/1024,c/n,mc}' samples.csv

# 3. physical footprint (the number to compare)
footprint $P $(pgrep -P $P) | grep -i footprint

# 4. energy / wakeups
top -l 2 -s 5 -stats pid,command,cpu,power,idlew -pid $P

# 5. startup: time from launch until the tray-ready log line appears
```

For the Rust build, point `measure.sh` at its PID. It walks child processes, so it works for a single process too. For step 5, add a log line at the same point (tray icon set with the first frame).

Measure on a mostly idle system so the frame interval matches (1000 ms). A busy system speeds the animation up to 100 ms and inflates CPU for both versions.

## Comparison

Rust numbers and methodology notes are in [RESULTS-rust.md](RESULTS-rust.md).

| Metric | Electron | Rust |
|---|---|---|
| Physical footprint | 143 MB | 12 MB |
| RSS total (steady) | 269–300 MB | 48–51 MB |
| Avg CPU (head-to-head, same 120 s window) | 1.13 % | 1.28 % |
| Energy impact | 1.1–1.5 | 1.2–1.3 |
| Idle wakeups / 5 s | ~33 | ~10 |
| Processes | 3 | 1 |
| Threads | 51 | 6 |
| Startup → tray ready | ~335 ms | ~134 ms |
| Runtime + app size on disk | ~232 MB | 872 KB |
