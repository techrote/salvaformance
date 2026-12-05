# Opt-in phase profiling (#10)

Candidate; separate from boundary algorithm changes. With `--features profiling`,
call `world.counters.enable()` before stepping. All elapsed times are seconds
accumulated over the substeps of the most recent outer step. Without the feature,
`Timer` is zero-sized and its operations are no-ops. The existing counter API and
required PressureSolver methods remain available; custom solvers have default
profiled adapters and report aggregate kernel/density timings even if they do not
implement detailed split counters.

```sh
cargo run -p salva2d --release --features rapier,parallel,profiling --example boundary_count -- 1024 1000 dynamic 4 60 200
```

Benchmark CSV remains on stdout. Profiling rows (phase, mode, particle count,
tile count, thread count, phase name, mean milliseconds) are written to stderr.
The solver-step aggregate includes preparation and integration not captured by
split timers; pressure and divergence do not overlap. The existing CD counters
remain available. Timing reads use a monotonic clock, with web-time supplying
browser compatibility. No environment-variable switches or simulation changes.

Qualification: pending CI. Check all dimensions and precisions with profiling on
and off, parallel on and off. Compare baseline and candidate on one runner;
report the timing overhead with the feature off and the feature-on phase totals.
Do not claim zero performance overhead until the paired measurement is complete.
