use crate::counters::Timer;
use std::fmt::{Display, Formatter, Result};

/// Performance counters related to each stage of the time step.
#[derive(Default, Clone, Copy)]
pub struct StagesCounters {
    /// Total time spent for collision detection.
    pub collision_detection_time: Timer,
    /// Total time spent computing and integrating forces, including kernels and densities.
    pub solver_time: Timer,
    /// Complete contact update and contact counting time.
    pub contact_computation_time: Timer,
    /// Total SPH kernel evaluation time.
    pub kernel_evaluation_time: Timer,
    /// Total boundary-volume and fluid-density computation time.
    pub density_computation_time: Timer,
    /// Total pressure-solver step, including advection and integration.
    pub pressure_solver_time: Timer,
    /// Time transmitting fluid forces to coupled rigid bodies.
    pub force_transmission_time: Timer,
}

impl StagesCounters {
    /// Creates new disabled counters initialized to zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enables all the timers.
    pub fn enable(&mut self) {
        self.collision_detection_time.enable();
        self.solver_time.enable();
        self.contact_computation_time.enable();
        self.kernel_evaluation_time.enable();
        self.density_computation_time.enable();
        self.pressure_solver_time.enable();
        self.force_transmission_time.enable();
    }

    /// Disables all the timers.
    pub fn disable(&mut self) {
        self.collision_detection_time.disable();
        self.solver_time.disable();
        self.contact_computation_time.disable();
        self.kernel_evaluation_time.disable();
        self.density_computation_time.disable();
        self.pressure_solver_time.disable();
        self.force_transmission_time.disable();
    }

    /// Resets all the timers to zero.
    pub fn reset(&mut self) {
        self.collision_detection_time.reset();
        self.solver_time.reset();
        self.contact_computation_time.reset();
        self.kernel_evaluation_time.reset();
        self.density_computation_time.reset();
        self.pressure_solver_time.reset();
        self.force_transmission_time.reset();
    }
}

impl Display for StagesCounters {
    fn fmt(&self, f: &mut Formatter) -> Result {
        writeln!(
            f,
            "Collision detection time: {}",
            self.collision_detection_time
        )?;
        writeln!(f, "Solver time: {}", self.solver_time)?;
        writeln!(
            f,
            "Contact computation time: {}",
            self.contact_computation_time
        )?;
        writeln!(f, "Kernel evaluation time: {}", self.kernel_evaluation_time)?;
        writeln!(
            f,
            "Density computation time: {}",
            self.density_computation_time
        )?;
        writeln!(
            f,
            "Pressure solver step time: {}",
            self.pressure_solver_time
        )?;
        writeln!(
            f,
            "Force transmission time: {}",
            self.force_transmission_time
        )?;
        Ok(())
    }
}
