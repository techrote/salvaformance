# Initial thread scaling and contention evidence — 2026-12-05

Exact instrumented combined source parent f0232be2fb22e93caf435048369e6492c87f87fd; lab 774dd79d0947322a70f8387a9698e145b3e3d079. [Campaign](https://github.com/techrote/salvaformance/actions/runs/47562369292). Four-vCPU hosted allocations; 60 warmup / 200 measured steps, 3 repeats per load/worker combination. Means of repeat statistics, no affinity pinning. Background Python arithmetic is a contention proxy; results do not establish owner machine optimum.

## scaling (excluded, 1000, 2048)
AMD EPYC 7763 64-Core Processor; [job](https://github.com/techrote/salvaformance/actions/runs/47562369292/job/145806338540).

| Competing processes / Salva workers | Mean ms | p95 ms | Maximum escapes |
|---|---:|---:|---:|
| 0/1 | 2.1848 | 2.9537 | 0 |
| 0/2 | 1.4050 | 1.8885 | 0 |
| 0/4 | 1.3002 | 1.7512 | 0 |
| 2/1 | 3.0075 | 4.1370 | 0 |
| 2/2 | 1.8832 | 2.6244 | 0 |
| 2/4 | 2.0368 | 2.8451 | 0 |
| 4/1 | 3.6703 | 5.9783 | 0 |
| 4/2 | 6.0170 | 12.1620 | 0 |
| 4/4 | 15.5659 | 36.3666 | 0 |

## scaling (static_dense, 1000, 1024)
AMD EPYC 7763 64-Core Processor; [job](https://github.com/techrote/salvaformance/actions/runs/47562369292/job/145806338987).

| Competing processes / Salva workers | Mean ms | p95 ms | Maximum escapes |
|---|---:|---:|---:|
| 0/1 | 3.4212 | 4.3722 | 0 |
| 0/2 | 2.1160 | 2.6939 | 0 |
| 0/4 | 1.9129 | 2.4808 | 0 |
| 2/1 | 4.9404 | 6.3189 | 0 |
| 2/2 | 2.9901 | 3.8682 | 0 |
| 2/4 | 3.2151 | 4.1623 | 0 |
| 4/1 | 6.5101 | 9.6780 | 0 |
| 4/2 | 9.3220 | 15.1104 | 0 |
| 4/4 | 23.1921 | 67.6566 | 0 |

At capture 2/4 cohorts passed. Remaining cohorts: scaling (excluded, 7000, 2048): in_progress; scaling (static_dense, 7000, 1024): in_progress.

Initial 1000-particle results: four workers fastest without competing load; two workers faster with two competing processes; one worker fastest with four competing processes. A dedicated, bounded fluid pool and explicit worker policy should be prioritized for CyberSand (owner 6C/12T differs from this 4-vCPU host). Avoid hardcoding a universal optimum. Dense 7000-particle results and owner hardware must be evaluated before final policy.

