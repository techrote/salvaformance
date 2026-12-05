# Phase attribution after the boundary fixes — 2026-12-05

[Complete scaling campaign](https://github.com/techrote/salvaformance/actions/runs/47562369292), 4/4 jobs passed, 108 run rows and 1404 phase observations. Examined all four original CI archives (IDs 15950930975, 15950802828, 15950751017, 15950621438). Instrumented combined source f0232be2fb22e93caf435048369e6492c87f87fd, same fixed geometry and four-vCPU hosted allocation described in scaling plan, three repeats. Below are means of repeat phase means; solver_step includes pressure/divergence so do not add these again. All timings ms.

| Workload (4 Salva workers, no competing load) | Total | Divergence | Solver step | Contacts | Grid | Boundary update | Boundary kernels | Boundary volumes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Excluded 1000 | 1.3000 | 0.3443 | 0.5829 | 0.2640 | 0.0935 | 0.0758 | 0.0648 | 0.0307 |
| Fixed samples 1000 | 1.9127 | 0.4105 | 0.6823 | 0.5166 | 0.1541 | 0.0447 | 0.2346 | 0.0722 |
| Excluded 7000 | 10.4266 | 7.3934 | 8.1628 | 1.0727 | 0.3288 | 0.0945 | 0.0688 | 0.0266 |
| Fixed samples 7000 | 15.4805 | 10.9161 | 12.1038 | 1.5098 | 0.5052 | 0.0975 | 0.2269 | 0.0592 |

At 7000 particles the divergence phase is ~71% of the unloaded native step, total solver ~78%, contacts ~10%, grid ~3%. Under four competing processes and four fluid workers, divergence alone reaches 121.334 ms (excluded) and 182.123 ms (fixed samples). Those are contention-inflated durations, not a claim of physical extra work. Original dense fixture has escape variability; preserve finite/population/trajectory gates and isolate numerical changes.

## Research priority
1. Instrument DFSPH divergence iteration count and cost per iteration, separately from pressure; count contact visits, locks and barriers, and compare controlled no-escape scenarios at fixed dt.
2. Explore an immutable post-contact snapshot/contiguous contact traversal or targeted lock elimination only where ownership is provably frozen. Preserve per-particle order or qualify float tolerance. Benchmark and measure 2D/3D and parallel/serial; do not introduce unsafe aliasing or change solver physics to claim speedup.
3. Evaluate chunking/minimum granularity and explicit worker budgeting, then grid construction. A full HGrid rewrite has limited immediate upside in these measured workloads.
4. Boundary optimisations stay independent; no intentional tunnelling, globule or short-kernel changes upstream. Owner desktop allocation needs separate measurement.

No new solver optimization is claimed in this report. It is the measured rationale for the next targeted experiment.