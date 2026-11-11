#!/usr/bin/env bash
# Samples resource usage of a running menubar app's full process tree.
# Usage: bench/measure.sh <root-pid> [seconds] [outfile.csv]
# Columns: t, total_rss_kb, total_cpu_pct, total_threads, nprocs
set -euo pipefail
ROOT=$1; DUR=${2:-60}; OUT=${3:-samples.csv}

tree() { # root pid + all descendants
  local all; all=$(ps -axo pid=,ppid=)
  local list=$1 frontier=$1
  while [ -n "$frontier" ]; do
    local next=""
    for p in $frontier; do
      next+=" $(echo "$all" | awk -v p=$p '$2==p{print $1}')"
    done
    frontier=$(echo $next); list+=" $frontier"
  done
  echo $list
}

echo "t,rss_kb,cpu_pct,threads,nprocs" > "$OUT"
for ((i=0;i<DUR;i++)); do
  pids=$(tree "$ROOT" | tr ' ' ',')
  rss_cpu=$(ps -o rss=,%cpu= -p "$pids" | awk '{r+=$1;c+=$2}END{printf "%d,%.1f",r,c}')
  thr=0
  for p in ${pids//,/ }; do
    n=$(ps -M -p "$p" 2>/dev/null | tail -n +2 | wc -l); thr=$((thr+n))
  done
  np=$(echo "${pids//,/ }" | wc -w | tr -d ' ')
  echo "$i,$rss_cpu,$thr,$np" >> "$OUT"
  sleep 1
done
