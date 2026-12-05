# Matched combined boundary delivery measurements — 2026-12-05

> Experimental / HOLD. Source-matched engine-free tests only; not a windowed Godot or owner-machine result.

0.10.0 control `51c153e05974836eea17db445e30f1ff64bb5b32`; candidate `bf9d35f009b72812d297782a65563fca4df71c71`.
0.11.0 instrumented control `0733a9f420f408d0912564aa3f021b51a4cfa844`; combined candidate `f0232be2fb22e93caf435048369e6492c87f87fd`.
Each job compares the two versions on the same hosted Linux runner and one dependency lock, 60 warmup + 200 measured steps, 4 interleaved repeats per case. Mean/p95 columns are means of each repeat's step statistics. Escapes are range of observed max-escaped counts across the four repeats. Results are not cross-machine comparisons.

## 0.10.0: [run 47552105841](https://github.com/techrote/salvaformance/actions/runs/47552105841)

Jobs: 7/8 passed, 0 failed, 1 unfinished at capture.

### benchmark (dynamic, 1000, 4 16 256 1024)
[Job 145773914403](https://github.com/techrote/salvaformance/actions/runs/47552105841/job/145773914403); AMD EPYC 9V74 80-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 64 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 1.6582 | 1.6576 | 0.9997 | 1.0120 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 0.9958 | 0.9828 | 0.9869 | 0.9983 | 0–0 | 0–0 |
| 1000 / 16 / 1 | 1.8102 | 1.8093 | 0.9995 | 0.9978 | 0–0 | 0–0 |
| 1000 / 16 / 4 | 1.1376 | 1.0613 | 0.9330 | 0.9511 | 0–0 | 0–0 |
| 1000 / 256 / 1 | 6.1342 | 6.0425 | 0.9850 | 0.9619 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 4.1186 | 3.1178 | 0.7570 | 0.7773 | 0–0 | 0–0 |
| 1000 / 1024 / 1 | 62.4942 | 62.3603 | 0.9979 | 0.9950 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 29.5982 | 25.2100 | 0.8517 | 0.8636 | 0–0 | 0–0 |

- benchmark (static_dense, 7000, 4 16 1024 2048): in_progress / not concluded.
### benchmark (static_dense, 1000, 4 16 64 256 1024 2048)
[Job 145773914471](https://github.com/techrote/salvaformance/actions/runs/47552105841/job/145773914471); AMD EPYC 7763 64-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 96 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 3.1742 | 3.1804 | 1.0019 | 1.0076 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 1.7993 | 1.7475 | 0.9712 | 0.9856 | 0–0 | 0–0 |
| 1000 / 16 / 1 | 3.1847 | 3.1812 | 0.9989 | 0.9986 | 0–0 | 0–0 |
| 1000 / 16 / 4 | 1.9067 | 1.7564 | 0.9212 | 0.9412 | 0–0 | 0–0 |
| 1000 / 64 / 1 | 3.2240 | 3.2217 | 0.9993 | 1.0020 | 0–0 | 0–0 |
| 1000 / 64 / 4 | 2.3040 | 2.0615 | 0.8948 | 1.0210 | 0–0 | 0–0 |
| 1000 / 256 / 1 | 3.2786 | 3.2822 | 1.0011 | 0.9980 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 2.9652 | 1.8577 | 0.6265 | 0.6961 | 0–0 | 0–0 |
| 1000 / 1024 / 1 | 3.4465 | 3.4566 | 1.0029 | 1.0003 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 3.1617 | 1.9025 | 0.6017 | 0.6650 | 0–0 | 0–0 |
| 1000 / 2048 / 1 | 3.5075 | 3.5249 | 1.0050 | 1.0061 | 0–0 | 0–0 |
| 1000 / 2048 / 4 | 2.3162 | 1.9892 | 0.8588 | 0.8837 | 0–0 | 0–0 |

### benchmark (excluded, 1000, 4 256 1024 2048)
[Job 145773914548](https://github.com/techrote/salvaformance/actions/runs/47552105841/job/145773914548); AMD EPYC 9V74 80-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 64 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 1.6838 | 1.6654 | 0.9891 | 0.9856 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 1.0246 | 0.9831 | 0.9595 | 0.9741 | 0–0 | 0–0 |
| 1000 / 256 / 1 | 1.8420 | 1.6763 | 0.9100 | 0.9185 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 1.2217 | 1.0105 | 0.8271 | 0.8716 | 0–0 | 0–0 |
| 1000 / 1024 / 1 | 2.2442 | 1.7109 | 0.7624 | 0.8111 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 1.5710 | 1.0264 | 0.6534 | 0.7239 | 0–0 | 0–0 |
| 1000 / 2048 / 1 | 2.8029 | 1.7874 | 0.6377 | 0.7133 | 0–0 | 0–0 |
| 1000 / 2048 / 4 | 2.1333 | 1.0717 | 0.5024 | 0.5774 | 0–0 | 0–0 |

## 0.11.0: [run 47552032872](https://github.com/techrote/salvaformance/actions/runs/47552032872)

Jobs: 9/14 passed, 4 failed, 1 unfinished at capture.

### comparison (excluded, 1000, 4 256 1024 2048, 1 4)
[Job 145773691208](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691208); AMD EPYC 7763 64-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 64 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 2.0710 | 2.0581 | 0.9937 | 0.9923 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 1.2311 | 1.1807 | 0.9591 | 0.9701 | 0–0 | 0–0 |
| 1000 / 256 / 1 | 2.2573 | 2.0513 | 0.9087 | 0.9295 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 1.4002 | 1.2183 | 0.8701 | 0.9002 | 0–0 | 0–0 |
| 1000 / 1024 / 1 | 2.7946 | 2.1163 | 0.7573 | 0.8086 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 1.9631 | 1.2415 | 0.6324 | 0.7035 | 0–0 | 0–0 |
| 1000 / 2048 / 1 | 3.4977 | 2.1933 | 0.6271 | 0.6968 | 0–0 | 0–0 |
| 1000 / 2048 / 4 | 2.7056 | 1.5026 | 0.5553 | 0.6336 | 0–0 | 0–0 |

### comparison (excluded, 7000, 4 1024 2048, 4)
[Job 145773691274](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691274); AMD EPYC 7763 64-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 24 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 7000 / 4 / 4 | 17.5078 | 17.4501 | 0.9967 | 0.9990 | 1–4 | 0–4 |
| 7000 / 1024 / 4 | 18.5595 | 17.5279 | 0.9444 | 0.9573 | 1–4 | 0–6 |
| 7000 / 2048 / 4 | 19.4266 | 17.6774 | 0.9100 | 0.9734 | 1–4 | 0–3 |

- comparison (static_dense, 7000, 4 16 1024 2048, 1 4): in_progress / not concluded.
### comparison (dynamic, 1000, 4 16 256 1024, 4)
[Job 145773691355](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691355); AMD EPYC 9V74 80-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 32 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 4 | 0.9965 | 1.0353 | 1.0390 | 1.0701 | 0–0 | 0–0 |
| 1000 / 16 / 4 | 1.1349 | 1.0503 | 0.9254 | 0.9555 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 3.9400 | 3.0041 | 0.7625 | 0.7918 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 27.5060 | 23.3192 | 0.8478 | 0.8641 | 0–0 | 0–0 |

### comparison (static_dense, 1000, 4 16 64 256 1024 2048, 1 4)
[Job 145773691368](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691368); AMD EPYC 7763 64-Core Processor; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 96 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 3.1490 | 3.1299 | 0.9939 | 0.9956 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 1.7936 | 1.7603 | 0.9814 | 0.9871 | 0–0 | 0–0 |
| 1000 / 16 / 1 | 3.1585 | 3.1548 | 0.9988 | 1.0081 | 0–0 | 0–0 |
| 1000 / 16 / 4 | 1.9352 | 1.7711 | 0.9152 | 0.9368 | 0–0 | 0–0 |
| 1000 / 64 / 1 | 3.1932 | 3.1866 | 0.9979 | 1.0040 | 0–0 | 0–0 |
| 1000 / 64 / 4 | 2.2789 | 1.7944 | 0.7874 | 0.8302 | 0–0 | 0–0 |
| 1000 / 256 / 1 | 3.2518 | 3.2446 | 0.9978 | 0.9973 | 0–0 | 0–0 |
| 1000 / 256 / 4 | 3.0131 | 1.8375 | 0.6098 | 0.6712 | 0–0 | 0–0 |
| 1000 / 1024 / 1 | 3.4287 | 3.4276 | 0.9997 | 1.0034 | 0–0 | 0–0 |
| 1000 / 1024 / 4 | 3.2745 | 1.9232 | 0.5873 | 0.6175 | 0–0 | 0–0 |
| 1000 / 2048 / 1 | 3.4992 | 3.4846 | 0.9958 | 0.9962 | 0–0 | 0–0 |
| 1000 / 2048 / 4 | 2.3187 | 1.9947 | 0.8603 | 0.8821 | 0–0 | 0–0 |

### comparison (static, 1000, 4 2048, 1 4)
[Job 145773691402](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691402); INTEL(R) XEON(R) PLATINUM 8573C; four logical CPUs, two physical cores (hosted allocation); rustc 1.100.1 (20ddd0171 2026-11-25). 32 raw rows.

| Particles / tiles / workers | Control mean ms | Candidate mean ms | Candidate/control mean | p95 ratio | Control escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 1000 / 4 / 1 | 1.7124 | 1.7339 | 1.0126 | 1.0172 | 0–0 | 0–0 |
| 1000 / 4 / 4 | 1.2199 | 1.1981 | 0.9821 | 0.9868 | 0–0 | 0–0 |
| 1000 / 2048 / 1 | 1.8299 | 1.8498 | 1.0109 | 1.0279 | 0–0 | 0–0 |
| 1000 / 2048 / 4 | 1.3539 | 1.3468 | 0.9948 | 0.9918 | 0–0 | 0–0 |

## Correctness and lint

The 0.10.0 source passed all four package jobs in both serial and parallel-feature configurations. [Trajectory run 47552346395](https://github.com/techrote/salvaformance/actions/runs/47552346395): both 0.10 jobs passed all six stable-order fixtures, twelve total, 12,960,000 scalar comparisons bit-identical, no escaped particles, exact contact/sample/substep counters. The 0.11 jobs failed at lockfile validation because the instrumented candidate adds manifest features; corrected lab pins clean candidate `14feb836d4a2b7bf2e9a471159c01f7dc662b3df`. This does not assert equivalence of nondeterministic multiworker trajectories in the original dense scene.

Four lint artifacts from run 47552032872 were downloaded and checked: each stock/candidate pair has 79 diagnostics for each serial and parallel configuration; counts grouped by diagnostic message and source file match exactly (no added categories/counts). Strict Clippy remains FAIL; no lint suppression used. Rustfmt flagged laboratory files, and a clean 0.11 candidate was created with the relevant formatting corrections, pending independent qualification.

The original dense 7000-particle excluded workload has escapes in both control and candidate, including an increased maximum in one candidate case. Do not mark multiworker trajectory or general no-regression qualification closed. Clean owner-machine A/B and windowed Godot benchmark remain outstanding.

Raw rows: `combined-delivery-2026-12-05.csv`. Raw logs, dependency lock and artifact provenance are retained by the individual jobs. This record deliberately excludes unfinished cohorts.
