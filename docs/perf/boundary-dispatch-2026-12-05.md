# Boundary dispatch candidate comparison — checkpoint 2026-12-05

Run [47547651336](https://github.com/techrote/salvaformance/actions/runs/47547651336). Control 0733a9f420f408d0912564aa3f021b51a4cfa844; threshold f9e464941ebad8fe7cdd137875a046430853bcd3; flattened 8414f60b8e702ca56e862af167a728c49c775367. Same dependency lock within each job; independent runners between jobs. All 12 numerical jobs passed, covering three variants, four dimensions/precisions and three feature sets including serial and parallel (36 library-test invocations). 4/5 performance cohorts completed when this snapshot was written.

- comparison (static_dense, 1000, 4 16 64 256 1024 2048, 1 2 4 default): AMD EPYC 9V45 96-Core Processor; 4 logical CPUs, Rust 1.100.1; job 145759824494; 144 wall-time rows.
- comparison (static, 1000, 4 2048, 4): Intel(R) Xeon(R) 6975P-C; 4 logical CPUs, Rust 1.100.1; job 145759824500; 12 wall-time rows.
- comparison (dynamic, 1000, 4 256 1024, 4): AMD EPYC 7763 64-Core Processor; 4 logical CPUs, Rust 1.100.1; job 145759824547; 18 wall-time rows.
- comparison (excluded, 1000, 4 1024 2048, 4): AMD EPYC 9V74 80-Core Processor; 4 logical CPUs, Rust 1.100.1; job 145759824620; 18 wall-time rows.

Each row below averages two repeats, 60 warmup/200 timed steps, four explicitly requested workers, milliseconds mean step wall-clock. The CSVs also retain other thread counts where measured. On these four-logical-CPU hosts default can report the same effective count as explicit four; requested thread mode is reconstructed from the ordered workflow iterations.

| Mode | Particles | Tiles | Requested workers | Control | Threshold | Flatten | Flatten reduction |
|---|---:|---:|---:|---:|---:|---:|---:|
| static_dense | 1000 | 4 | 4 | 1.2778 | 1.2714 | 1.2470 | 2.4% |
| static_dense | 1000 | 16 | 4 | 1.3579 | 1.3583 | 1.2562 | 7.5% |
| static_dense | 1000 | 64 | 4 | 1.5748 | 1.3094 | 1.2234 | 22.3% |
| static_dense | 1000 | 256 | 4 | 2.0486 | 1.3324 | 1.2328 | 39.8% |
| static_dense | 1000 | 1024 | 4 | 2.1232 | 1.3302 | 1.2527 | 41.0% |
| static_dense | 1000 | 2048 | 4 | 1.4582 | 1.3817 | 1.2615 | 13.5% |
| static | 1000 | 4 | 4 | 1.0577 | 1.0438 | 1.0616 | -0.4% |
| static | 1000 | 2048 | 4 | 1.2490 | 1.1649 | 1.1984 | 4.1% |
| dynamic | 1000 | 4 | 4 | 1.2592 | 1.2022 | 1.2837 | -1.9% |
| dynamic | 1000 | 256 | 4 | 4.6993 | 4.4905 | 3.8024 | 19.1% |
| dynamic | 1000 | 1024 | 4 | 32.0864 | 39.0029 | 29.6281 | 7.7% |
| excluded | 1000 | 4 | 4 | 1.0450 | 1.0507 | 1.0854 | -3.9% |
| excluded | 1000 | 1024 | 4 | 1.5747 | 1.5901 | 1.5726 | 0.1% |
| excluded | 1000 | 2048 | 4 | 2.1366 | 2.1136 | 2.1343 | 0.1% |

The static_dense cohort holds 1,800 samples constant across all tile counts. Flattening appears preferable at high boundary counts; threshold can regress expensive dynamic workloads. Do not infer the downstream 18.3 to 7.7 ms result from these data: original dynamic workloads here have sample/contact amplification and hosted hardware differs. No final candidate selected until remaining cohort and group-skip qualification are reviewed. Strict lint/format qualification and minimal independent upstream diff still outstanding.
