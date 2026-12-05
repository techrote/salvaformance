//! Engine-free, fixed-geometry boundary-count benchmark.
use salva2d::integrations::rapier::{ColliderSampling, FluidsPipeline};
use salva2d::math::Vector;
use salva2d::object::interaction_groups::{Group, InteractionGroups};
use salva2d::object::{Boundary, Fluid};
use salva2d::rapier::dynamics::RigidBodySet;
use salva2d::rapier::geometry::{ColliderBuilder, ColliderSet};
use salva2d::rapier::math::Vector as RapierVector;
use std::time::Instant;

const RADIUS: f32 = 0.05;
const WIDTH: f32 = 12.0;
const HEIGHT: f32 = 8.0;
const THICKNESS: f32 = 0.2;
const DT: f32 = 1.0 / 120.0;

#[derive(Clone, Copy)]
enum Sampling {
    Dynamic,
    Static,
    StaticDense,
    Excluded,
}

fn add_basin(
    pipeline: &mut FluidsPipeline,
    colliders: &mut ColliderSet,
    n: usize,
    sampling: Sampling,
    groups: InteractionGroups,
) {
    // The floor gets N/2 segments; each wall N/4. No gaps or overlapping interiors.
    for (center, length, count, horizontal, inward) in [
        (Vector::new(0.0, -THICKNESS / 2.0), WIDTH, n / 2, true, 1.0),
        (
            Vector::new(-WIDTH / 2.0 - THICKNESS / 2.0, HEIGHT / 2.0),
            HEIGHT,
            n / 4,
            false,
            1.0,
        ),
        (
            Vector::new(WIDTH / 2.0 + THICKNESS / 2.0, HEIGHT / 2.0),
            HEIGHT,
            n / 4,
            false,
            -1.0,
        ),
    ] {
        let segment = length / count as f32;
        // Sample globally at fixed spacing, then assign each sample to exactly one tile.
        // This keeps the static sample count and surface geometry independent of N.
        let sample_count = match sampling {
            Sampling::StaticDense => {
                if horizontal {
                    772
                } else {
                    514
                }
            }
            _ => (length / (2.0 * RADIUS)).round() as usize,
        };
        for i in 0..count {
            let along = -length / 2.0 + (i as f32 + 0.5) * segment;
            let offset = if horizontal {
                Vector::new(along, 0.0)
            } else {
                Vector::new(0.0, along)
            };
            let translation = center + offset;
            let half_extents = if horizontal {
                (segment / 2.0, THICKNESS / 2.0)
            } else {
                (THICKNESS / 2.0, segment / 2.0)
            };
            let collider = colliders.insert(
                ColliderBuilder::cuboid(half_extents.0, half_extents.1)
                    .translation(RapierVector::new(translation.x, translation.y))
                    .build(),
            );
            let boundary = pipeline
                .liquid_world
                .add_boundary(Boundary::new(Vec::new(), groups));
            let sampling = if matches!(sampling, Sampling::Static | Sampling::StaticDense) {
                let mut samples = Vec::new();
                for j in 0..sample_count {
                    // Integer assignment avoids rounding ambiguities at tile seams.
                    if ((2 * j + 1) * count) / (2 * sample_count) == i {
                        let p = -length / 2.0 + (j as f32 + 0.5) * length / sample_count as f32;
                        let local = p - along;
                        samples.push(if horizontal {
                            Vector::new(local, inward * THICKNESS / 2.0)
                        } else {
                            Vector::new(inward * THICKNESS / 2.0, local)
                        });
                    }
                }
                ColliderSampling::StaticSampling(samples)
            } else {
                ColliderSampling::DynamicContactSampling
            };
            assert!(pipeline
                .coupling
                .register_coupling(boundary, collider, sampling)
                .is_none());
        }
    }
}

