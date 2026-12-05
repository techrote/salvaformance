use crate::counters::Timer;
use std::fmt::{Display, Formatter, Result};

/// Performance counters related to the built-in pressure solvers.
#[derive(Default, Clone, Copy)]
pub struct SolverCounters {
    /// Time spent predicting advection from gravity and non-pressure forces.
    pub non_pressure_resolution_time: Timer,
    /// Time spent resolving pressure constraints.
    pub pressure_resolution_time: Timer,
    /// Time spent resolving divergence constraints (DFSPH only).
    pub divergence_resolution_time: Timer,
    /// Time evaluating fluid-fluid and fluid-boundary kernels.
    pub fluid_kernel_time: Timer,
    /// Time evaluating boundary-boundary kernels.
    pub boundary_kernel_time: Timer,
    /// Time computing boundary particle volumes.
    pub boundary_volume_time: Timer,
    /// Time computing fluid particle densities.
    pub fluid_density_time: Timer,
}

impl SolverCounters {
    /// Creates new disabled counters initialized to zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enables all the timers.
    pub fn enable(&mut self) {
        self.non_pressure_resolution_time.enable();
        self.pressure_resolution_time.enable();
        self.divergence_resolution_time.enable();
        self.fluid_kernel_time.enable();
        self.boundary_kernel_time.enable();
        self.boundary_volume_time.enable();
        self.fluid_density_time.enable();
    }

    /// Disables all the timers.
    pub fn disable(&mut self) {
        self.non_pressure_resolution_time.disable();
        self.pressure_resolution_time.disable();
        self.divergence_resolution_time.disable();
        self.fluid_kernel_time.disable();
        self.boundary_kernel_time.disable();
        self.boundary_volume_time.disable();
        self.fluid_density_time.disable();
    }

    /// Resets all the timers to zero.
    pub fn reset(&mut self) {
        self.non_pressure_resolution_time.reset();
        self.pressure_resolution_time.reset();
        self.divergence_resolution_time.reset();
        self.fluid_kernel_time.reset();
        self.boundary_kernel_time.reset();
        self.boundary_volume_time.reset();
        self.fluid_density_time.reset();
    }
}

impl Display for SolverCounters {
    fn fmt(&self, f: &mut Formatter) -> Result {
        writeln!(
            f,
            "Non-pressure resolution time: {}",
            self.non_pressure_resolution_time
        )?;
        writeln!(
            f,
            "Pressure resolution time: {}",
            self.pressure_resolution_time
        )?;
        writeln!(
            f,
            "Divergence resolution time: {}",
            self.divergence_resolution_time
        )?;
        writeln!(f, "Fluid kernel time: {}", self.fluid_kernel_time)?;
        writeln!(f, "Boundary kernel time: {}", self.boundary_kernel_time)?;
        writeln!(f, "Boundary volume time: {}", self.boundary_volume_time)?;
        writeln!(f, "Fluid density time: {}", self.fluid_density_time)?;
        Ok(())
    }
}
