# Dense excluded-collider scaling supplement

AMD EPYC 9V45 hosted four-vCPU allocation, 7000 particles, 2048 excluded colliders, 60 warmup / 200 measured ticks, 3 repetitions. Same source and harness as the initial scaling report. [Job](https://github.com/techrote/salvaformance/actions/runs/47562369292/job/145806338848).

| Background processes | 1 worker mean ms | 2 workers mean ms | 4 workers mean ms |
|---:|---:|---:|---:|
| 0 | 23.5424 | 13.1410 | 10.4270 |
| 2 | 34.0909 | 18.9184 | 19.1925 |
| 4 | 44.8633 | 50.6990 | 155.3572 |

Escape counts 0–6 depending on run; the original dense fixture leaks, so this is a contention experiment rather than correctness admission. Four workers under four competing CPU processes incur 422.1239 ms average repeat p95. Prior 1000-particle cohorts show the same policy reversal. This supports explicit thread budgeting rather than using all CPUs regardless of external load. No universal thread count inferred from hosted runners. Raw 27-row CSV alongside report.