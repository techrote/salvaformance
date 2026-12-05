# Boundary performance checkpoint — 2026-12-05

Disposition: IN PROGRESS / HOLD. No upstream publication, release claim or CyberSand runtime change. This report reconciles completed CI jobs after the earlier issue #10 checkpoint; it does not mark the acceptance criteria closed.

## Source and evidence

- Frozen 0.11.0 master: 34eda88e559248f21e4dbbb5894a7df997d16fb3.
- Baseline lab: 5b730523dff84bd33b2d72bcc1fe0db7dc498cc4; [180-row report](https://github.com/techrote/salvaformance/blob/perf/boundary-lab-001/docs/perf/baseline-2026-12-05.md), [7/7 jobs](https://github.com/techrote/salvaformance/actions/runs/47546507466).
- Profiling: candidate 1853bc3806e982b1a634193b10da9aa2e6394870; formatting correction 0f40bc5d5d665e510e215216aeeeacc1eb65549e. [Report](https://github.com/techrote/salvaformance/blob/perf/phase-profiling-001/docs/perf/phase-profiling-2026-12-05.md), [CI](https://github.com/techrote/salvaformance/actions/runs/47546993419): matched profiling and all 16 library test combinations passed; four Clippy jobs and formatting failed. Formatting correction not yet qualified here. Strict lint and no-overhead claims remain open.
- Dispatch control 0733a9f420f408d0912564aa3f021b51a4cfa844; threshold f9e464941ebad8fe7cdd137875a046430853bcd3; flatten 8414f60b8e702ca56e862af167a728c49c775367. [Previous four-cohort report](https://github.com/techrote/salvaformance/blob/perf/boundary-dispatch-lab-001/docs/perf/boundary-dispatch-2026-12-05.md), [now 17/17 CI jobs](https://github.com/techrote/salvaformance/actions/runs/47547651336), including all 12 numerical jobs and all five performance jobs.
- Group-skip control f34026441fb307ecbcabd2c8dc3fb8d6497c0011; candidate 24c8af08ab489220750b85d03afaca5258b9a7dd. [12/12 CI jobs](https://github.com/techrote/salvaformance/actions/runs/47548126176), including all 8 numerical and 4 comparison jobs. Dynamic-only skip; static samples preserved, group changes/re-entry and multiple fluids covered by tests.

## Newly completed dense dispatch cohort

[Job 145759824243](https://github.com/techrote/salvaformance/actions/runs/47547651336/job/145759824243), artifact dispatch-static_dense-7000 ID 15944786452. Linux hosted runner, AMD EPYC 7763, 4 logical CPUs/2 physical cores, Rust 1.100.1. Fixed 1800 boundary points, 7000 particles; 60 warmup, 200 measured steps, two repeats per variant. Values below are averages of repeat means, ms, derived from the logged CSV. Each comparison is within the same runner/job.

| Boundaries | Workers | Control | Threshold | Flatten |
|---:|---:|---:|---:|---:|
|4|1|42.030|42.459|42.304|
|16|1|40.678|41.710|41.628|
|64|1|40.803|41.185|41.632|
|256|1|39.171|39.409|39.551|
|1024|1|39.632|39.622|40.241|
|2048|1|40.797|40.527|41.289|
|4|4|19.362|19.250|19.097|
|16|4|19.333|19.302|20.270|
|64|4|19.324|19.234|18.819|
|256|4|20.905|19.188|19.045|
|1024|4|21.008|19.763|19.847|
|2048|4|20.841|20.377|20.173|

At 1024 boundaries the four-worker flatten candidate reduces mean step by 5.5%; at 16 it is 4.8% slower, with average repeat p95 46.045 vs 40.268 ms. At 2048, flatten reduces mean by 3.2%. Large-particle workload is solver-dominated; two repeats are insufficient to dismiss regressions. Escapes occur in some control and candidate runs and counts differ; numerical unit tests pass but trajectory-level escape equivalence is not established.

Prior fixed-sample 1000-particle N=1024/4-worker EPYC 9V45 result: control 2.1232, threshold 1.3302, flatten 1.2527 ms. N=2048: 1.4582/1.3817/1.2615 ms. Flatten remains provisional, not selected for release.

## Newly completed group-skip comparison

Linux hosted runners, 4 logical CPUs/2 physical cores, Rust 1.100.1, 4 workers; 60 warmup/200 measured steps, 2 repeats. Values are averages of repeat means from logged CSV, not cross-machine comparisons. N denotes excluded tiles in excluded mode (four additional interacting basin boundaries), total boundaries in static/dynamic.

| Mode | Particles | N | CPU | Control step ms | Skip step ms | Control update ms | Skip update ms |
|---|---:|---:|---|---:|---:|---:|---:|
|excluded|1000|4|9V74|1.08008|1.06394|0.04896|0.03017|
|excluded|1000|256|9V74|1.15166|1.00464|0.18062|0.03169|
|excluded|1000|1024|9V74|1.58010|1.04674|0.57645|0.04066|
|excluded|1000|2048|9V74|2.14001|1.06804|1.10914|0.05361|
|excluded|7000|4|9V45|11.05113|10.97190|0.05284|0.03424|
|excluded|7000|256|9V45|11.07107|10.74621|0.19629|0.04216|
|excluded|7000|1024|9V45|11.43594|10.97113|0.63000|0.07020|
|excluded|7000|2048|9V45|12.28009|11.07498|1.21168|0.10777|
|dynamic|1000|4|9V74|1.04978|1.11471|0.03013|0.03088|
|dynamic|1000|256|9V74|3.97170|4.01392|0.26435|0.26580|
|dynamic|1000|1024|9V74|28.60659|28.26303|1.08544|1.08793|
|static|1000|4|9V45|0.69532|0.69320|0.00076|0.00076|
|static|1000|2048|9V45|0.75286|0.75360|0.01764|0.01721|

At excluded N=2048, 1000 particles, mean step decreases 50.1%, boundary update 95.2%, average repeat p95 2.49046 -> 1.43169 ms; 7000 particles mean decreases 9.8%, update 91.1%. Dynamic N=4 shows +6.2% mean in two repeats (p95 lower), so retain no-regression gate. Dense excluded cases have differing escape counts (e.g. N=2048 control average 2, skip average 3); investigate rather than assume harmless. Static controls near unchanged.

Evidence: [1000 excluded job](https://github.com/techrote/salvaformance/actions/runs/47548126176/job/145761347127), artifact 15944775867; [7000 excluded job](https://github.com/techrote/salvaformance/actions/runs/47548126176/job/145761347117), artifact 15944752513; [dynamic job](https://github.com/techrote/salvaformance/actions/runs/47548126176/job/145761347084), artifact 15944795770; [static job](https://github.com/techrote/salvaformance/actions/runs/47548126176/job/145761346920), artifact 15943649612. Raw logs and archives retained in Actions; this report records the summaries, not an archive checksum audit.

## Remaining acceptance gates and next sequence

1. Archive complete raw results in docs/perf, run matched lint baseline/delta and qualify exact formatted revisions. Increase repeats, include serial/parallel large-boundary and upstream-example cases; establish trajectory/escape correctness. The dynamic basin subdivision also increases actual sample/contact workload; fixed-sample tests isolate dispatch.
2. Select dispatch approach only after regressions resolved. Prepare independent minimal upstream-bound changes, combined integration candidate and 0.10.0 backport (base 51c153e05974836eea17db445e30f1ff64bb5b32); remeasure both versions. Draft upstream text on issue #10; do not publish upstream.
3. Godot-Rapier main and v0.35.2: no new fork branch/build yet observed. Build pinned exact-source Windows/Linux packages and SHA-256 manifests, plain-Godot windowed comparison, registration measurement, adoption/licence notes. Keep CyberSand production runtime untouched.
4. API issue #12: separate point API, collision-group repro, thread-pool and tuning branches; no implementation yet observed. Follow-up Salva #11: wait for selected boundary baseline; extend benchmark under CPU contention and maintain experiments on pixelmod only.
