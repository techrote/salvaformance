use crate::geometry::{Contact, ParticlesContacts};
use crate::kernel::Kernel;
use crate::math::Real;
use crate::object::{Boundary, Fluid};
use num::Zero;
use std::sync::RwLock;

#[cfg(feature = "parallel")]
use rayon::prelude::*;

pub fn update_fluid_contacts<KernelDensity: Kernel, KernelGradient: Kernel>(
    kernel_radius: Real,
    fluid_fluid_contacts: &mut [ParticlesContacts],
    fluid_boundary_contacts: &mut [ParticlesContacts],
    fluids: &[Fluid],
    boundaries: &[Boundary],
) {
    for contacts in fluid_fluid_contacts.iter_mut() {
        par_iter_mut!(contacts.contacts_mut()).for_each(|contacts| {
            for c in contacts.get_mut().unwrap() {
                let fluid1 = &fluids[c.i_model];
                let fluid2 = &fluids[c.j_model];
                let pi = fluid1.positions[c.i];
                let pj = fluid2.positions[c.j];

                c.weight = KernelDensity::points_apply(&pi, &pj, kernel_radius);
                c.gradient = KernelGradient::points_apply_diff1(&pi, &pj, kernel_radius);
            }
        })
    }

    for contacts in fluid_boundary_contacts.iter_mut() {
        par_iter_mut!(contacts.contacts_mut()).for_each(|contacts| {
            for c in contacts.get_mut().unwrap() {
                let fluid1 = &fluids[c.i_model];
                let bound2 = &boundaries[c.j_model];

                let pi = fluid1.positions[c.i];
                let pj = bound2.positions[c.j];

                c.weight = KernelDensity::points_apply(&pi, &pj, kernel_radius);
                c.gradient = KernelGradient::points_apply_diff1(&pi, &pj, kernel_radius);
            }
        })
    }
}

pub fn update_boundary_contacts<KernelDensity: Kernel, KernelGradient: Kernel>(
    kernel_radius: Real,
    boundary_boundary_contacts: &mut [ParticlesContacts],
    boundaries: &[Boundary],
) {
    debug_assert_eq!(boundary_boundary_contacts.len(), boundaries.len());
    let update = |contacts: &mut RwLock<Vec<Contact>>| {
        for c in contacts.get_mut().unwrap() {
            let bound1 = &boundaries[c.i_model];
            let bound2 = &boundaries[c.j_model];
            let pi = bound1.positions[c.i];
            let pj = bound2.positions[c.j];
            c.weight = KernelDensity::points_apply(&pi, &pj, kernel_radius);
            c.gradient = KernelGradient::points_apply_diff1(&pi, &pj, kernel_radius);
        }
    };
    #[cfg(feature = "parallel")]
    boundary_boundary_contacts
        .par_iter_mut()
        .zip(boundaries.par_iter())
        .filter(|(_, boundary)| !boundary.positions.is_empty())
        .flat_map(|(contacts, _)| contacts.contacts_mut().par_iter_mut())
        .for_each(update);

    #[cfg(not(feature = "parallel"))]
    boundary_boundary_contacts
        .iter_mut()
        .zip(boundaries)
        .filter(|(_, boundary)| !boundary.positions.is_empty())
        .flat_map(|(contacts, _)| contacts.contacts_mut())
        .for_each(update);
}

pub fn compute_boundary_volumes(
    boundary_boundary_contacts: &[ParticlesContacts],
    boundaries: &mut [Boundary],
) {
    debug_assert_eq!(boundary_boundary_contacts.len(), boundaries.len());
    let update = |(contacts, i, volume): (&ParticlesContacts, usize, &mut Real)| {
        let mut denominator = na::zero::<Real>();
        for c in contacts.particle_contacts(i).read().unwrap().iter() {
            denominator += c.weight;
        }
        if denominator.is_zero() {
            *volume = na::zero();
        } else {
            *volume = na::one::<Real>() / denominator;
        }
    };
    #[cfg(feature = "parallel")]
    boundaries
        .par_iter_mut()
        .zip(boundary_boundary_contacts.par_iter())
        .filter(|(boundary, _)| !boundary.positions.is_empty())
        .flat_map(|(boundary, contacts)| {
            boundary
                .volumes
                .par_iter_mut()
                .enumerate()
                .map(move |(i, volume)| (contacts, i, volume))
        })
        .for_each(update);

    #[cfg(not(feature = "parallel"))]
    boundaries
        .iter_mut()
        .zip(boundary_boundary_contacts)
        .filter(|(boundary, _)| !boundary.positions.is_empty())
        .flat_map(|(boundary, contacts)| {
            boundary
                .volumes
                .iter_mut()
                .enumerate()
                .map(move |(i, volume)| (contacts, i, volume))
        })
        .for_each(update);
}

