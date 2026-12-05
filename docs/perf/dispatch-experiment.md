# Boundary-dispatch controlled experiment

Initial baseline revealed a confound: increasing dynamic collider count also
increases generated samples and boundary-boundary contacts substantially.
This laboratory adds a fixed 1,800-sample static workload, matching the
approximate CyberSand sample population without changing geometry as N varies.
The original static (280 samples), dynamic and excluded cases remain intact.

Compare unmodified dispatch, a per-boundary threshold, and one flattened
parallel traversal. Each candidate preserves the original per-particle
calculation and contact summation order. Use a shared engine-free benchmark,
same dependency lock, CPU, thread counts and matched repetitions. Include
N=4 (few large boundaries) and N=2048 (many tiny/empty boundaries).

Independent unit tests compute serial reference weights, gradients, volumes
and densities for both DFSPH and IISPH; exercise empty, 1, 3, 127, 128, 129
and 512 sample boundaries, with one and four Rayon workers and nonparallel
builds. Results remain pending until CI has completed.

This is a measurement branch, not an upstream PR or production candidate.
