#![forbid(unsafe_code)]
use p0_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VehiclePolicy {
    pub max_velocity: f64,
    pub max_acceleration: f64,
    pub max_braking: f64,
    pub min_guaranteed_braking: f64,
    pub reaction_time_s: f64,
    pub cycle_time_s: f64,
    pub minimum_separation: f64,
    pub discretization_margin: f64,
    pub proof_budget_ns: u64,
}
impl VehiclePolicy {
    pub fn id(&self) -> Hash32 {
        canonical_hash(self)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.min_guaranteed_braking <= 0.0 {
            return Err("frenagem mínima inválida");
        }
        if self.cycle_time_s <= 0.0 {
            return Err("ciclo inválido");
        }
        Ok(())
    }
    pub fn safe_distance(&self, o: &Observation) -> f64 {
        let s = &o.estimated_state;
        let rel = (s.vehicle_velocity.get() - s.obstacle_velocity.get()).max(0.0)
            + 2.0 * o.uncertainty.velocity_error;
        rel * self.reaction_time_s
            + rel * rel / (2.0 * self.min_guaranteed_braking)
            + self.minimum_separation
            + self.discretization_margin
            + 2.0 * o.uncertainty.position_error
    }
    pub fn invariant(&self, s: &State) -> bool {
        let d = s.obstacle_position.get() - s.vehicle_position.get();
        s.vehicle_velocity.get() >= 0.0
            && s.vehicle_velocity.get() <= self.max_velocity
            && d >= self.minimum_separation
    }
    pub fn action_in_bounds(&self, a: &Action) -> bool {
        let x = a.acceleration().get();
        x >= -self.max_braking && x <= self.max_acceleration
    }
}
impl Default for VehiclePolicy {
    fn default() -> Self {
        Self {
            max_velocity: 30.0,
            max_acceleration: 3.0,
            max_braking: 8.0,
            min_guaranteed_braking: 6.0,
            reaction_time_s: 0.25,
            cycle_time_s: 0.05,
            minimum_separation: 2.0,
            discretization_margin: 0.5,
            proof_budget_ns: 5_000_000,
        }
    }
}
