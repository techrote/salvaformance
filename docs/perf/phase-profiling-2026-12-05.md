# Phase profiling matched evidence — 2026-12-05

Source candidate: 1853bc3806e982b1a634193b10da9aa2e6394870; formatting-only correction: 0f40bc5d5d665e510e215216aeeeacc1eb65549e.
[Run 47546993419](https://github.com/techrote/salvaformance/actions/runs/47546993419), matched job 145757732343.
Artifact 15944006771 SHA-256: 47832b8b0709f7894d80ba400d7580b7384c9ec859ddce26a7de76954359ebdd.
AMD EPYC 9V74, 4 logical CPUs, 2 physical cores, Linux hosted runner; Rust 1.100.1.
1000 particles; radius 0.05; four Rayon workers; 60 warmup and 200 measured steps, two repeats per variant. All variants built from identical dependency lock on the same runner. Numbers below are averages of per-repeat mean step wall-clock time in milliseconds; not cross-machine comparisons.

| Mode | Tiles | Original | Profiling off | Profiling on | Off vs original | On vs original |
|---|---:|---:|---:|---:|---:|---:|
| static | 4 | 0.8787 | 0.9309 | 0.8669 | 5.95% | -1.33% |
| static | 256 | 0.8605 | 0.8704 | 0.8756 | 1.15% | 1.75% |
| static | 1024 | 0.9024 | 0.9083 | 0.9087 | 0.65% | 0.70% |
| dynamic | 4 | 0.9836 | 0.9962 | 1.0000 | 1.28% | 1.67% |
| dynamic | 256 | 4.0655 | 4.2101 | 3.9844 | 3.56% | -1.99% |
| dynamic | 1024 | 28.3744 | 28.2462 | 27.8627 | -0.45% | -1.80% |
| excluded | 4 | 1.0122 | 1.0142 | 1.0186 | 0.19% | 0.63% |
| excluded | 256 | 1.1524 | 1.1424 | 1.1478 | -0.87% | -0.40% |
| excluded | 1024 | 1.5663 | 1.5685 | 1.5705 | 0.14% | 0.27% |

All 16 library test feature/dimension/precision combinations and matched measurement job passed. Original run overall failed: strict Clippy reported many pre-existing lints, and rustfmt required changes (applied in the formatting-only correction above, not yet requalified). Do not claim strict lint admission or a demonstrated zero profiling-off overhead. Two repeats show small variation, largest off delta on static N=4; more repetitions required.

The dynamic N=1024 workload generates many additional samples and contacts as geometry is subdivided. Its instrumented phases therefore measure real extra work as well as dispatch overhead. Fixed-sample controls are required to isolate dispatch. In excluded N=1024, boundary update remains a distinct cost. Timing data are not evidence of the proposed optimizations' speedups yet.

Raw wall-clock and phase rows are retained alongside this report. Phase rows have repeat ordinals reconstructed from sequential logs for each mode/count/phase, verified at two records per combination.
