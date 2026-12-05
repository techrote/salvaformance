# Boundary count performance laboratory (#10)

Baseline simulation source: `34eda88e559248f21e4dbbb5894a7df997d16fb3` (Salva 0.11.0).
This commit introduces measurement infrastructure only. It does not change
the solver, coupling, contact calculations or timers.

## Run

```sh
cargo run -p salva2d --release --features rapier,parallel --example boundary_count -- 1024 1000 dynamic 4 60 200
cargo run -p salva2d --release --features rapier --example boundary_count -- 1024 1000 dynamic 1 60 200
```

Arguments: tile count, particle count (up to 7000), sampling mode
(dynamic/static/excluded), Rayon pool threads (or default), warmup steps,
measured steps. The serial binary requires thread count 1. Use a fresh
process for each repetition. CSV schema:

```
mode,particles,tiles,boundaries,threads,parallel,warmup,steps,mean_ms,p95_ms,mean_samples,min_samples,max_samples,mean_contacts,mean_empty_boundaries,mean_substeps,max_escaped_particles
```

The 12-by-8 basin's geometry is fixed; N/2 floor segments and N/4 per wall.
The static case has 280 fixed inward-facing surface samples, assigned to
exactly one segment. Dynamic sampling can legitimately create different
sample counts at segment seams: compare measured sample/contact counts,
not just nominal geometry. The excluded case adds N group-2 colliders
on top of a four-collider active basin; both membership and filter are
disjoint from the fluid (Salva currently uses OR semantics). All excluded
dynamic boundaries must remain sample-free. Escaped particles are reported
rather than hidden. Samples, contacts and volumes are inspected outside
the timed region. Contacts are the last substep's counter, not accumulated.

The workload uses 0.05 radius, smoothing factor 2, 120 Hz, DFSPH,
gravity 9.81, and a small horizontal shear to induce sloshing.
Static sampling is a comparison workload, not an equivalence oracle
for dynamic sampling. Record the runner CPU, core count, exact toolchain,
dependency lock and source SHA. Timing evidence is **NOT RUN** until
a matching CI run supplies it. Hosted measurements are not owner-PC results.

## Baseline evidence gate

First compile and run short smoke tests. Then collect matched rows for
N=4,16,64,256,1024,2048, 1000/7000 particles, dynamic/static/excluded,
parallel 1/2/4/default and nonparallel 1. Repeat runs on the same machine;
compare changes against the same unmodified source and locked dependencies.

No upstream submission, production runtime replacement, or claim of
numerical equivalence is authorised by this benchmark alone.

## Subsequent work

1. Opt-in phase timers; compile out elapsed-time reads when disabled.
2. Compare per-boundary thresholds against batched/flattened work,
   including few-large-boundary witnesses and DFSPH/IISPH equivalence.
3. Early-out only for dynamic sampling after clearing stale samples,
   velocities, volumes, features and force state; exercise group changes,
   mixed fluids, empty fluids and moving bodies.
4. Record before/after numbers and draft separate upstream changes in #10.