#[cfg(test)]
pub(crate) mod boundary_dispatch_tests {
    use crate::counters::Counters;
    use crate::geometry::{
        insert_boundaries_to_grid, insert_fluids_to_grid, ContactManager, HGrid,
    };
    use crate::kernel::{CubicSplineKernel, Kernel};
    use crate::math::{Real, Vector};
    use crate::object::interaction_groups::InteractionGroups;
    use crate::object::{Boundary, Fluid};
    use crate::solver::PressureSolver;
    use num::Zero;

    // Independent serial oracle, using each stored contact's existing order.
    // Include empty, tiny, threshold-adjacent and large boundaries.
    pub(crate) fn verify<S: PressureSolver>(
        solver: &mut S,
        get_densities: impl for<'a> Fn(&'a S) -> &'a [Vec<Real>],
    ) {
        let radius = na::convert::<_, Real>(0.05);
        let h = na::convert::<_, Real>(0.2);
        let groups = InteractionGroups::all();
        let point = |x: f64, y: f64| {
            let mut p = Vector::zeros();
            p.x = na::convert::<_, Real>(x);
            p.y = na::convert::<_, Real>(y);
            p
        };
        let mut boundaries: Vec<_> = [0, 1, 3, 127, 128, 129, 512]
            .into_iter()
            .enumerate()
            .map(|(b, n)| {
                let points = (0..n)
                    .map(|i| point(i as f64 * 0.10, b as f64 * 0.15))
                    .collect();
                Boundary::new(points, groups)
            })
            .collect();
        let fluids = vec![Fluid::new(
            (0..16).map(|i| point(i as f64 * 0.10, 0.24)).collect(),
            radius,
            na::convert::<_, Real>(1000.0),
            groups,
        )];
        let mut grid = HGrid::new(h);
        insert_fluids_to_grid(&fluids, &mut grid);
        insert_boundaries_to_grid(&boundaries, &mut grid);
        let mut manager = ContactManager::new();
        manager.update_contacts(&mut Counters::new(), h, &fluids, &boundaries, &grid);
        solver.init_with_fluids(&fluids);
        solver.init_with_boundaries(&boundaries);
        solver.evaluate_kernels(h, &mut manager, &fluids, &boundaries);

        let expected_volumes: Vec<Vec<Real>> = manager
            .boundary_boundary_contacts
            .iter()
            .map(|contacts| {
                contacts
                    .contacts()
                    .iter()
                    .map(|lock| {
                        let mut sum = na::zero::<Real>();
                        for c in lock.read().unwrap().iter() {
                            let a = boundaries[c.i_model].positions[c.i];
                            let b = boundaries[c.j_model].positions[c.j];
                            let w = CubicSplineKernel::points_apply(&a, &b, h);
                            let g = CubicSplineKernel::points_apply_diff1(&a, &b, h);
                            assert_eq!(c.weight, w);
                            assert_eq!(c.gradient, g);
                            sum += w;
                        }
                        if sum.is_zero() {
                            na::zero()
                        } else {
                            na::one::<Real>() / sum
                        }
                    })
                    .collect()
            })
            .collect();

        let expected_density: Vec<Real> = (0..fluids[0].positions.len())
            .map(|i| {
                let mut density = na::zero::<Real>();
                for c in manager.fluid_fluid_contacts[0]
                    .particle_contacts(i)
                    .read()
                    .unwrap()
                    .iter()
                {
                    density += fluids[c.j_model].particle_mass(c.j) * c.weight;
                }
                for c in manager.fluid_boundary_contacts[0]
                    .particle_contacts(i)
                    .read()
                    .unwrap()
                    .iter()
                {
                    density +=
                        expected_volumes[c.j_model][c.j] * fluids[c.i_model].density0 * c.weight;
                }
                density
            })
            .collect();

        solver.compute_densities(&manager, &fluids, &mut boundaries);
        for (boundary, expected) in boundaries.iter().zip(expected_volumes) {
            assert_eq!(boundary.volumes, expected);
        }
        assert_eq!(get_densities(solver)[0], expected_density);
    }
}
