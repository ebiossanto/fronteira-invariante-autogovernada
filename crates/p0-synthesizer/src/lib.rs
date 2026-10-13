#![forbid(unsafe_code)]
use p0_certificate::*;
use p0_domain::*;
use p0_obligation::*;
use p0_policy::VehiclePolicy;
#[derive(Debug)]
pub enum SynthesisResult {
    Candidate(Certificate),
    Counterexample(Counterexample),
    NoResult(String),
    Failure(String),
}
pub trait Synthesizer {
    fn synthesize(
        &mut self,
        p: &Proposal,
        o: &Obligation,
        policy: &VehiclePolicy,
        now: LogicalTime,
    ) -> SynthesisResult;
}
pub struct IntervalSynthesizer {
    next_nonce: u128,
}
impl Default for IntervalSynthesizer {
    fn default() -> Self {
        Self { next_nonce: 1 }
    }
}
impl IntervalSynthesizer {
    fn nonce(&mut self) -> Nonce {
        let n = Nonce(self.next_nonce);
        self.next_nonce += 1;
        n
    }
}
impl Synthesizer for IntervalSynthesizer {
    fn synthesize(
        &mut self,
        p: &Proposal,
        o: &Obligation,
        policy: &VehiclePolicy,
        now: LogicalTime,
    ) -> SynthesisResult {
        if !policy.action_in_bounds(&p.action) {
            return SynthesisResult::Counterexample(Counterexample {
                reason: "ação fora dos limites".into(),
                minimum_distance: f64::NEG_INFINITY,
                required_distance: o.required_distance,
            });
        }
        let s = &p.observation.estimated_state;
        let dt = o.cycle_time_s;
        if !(dt > 0.0 && dt.is_finite()) {
            return SynthesisResult::Failure("passo temporal inválido".into());
        }
        let vehicle_x_upper = s.vehicle_position.get() + p.observation.uncertainty.position_error;
        let obstacle_x_lower = s.obstacle_position.get() - p.observation.uncertainty.position_error;
        let vehicle_v_upper =
            (s.vehicle_velocity.get() + p.observation.uncertainty.velocity_error).max(0.0);
        let obstacle_v_lower = s.obstacle_velocity.get() - p.observation.uncertainty.velocity_error;
        let a_upper = p.action.acceleration().get() + o.acceleration_error;
        let vehicle_end_upper =
            vehicle_x_upper + vehicle_v_upper * dt + 0.5 * a_upper.max(0.0) * dt * dt;
        let obstacle_end_lower = obstacle_x_lower + obstacle_v_lower * dt;
        let d0 = obstacle_x_lower - vehicle_x_upper;
        let d1 = obstacle_end_lower - vehicle_end_upper;
        let minimum_distance = d0.min(d1);
        let successor_velocity_upper = (vehicle_v_upper + a_upper * dt).max(0.0);
        if !minimum_distance.is_finite() {
            return SynthesisResult::NoResult("intervalo não finito".into());
        }
        if minimum_distance + 1e-12 < o.required_distance {
            return SynthesisResult::Counterexample(Counterexample {
                reason: "a evolução intervalar viola a distância requerida".into(),
                minimum_distance,
                required_distance: o.required_distance,
            });
        }
        let c = Certificate {
            policy_id: o.policy_id,
            model_id: o.model_id,
            obligation_id: o.id,
            state_hash: o.state_hash,
            action_hash: o.action_hash,
            proof: ProofArtifact::Interval {
                minimum_distance,
                successor_velocity_upper,
            },
            issued_at: now,
            valid_until: LogicalTime(now.0 + policy.proof_budget_ns),
            cycle: s.cycle,
            nonce: self.nonce(),
        };
        SynthesisResult::Candidate(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(distance: f64) -> (Proposal, Obligation, VehiclePolicy) {
        let policy = VehiclePolicy::default();
        let s = State {
            vehicle_position: Position::new(0.0).unwrap(),
            vehicle_velocity: Velocity::new(5.0).unwrap(),
            obstacle_position: Position::new(distance).unwrap(),
            obstacle_velocity: Velocity::new(0.0).unwrap(),
            time: LogicalTime(0),
            cycle: Cycle(0),
            mode: Mode::Advanced,
        };
        let p = Proposal {
            observation: Observation {
                estimated_state: s,
                uncertainty: ObservationBounds {
                    position_error: 0.1,
                    velocity_error: 0.1,
                    actuation_error: 0.05,
                },
                observed_at: LogicalTime(0),
            },
            action: Action::new(Acceleration::new(1.0).unwrap()),
            agent_id: [1; 32],
        };
        let o = P0ObligationGenerator { model_id: [2; 32] }.generate(&p, &policy);
        (p, o, policy)
    }
    #[test]
    fn proves_safe() {
        let (p, o, policy) = fixture(30.0);
        assert!(matches!(
            IntervalSynthesizer::default().synthesize(&p, &o, &policy, LogicalTime(0)),
            SynthesisResult::Candidate(_)
        ))
    }
    #[test]
    fn refutes_unsafe() {
        let (p, o, policy) = fixture(3.0);
        assert!(matches!(
            IntervalSynthesizer::default().synthesize(&p, &o, &policy, LogicalTime(0)),
            SynthesisResult::Counterexample(_)
        ))
    }
}
