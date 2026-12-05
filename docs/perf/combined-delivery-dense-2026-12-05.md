# Final dense cohort reconciliation — 2026-12-05

The previously pending 7000-particle fixed-sample campaigns completed successfully. These are four interleaved matched repetitions per case; 60 warmup and 200 measured steps, 1800 fixed boundary samples. CPU AMD EPYC 9V74 hosted 4 vCPU/2 cores. These are performance execution passes, not general correctness admission.

## 0.10.0 — [matched job](https://github.com/techrote/salvaformance/actions/runs/47552105841/job/145773914434)

| Boundaries / workers | Stock mean ms | Combined mean ms | Mean ratio | p95 ratio | Stock escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 4/1 | 34.7961 | 33.9857 | 0.9767 | 0.9766 | 2–2 | 2–2 |
| 4/4 | 15.1614 | 15.2227 | 1.0040 | 0.9997 | 1–2 | 1–3 |
| 16/1 | 36.3883 | 36.5736 | 1.0051 | 1.0050 | 2–2 | 2–2 |
| 16/4 | 15.2065 | 15.2986 | 1.0061 | 1.0120 | 0–3 | 0–2 |
| 1024/1 | 38.8931 | 39.6583 | 1.0197 | 1.0391 | 2–2 | 2–2 |
| 1024/4 | 17.0109 | 15.5885 | 0.9164 | 0.9619 | 0–3 | 1–2 |
| 2048/1 | 37.2932 | 38.6731 | 1.0370 | 1.0072 | 2–2 | 2–2 |
| 2048/4 | 16.6656 | 16.2566 | 0.9755 | 0.9856 | 0–3 | 0–2 |

## 0.11.0 — [matched job](https://github.com/techrote/salvaformance/actions/runs/47552032872/job/145773691338)

| Boundaries / workers | Stock mean ms | Combined mean ms | Mean ratio | p95 ratio | Stock escapes | Candidate escapes |
|---|---:|---:|---:|---:|---:|---:|
| 4/1 | 34.2094 | 34.2996 | 1.0026 | 0.9983 | 2–2 | 2–2 |
| 4/4 | 15.0001 | 15.0955 | 1.0064 | 1.0047 | 0–2 | 1–4 |
| 16/1 | 34.3977 | 34.6397 | 1.0070 | 1.0062 | 2–2 | 2–2 |
| 16/4 | 15.1103 | 14.9046 | 0.9864 | 0.9928 | 0–2 | 0–5 |
| 1024/1 | 34.1744 | 33.6703 | 0.9852 | 1.0077 | 2–2 | 2–2 |
| 1024/4 | 16.2053 | 15.1615 | 0.9356 | 0.9652 | 0–6 | 1–2 |
| 2048/1 | 33.1010 | 33.7049 | 1.0182 | 1.0124 | 2–2 | 2–2 |
| 2048/4 | 15.8049 | 15.4295 | 0.9762 | 0.9898 | 0–2 | 1–4 |

0.10 backport campaign 8/8; instrumented 0.11 10/14 (four inherited strict lint failures). Together with the earlier 472 rows, all 600 matched measurements are archived. Four-worker 16-boundary case is +0.6% (0.10) / -1.4% (0.11), so the earlier +4.8% flatten witness was not repeated; one-worker 0.10 N=2048 still +3.7% mean. Dense multi-worker escape variation persists. Single-worker count equals 2 in both versions and variants, consistent with a pre-existing leaking fixture. Do not close general no-regression/escape acceptance or strict upstream lint.

