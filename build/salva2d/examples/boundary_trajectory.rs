//! Exact-source trajectory witness. The control and candidate run the same fixture.
use salva2d::integrations::rapier::{ColliderSampling, FluidsPipeline};
use salva2d::math::Vector;
use salva2d::object::interaction_groups::{Group, InteractionGroups};
use salva2d::object::{Boundary, Fluid};
use salva2d::rapier::dynamics::RigidBodySet;
use salva2d::rapier::geometry::{ColliderBuilder, ColliderSet};
use salva2d::rapier::math::Vector as RapierVector;
use std::fs::File;
use std::io::{BufWriter, Write};

fn run(mode: &str, count: usize, n: usize, steps: usize, output: &str) {
    let mut pipe = FluidsPipeline::new(0.05, 2.0);
    let mut colliders = ColliderSet::new();
    let mut bodies = RigidBodySet::new();
    let active = InteractionGroups::new(Group::GROUP_1, Group::GROUP_1);
    let excluded = InteractionGroups::new(Group::GROUP_2, Group::GROUP_2);
    let points = (0..count)
        .map(|i| Vector::new((i % 100) as f32 * 0.1 - 4.95, (i / 100) as f32 * 0.1 + 0.25))
        .collect();
    let mut fluid = Fluid::new(points, 0.05, 1000.0, active);
    for (p, v) in fluid.positions.iter().zip(&mut fluid.velocities) {
        v.x = 0.1 * (p.y * 0.7).sin();
    }
    let handle = pipe.liquid_world.add_fluid(fluid);
    if mode == "static" {
        // Fixed global sample points, independent of collider partition; no
        // collider-order-dependent projection. Include empty and large boundaries.
        for i in 0..n {
            let center = -8.0 + (i as f32 + 0.5) * 16.0 / n as f32;
            let collider = colliders.insert(
                ColliderBuilder::cuboid(8.0 / n as f32, 0.1)
                    .translation(RapierVector::new(center, -0.1)).build());
            let points = (0..1800).filter(|&j| ((2*j+1)*n)/(2*1800) == i)
                .map(|j| Vector::new(-8.0 + (j as f32+0.5)*16.0/1800.0-center, 0.1))
                .collect();
            let b = pipe.liquid_world.add_boundary(Boundary::new(Vec::new(), active));
            assert!(pipe.coupling.register_coupling(b, collider, ColliderSampling::StaticSampling(points)).is_none());
        }
    } else {
        assert_eq!(mode, "excluded");
        // Only one interacting dynamic collider: no ambiguous ordering of
        // multiple penetration corrections. Excluded colliders overlap the floor.
        let floor = colliders.insert(ColliderBuilder::cuboid(8.0, 0.1)
            .translation(RapierVector::new(0.0, -0.1)).build());
        let b = pipe.liquid_world.add_boundary(Boundary::new(Vec::new(), active));
        assert!(pipe.coupling.register_coupling(b, floor, ColliderSampling::DynamicContactSampling).is_none());
        for i in 0..n {
            let center = -8.0 + (i as f32+0.5)*16.0/n as f32;
            let c = colliders.insert(ColliderBuilder::cuboid(8.0/n as f32, 0.1)
                .translation(RapierVector::new(center, -0.1)).build());
            let b = pipe.liquid_world.add_boundary(Boundary::new(Vec::new(), excluded));
            assert!(pipe.coupling.register_coupling(b, c, ColliderSampling::DynamicContactSampling).is_none());
        }
    }
    let mut out = BufWriter::new(File::create(output).unwrap());
    let mut max_escaped = 0;
    for _ in 0..steps {
        pipe.step(&RapierVector::new(0.0, -9.81), 1.0/240.0, &colliders, &mut bodies);
        let world = &pipe.liquid_world;
        let fluid = &world.fluids()[handle];
        assert_eq!(fluid.positions.len(), count);
        let escaped = fluid.positions.iter().filter(|p| p.y < -0.2 || p.x.abs()>8.2).count();
        max_escaped = max_escaped.max(escaped);
        let mut sample_count = 0;
        for b in world.boundaries().as_slice() {
            if b.interaction_groups == excluded {
                assert!(b.positions.is_empty() && b.volumes.is_empty() && b.velocities.is_empty());
            }
            assert!(b.volumes.iter().all(|x| x.is_finite() && *x >= 0.0));
            sample_count += b.positions.len();
        }
        if mode == "static" { assert_eq!(sample_count, 1800); }
        for value in [escaped, sample_count, world.counters.cd.ncontacts, world.counters.nsubsteps] {
            out.write_all(&(value as u64).to_le_bytes()).unwrap();
        }
        for (p, v) in fluid.positions.iter().zip(&fluid.velocities) {
            for value in [p.x,p.y,v.x,v.y] {
                assert!(value.is_finite());
                out.write_all(&value.to_le_bytes()).unwrap();
            }
        }
    }
    out.flush().unwrap();
    println!("mode={mode},particles={count},boundaries={n},steps={steps},max_escaped={max_escaped}");
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    assert_eq!(a.len(),6,"MODE PARTICLES N STEPS OUTPUT");
    let run = || run(&a[1],a[2].parse().unwrap(),a[3].parse().unwrap(),a[4].parse().unwrap(),&a[5]);
    #[cfg(feature="parallel")]
    rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap().install(run);
    #[cfg(not(feature="parallel"))]
    run();
}
