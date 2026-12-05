# Pixelmod experimental behaviour laboratory

Disposition: experimental only, separate from general performance fixes. Base clean combined performance candidate 14feb836d4a2b7bf2e9a471159c01f7dc662b3df. No experimental physical behaviour has been implemented or qualified by this commit.

| Candidate style | Intended experiment | Prior downstream observation, not reproduced here |
|---|---|---|
| Tiny particles / thin walls | Opt-in tunnelling or "macroquantum" artistic effect; distinguish intentional passage from accidental leaks | Radius 1–2 clip-through |
| Huge particles | Organic globules, join/split and cohesive droplets | Radius 12–20 |
| Wave breaking | Preserve emergence rather than force a scripted breaker | Radius 2, four substeps |
| Short kernel reach | Explicit per-space creation-time smoothing choice, benchmark cost and appearance | 1.5–1.75 vs 2.0, about 20% cheaper, grainier |

## Separation and evidence
- Do not upstream intentional behaviour changes; keep upstream-bound perf branches independent.
- Start with stock settings as control; one toggle at a time, record radius, smoothing, time step, particle count, geometry, machine, worker count, native step timing and escapes. Separate intentional escape metrics from qualification errors.
- Record clips or screenshots only after actual rendered experiments; no fabricated visual evidence.
- Define toggles with default off (or existing behaviour unchanged), explicit scope, documented incompatibilities and reproducible scene. Do not claim runtime per-fluid radius support where Salva currently uses one radius per world.
- Preserve the previously qualified production runtime pin until owner approval.

See issue #11 for research scope. The branch is an experimental home and test plan, not a shipped feature set.
