# Resource results: Rust version

Measured on 2026-11-11, same machine and method as [BASELINE-electron.md](BASELINE-electron.md)
(Apple M1, 8 GB, macOS 27.0.1, mostly idle system). Binary: `rust/target/release/cool-shit`.

## Comparison

| Metric | Electron | Rust | Change |
|---|---|---|---|
| **Physical footprint** | 143 MB | **12 MB** | **12× less** |
| RSS total (steady) | 269–300 MB | 48–51 MB | ~6× less |
| Avg CPU, head-to-head (see note) | 1.13 % | 1.28 % | about the same |
| Energy impact (`top` POWER) | 1.1–1.5 | 1.2–1.3 | about the same |
| Idle wakeups / 5 s | ~33 | ~10 | ~3× fewer |
| Processes | 3 | 1 | |
| Threads | 51 | 6 | |
| Startup → tray ready (3 cold runs) | 332–343 ms | 132–136 ms | ~2.5× faster |
| Runtime + app size on disk | ~232 MB | 872 KB | ~270× smaller |

### CPU note: why it's about the same

CPU was measured with **both apps running at once** for 120 s after a 15 s warm-up, so system load and frame rates were identical (both logged about 52 polls at 1000 ms and 15 at 500 ms). The measurement is CPU time consumed (`ps` TIME delta), not `%cpu` samples.

A `sample` profile of the Rust app shows the main thread is idle more than 99 % of the time. Of the busy samples, most are inside AppKit's `-[NSStatusItem _updateReplicants]` → `_redrawReplicantSnapshot`: macOS re-rendering the menu bar item every time its image changes. Electron pays that same OS cost per frame. Both apps spend most of their CPU on this unavoidable work, so the rewrite can't make it noticeably cheaper. The real wins are memory, process and thread count, wakeups, startup time and size.

The first Rust build used `TrayIcon::set_icon` per frame. That PNG-encodes the RGBA buffer, decodes it into a new NSImage and re-measures the status item on every call, and it came out at 1.40 % vs Electron's 1.08 %. The current build builds the two NSImages once per theme and swaps them straight onto the status bar button.

## How these were measured

Same commands as the baseline, plus the head-to-head CPU run:

```bash
E=<electron main pid>; R=<rust pid>; EP="$E,$(pgrep -P $E | paste -sd, -)"
cpus() { ps -o time= -p $1 | awk '{split($1,a,":"); s+=a[1]*60+a[2]} END{print s}'; }
e0=$(cpus $EP); r0=$(cpus $R); sleep 120; e1=$(cpus $EP); r1=$(cpus $R)
# avg % = (t1 - t0) / 120 * 100
```

Cold start uses a log line at the same point in both apps ("Frames loaded successfully", printed once the tray icon has its first frame).
