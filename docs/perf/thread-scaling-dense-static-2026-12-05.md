# Final fixed-sample dense scaling cohort

[Campaign](https://github.com/techrote/salvaformance/actions/runs/47562369292) now 4/4 jobs passed, 108 matched observations total; [dense job](https://github.com/techrote/salvaformance/actions/runs/47562369292/job/145806338947). AMD EPYC 9V74 80-Core Processor, hosted four-vCPU allocation, 7000 particles, 1024 boundaries and fixed 1800 samples, 60 warmup / 200 measured steps, three repeats.

| Background processes | 1 worker mean ms | 2 workers mean ms | 4 workers mean ms |
|---:|---:|---:|---:|
|0|34.3764|18.6992|15.4810|
|2|48.9749|27.8138|28.5955|
|4|65.5635|72.1681|237.4736|

Four-worker mean p95 under four competing processes 650.440 ms; one-worker p95 149.728 ms. Dense fixture escapes persist in both run configurations (0–5 observed); report performance, not correctness admission. All four cohorts show policy reversal with load. Explicit worker budget has now been implemented independently in godot-rapier-physics-pixelmod; no inference of universal 5600X optimum. Full per-phase evidence remains in CI artifacts. Raw final 27 rows alongside report.