fn run(n: usize, particles: usize, mode: Sampling, warmup: usize, steps: usize, threads: usize) {
    let mut pipeline = FluidsPipeline::new(RADIUS, 2.0);
    #[cfg(feature = "profiling")]
    pipeline.liquid_world.counters.enable();
    let mut colliders = ColliderSet::new();
    let mut bodies = RigidBodySet::new();
    let active = InteractionGroups::new(Group::GROUP_1, Group::GROUP_1);
    let excluded = InteractionGroups::new(Group::GROUP_2, Group::GROUP_2);
    let points = (0..particles)
        .map(|i| {
            Vector::new(
                (i % 100) as f32 * 2.0 * RADIUS - 4.95,
                (i / 100) as f32 * 2.0 * RADIUS + 0.25,
            )
        })
        .collect();
    let mut fluid = Fluid::new(points, RADIUS, 1000.0, active);
    for (position, velocity) in fluid.positions.iter().zip(&mut fluid.velocities) {
        velocity.x = 0.4 * (position.y * 0.7).sin();
    }
    let fluid_handle = pipeline.liquid_world.add_fluid(fluid);
    match mode {
        Sampling::Dynamic | Sampling::Static | Sampling::StaticDense => {
            add_basin(&mut pipeline, &mut colliders, n, mode, active);
        }
        Sampling::Excluded => {
            add_basin(&mut pipeline, &mut colliders, 4, Sampling::Dynamic, active);
            add_basin(&mut pipeline, &mut colliders, n, Sampling::Dynamic, excluded);
        }
    }
    let gravity = RapierVector::new(0.0, -9.81);
    let mut times = Vec::with_capacity(steps);
    let mut samples = 0usize;
    let mut contacts = 0usize;
    let mut substeps = 0usize;
    let mut empty = 0usize;
    let mut escaped = 0usize;
    let mut max_samples = 0usize;
    let mut min_samples = usize::MAX;
    #[cfg(feature = "profiling")]
    let mut phase_totals = [0.0; 13];
    for step in 0..warmup + steps {
        let start = Instant::now();
        pipeline.step(&gravity, DT, &colliders, &mut bodies);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        let world = &pipeline.liquid_world;
        let fluid = &world.fluids()[fluid_handle];
        assert_eq!(fluid.positions.len(), particles, "particle count changed");
        assert!(
            fluid
                .positions
                .iter()
                .chain(&fluid.velocities)
                .all(|p| p.iter().all(|v| v.is_finite())),
            "nonfinite fluid state"
        );
        if step < warmup {
            continue;
        }
        times.push(elapsed);
        #[cfg(feature = "profiling")]
        for (total, time) in phase_totals.iter_mut().zip([
            world.counters.cd.grid_insertion_time.time(),
            world.counters.cd.boundary_update_time.time(),
            world.counters.stages.contact_computation_time.time(),
            world.counters.solver.fluid_kernel_time.time(),
            world.counters.solver.boundary_kernel_time.time(),
            world.counters.solver.boundary_volume_time.time(),
            world.counters.solver.fluid_density_time.time(),
            world.counters.solver.non_pressure_resolution_time.time(),
            world.counters.solver.pressure_resolution_time.time(),
            world.counters.solver.divergence_resolution_time.time(),
            world.counters.stages.pressure_solver_time.time(),
            world.counters.stages.force_transmission_time.time(),
            world.counters.step_time.time(),
        ]) {
            *total += time;
        }
        let mut count = 0;
        for boundary in world.boundaries().as_slice() {
            count += boundary.positions.len();
            empty += usize::from(boundary.positions.is_empty());
            if boundary.interaction_groups == excluded {
                assert!(
                    boundary.positions.is_empty(),
                    "excluded dynamic collider generated samples"
                );
            }
            assert!(
                boundary.volumes.iter().all(|v| v.is_finite() && *v >= 0.0),
                "invalid boundary volume"
            );
        }
        if matches!(mode, Sampling::StaticDense) {
            assert_eq!(count, 1800, "static-dense workload must hold sample count constant");
        }
        min_samples = min_samples.min(count);
        max_samples = max_samples.max(count);
        samples += count;
        contacts += world.counters.cd.ncontacts;
        substeps += world.counters.nsubsteps;
        escaped = escaped.max(
            fluid
                .positions
                .iter()
                .filter(|p| p.y < -0.2 || p.x.abs() > WIDTH / 2.0 + 0.2)
                .count(),
        );
    }
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / steps as f64;
    let p95 = times[(steps * 95).div_ceil(100) - 1];
    let name = match mode {
        Sampling::Dynamic => "dynamic",
        Sampling::Static => "static",
        Sampling::StaticDense => "static_dense",
        Sampling::Excluded => "excluded",
    };
    println!("{name},{particles},{n},{},{threads},{},{warmup},{steps},{mean:.6},{p95:.6},{:.3},{min_samples},{max_samples},{:.3},{:.3},{:.3},{escaped}",
        pipeline.liquid_world.boundaries().len(),
        cfg!(feature = "parallel"),
        samples as f64 / steps as f64,
        contacts as f64 / steps as f64,
        empty as f64 / steps as f64,
        substeps as f64 / steps as f64);
    #[cfg(feature = "profiling")]
    {
        let names = [
            "grid",
            "boundary_update",
            "contacts",
            "fluid_kernels",
            "boundary_kernels",
            "boundary_volumes",
            "fluid_density",
            "nonpressure",
            "pressure",
            "divergence",
            "solver_step",
            "transmit",
            "total",
        ];
        for (phase, total) in names.iter().zip(phase_totals) {
            eprintln!(
                "phase,{name},{particles},{n},{threads},{phase},{:.6}",
                total * 1000.0 / steps as f64
            );
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        7,
        "usage: boundary_count N PARTICLES dynamic|static|static_dense|excluded THREADS|default WARMUP STEPS"
    );
    let n: usize = args[1].parse().unwrap();
    let particles: usize = args[2].parse().unwrap();
    let mode = match args[3].as_str() {
        "dynamic" => Sampling::Dynamic,
        "static" => Sampling::Static,
        "static_dense" => Sampling::StaticDense,
        "excluded" => Sampling::Excluded,
        _ => panic!("unknown sampling mode"),
    };
    let warmup: usize = args[5].parse().unwrap();
    let steps: usize = args[6].parse().unwrap();
    assert!(n >= 4 && n % 4 == 0 && particles > 0 && particles <= 7000 && steps > 0);
    #[cfg(feature = "parallel")]
    {
        let mut builder = rayon::ThreadPoolBuilder::new();
        if args[4] != "default" {
            let requested: usize = args[4].parse().unwrap();
            assert!(requested > 0);
            builder = builder.num_threads(requested);
        }
        let pool = builder.build().unwrap();
        let threads = pool.current_num_threads();
        pool.install(|| run(n, particles, mode, warmup, steps, threads));
    }
    #[cfg(not(feature = "parallel"))]
    {
        assert_eq!(args[4], "1", "nonparallel build requires one thread");
        run(n, particles, mode, warmup, steps, 1);
    }
}
