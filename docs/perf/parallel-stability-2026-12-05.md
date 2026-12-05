# Controlled four-worker stability evidence — 2026-12-05

[Run 47562492512](https://github.com/techrote/salvaformance/actions/runs/47562492512): 2/2 jobs passed. Four independently scheduled stock and four candidate runs per fixture, six fixtures per version, 96 runs total. All zero escapes and finite/population/sample invariants passed. Exact stock/candidate revisions are pinned in the workflow. Pairwise final-state RMS distances quantify run-to-run numerical spread; no arbitrary threshold was used to claim bit equality.

| Salva | Fixture | Stock-stock median RMS position | Stock-candidate median RMS position | Stock-candidate max RMS position | Stock-stock median RMS velocity | Stock-candidate median RMS velocity |
|---|---|---:|---:|---:|---:|---:|
| 0.10.0 | static-1000-4 | 2.2303e-5 | 1.6763e-5 | 3.6681e-5 | 9.2726e-4 | 6.4850e-4 |
| 0.10.0 | static-1000-2048 | 9.6419e-6 | 7.4246e-6 | 1.3368e-5 | 3.7131e-4 | 2.3543e-4 |
| 0.10.0 | static-7000-16 | 2.8420e-7 | 2.6501e-7 | 3.6148e-7 | 1.8726e-5 | 1.6498e-5 |
| 0.10.0 | static-7000-2048 | 3.1006e-7 | 2.6961e-7 | 3.8823e-7 | 1.6897e-5 | 1.5546e-5 |
| 0.10.0 | excluded-1000-2048 | 3.4128e-5 | 2.4028e-5 | 3.4796e-5 | 5.9275e-4 | 4.7195e-4 |
| 0.10.0 | excluded-7000-2048 | 2.4155e-7 | 2.4197e-7 | 3.5151e-7 | 3.0252e-5 | 2.9230e-5 |
| 0.11.0 | static-1000-4 | 1.6534e-5 | 1.8585e-5 | 4.0525e-5 | 5.9127e-4 | 7.9727e-4 |
| 0.11.0 | static-1000-2048 | 1.7541e-5 | 1.3997e-5 | 3.3284e-5 | 7.0427e-4 | 5.9113e-4 |
| 0.11.0 | static-7000-16 | 2.4725e-7 | 2.6853e-7 | 3.7272e-7 | 1.5379e-5 | 1.6788e-5 |
| 0.11.0 | static-7000-2048 | 3.0366e-7 | 2.9443e-7 | 3.8655e-7 | 2.0266e-5 | 1.9152e-5 |
| 0.11.0 | excluded-1000-2048 | 2.0689e-5 | 2.3604e-5 | 4.5057e-5 | 4.4026e-4 | 4.7845e-4 |
| 0.11.0 | excluded-7000-2048 | 2.6564e-7 | 2.5480e-7 | 4.7405e-7 | 3.6244e-5 | 3.0839e-5 |

Largest cross-run position RMS across all fixtures approximately 4.51e-5 simulation units, particle radius 0.05. Across the controlled cases, candidate-stock differences are on the same order as stock-stock variability; this is not a proof of arbitrary multi-worker trajectory equivalence. The original dense 200-step basin still leaks in both variants and its multi-worker escape variability remains a separate open investigation. Prior 24 single-worker witnesses remain bit-identical (25.92M scalar comparisons).
