#![forbid(unsafe_code)]
use p0_agent::Agent;
use p0_decision::decide;
use p0_domain::*;
use p0_gateway::EffectGateway;
use p0_ledger::Ledger;
use p0_runtime::metrics::RuntimeMetrics;
use p0_obligation::*;
use p0_observer::Observer;
use p0_policy::*;
use p0_recovery::*;
use p0_simulator::EffectReceipt;
use p0_synthesizer::*;
use p0_verifier::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimePhase {
    Observe,
    Propose,
    BuildObligation,
    Synthesize,
    Verify,
    Decide,
    Execute,
    Audit,
    CheckInvariant,
    Fault,
}
#[derive(Debug)]
pub struct CycleReport {
    pub phases: Vec<RuntimePhase>,
    pub receipt: EffectReceipt,
    pub invariant_holds: bool,
    pub used_recovery: bool,
}
pub struct Runtime<A, O, S, V, R, G, L> {
    pub agent: A,
    pub observer: O,
    pub synthesizer: S,
    pub verifier: V,
    pub recovery: R,
    pub gateway: G,
    pub ledger: L,
    pub policy: VehiclePolicy,
    pub generator: P0ObligationGenerator,
    pub agent_id: Hash32,
    pub metrics: RuntimeMetrics<A, O, S, V, R, G, L>,
}
impl<A, O, S, V, R, G, L> Runtime<A, O, S, V, R, G, L>
where
    A: Agent,
    O: Observer,
    S: Synthesizer,
    V: CertificateVerifier,
    R: RecoveryController,
    G: EffectGateway,
    L: Ledger,
{
    pub fn new(
        agent: A,
        observer: O,
        synthesizer: S,
        verifier: V,
        recovery: R,
        gateway: G,
        ledger: L,
        policy: VehiclePolicy,
        generator: P0ObligationGenerator,
        agent_id: Hash32,
    ) -> Self {
        Self {
            agent,
            observer,
            synthesizer,
            verifier,
            recovery,
            gateway,
            ledger,
            policy,
            generator,
            agent_id,
            metrics: RuntimeMetrics::new(128),
        }
    }

    pub fn run_cycle(&mut self) -> Result<CycleReport, String> {
        let start = Instant::now();
        // A política é a base de toda autorização: um ciclo nunca avança com
        // parâmetros inconsistentes (validação falha fechada, não improvisa).
        self.policy
            .validate()
            .map_err(|e| format!("política inválida: {e}"))?;
        let mut phases = vec![];
        self.metrics.start_cycle();
        let now = self.gateway.state().time();
        phases.push(RuntimePhase::Observe);
        let observation = self.observer.observe(self.gateway.state());
        self.metrics.record_phase("observe".into(), start.elapsed());
        self.metrics.increment_total_proposals();
        self.ledger.append("observation".into(), now);
        phases.push(RuntimePhase::Propose);
        let action = self.agent.propose(&observation);
        let timing_propose = start.elapsed();
        self.metrics.record_phase("propose".into(), timing_propose);
        let proposal = Proposal {
            observation: observation.clone(),
            action: action.clone(),
            agent_id: self.agent_id,
        };
        self.ledger.append("proposal".into(), now);
        phases.push(RuntimePhase::BuildObligation);
        let obligation = self.generator.generate(&proposal, &self.policy);
        self.ledger.append("obligation".into(), now);
        phases.push(RuntimePhase::Synthesize);
        let synthesis_start = Instant::now();
        let synthesis = self
            .synthesizer
            .synthesize(&proposal, &obligation, &self.policy, now);
        self.metrics
            .set_synthesis_result(&format!("{:?}", synthesis));
        let synthesis_dur = synthesis_start.elapsed();
        self.metrics.record_phase("synthesize".into(), synthesis_dur);
        phases.push(RuntimePhase::Verify);
        let verdict = match synthesis {
            SynthesisResult::Candidate(c) => {
                self.verifier
                    .verify(&c, &obligation, &action, &self.policy, now)
            }
            SynthesisResult::Counterexample(c) => Verdict::Refuted(c),
            SynthesisResult::NoResult(x) => Verdict::Unknown(Uncertainty { reason: x }),
            SynthesisResult::Failure(x) => Verdict::Unknown(Uncertainty { reason: x }),
            SynthesisResult::Unknown { reason } => Verdict::Unknown(Uncertainty { reason }),
        };
        self.metrics.set_invariant_holds(!matches!(&verdict, Verdict::Refuted(_)));
        let used_recovery = !matches!(&verdict, Verdict::Proven(_));
        self.metrics.set_used_recovery(used_recovery);
        phases.push(RuntimePhase::Decide);
        let decision = decide(verdict, &observation, &self.policy, &self.recovery);
        self.ledger.append(
            if used_recovery { "recover" } else { "execute" }.into(),
            now,
        );
        phases.push(RuntimePhase::Execute);
        let expires = LogicalTime(now.0 + self.policy.proof_budget_ns);
        let receipt = self
            .gateway
            .execute(decision, now, expires)
            .map_err(str::to_string)?;
        self.metrics.set_deadline(expires.0, false); // deadline measured inside gateway
        phases.push(RuntimePhase::Audit);
        self.ledger.append("receipt".into(), receipt.after.time());
        phases.push(RuntimePhase::CheckInvariant);
        let invariant_holds = self.policy.invariant(&receipt.after);
        self.metrics.set_invariant_holds(invariant_holds);
        if !invariant_holds {
            phases.push(RuntimePhase::Fault);
            self.ledger
                .append("invariant_violation".into(), receipt.after.time());
        }
        self.metrics.end_cycle();
        let report = CycleReport {
            phases: self.metrics.cycle_metrics.phases.clone(),
            receipt,
            invariant_holds,
            used_recovery,
        };
        // Aggregate after cycle for trend tracking
        let _agg = self.metrics.into_aggregated();
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p0_agent::ConstantAgent;
    use p0_certificate::Counterexample;
    use p0_gateway::P0Gateway;
    use p0_ledger::MemoryLedger;
    use p0_observer::BoundedObserver;
    use p0_simulator::Simulator;
    use p0_synthesizer::{IntervalSynthesizer, SynthesisResult, Synthesizer};
    use p0_verifier::P0Verifier;

    fn state(velocity: f64, obstacle_position: f64) -> State {
        State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(velocity).unwrap(),
            Position::new(obstacle_position).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap()
    }

    fn observer() -> BoundedObserver {
        BoundedObserver::new(ObservationBounds::new(0.1, 0.1, 0.05).unwrap())
    }

    fn runtime(
        initial: State,
        acceleration: f64,
    ) -> Runtime<
        ConstantAgent,
        BoundedObserver,
        IntervalSynthesizer,
        P0Verifier,
        BrakeController,
        P0Gateway,
        MemoryLedger,
    > {
        let policy = VehiclePolicy::default();
        Runtime {
            agent: ConstantAgent {
                acceleration: Acceleration::new(acceleration).unwrap(),
            },
            observer: observer(),
            synthesizer: IntervalSynthesizer::default(),
            verifier: P0Verifier::default(),
            recovery: BrakeController,
            gateway: P0Gateway::new(Simulator::new(initial, policy.cycle_time_s)),
            ledger: MemoryLedger::default(),
            policy,
            generator: P0ObligationGenerator { model_id: [2; 32] },
            agent_id: [1; 32],
        }
    }

    #[test]
    fn safe_proposal_preserves_invariant_without_recovery() {
        let mut runtime = runtime(state(5.0, 30.0), 1.0);
        let report = runtime.run_cycle().unwrap();
        assert!(report.invariant_holds);
        assert!(!report.used_recovery);
        assert!(runtime.policy.invariant(runtime.gateway.state()));
    }

    #[test]
    fn unsafe_proposal_activates_recovery_and_preserves_invariant() {
        let initial_velocity = 5.0;
        let mut runtime = runtime(state(initial_velocity, 5.0), 3.0);
        let report = runtime.run_cycle().unwrap();
        assert!(report.used_recovery);
        assert!(report.invariant_holds);
        assert!(report.receipt.after.vehicle_velocity().get() < initial_velocity);
        assert!(report.receipt.minimum_distance >= runtime.policy.minimum_separation);
    }

    #[test]
    fn invariant_is_preserved_across_multiple_certified_cycles() {
        let mut runtime = runtime(state(2.0, 50.0), 0.0);
        for _ in 0..20 {
            let report = runtime.run_cycle().unwrap();
            assert!(report.invariant_holds);
            assert!(runtime.policy.invariant(runtime.gateway.state()));
        }
        assert_eq!(runtime.gateway.state().cycle(), Cycle(20));
    }

    #[test]
    fn repeated_recovery_never_increases_velocity() {
        let mut runtime = runtime(state(6.0, 6.0), 3.0);
        let mut previous_velocity = runtime.gateway.state().vehicle_velocity().get();
        for _ in 0..5 {
            let report = runtime.run_cycle().unwrap();
            let current_velocity = report.receipt.after.vehicle_velocity().get();
            assert!(report.used_recovery);
            assert!(current_velocity <= previous_velocity);
            assert!(report.invariant_holds);
            previous_velocity = current_velocity;
        }
    }

    struct NoResultSynthesizer;

    impl Synthesizer for NoResultSynthesizer {
        fn synthesize(
            &mut self,
            _proposal: &Proposal,
            _obligation: &Obligation,
            _policy: &VehiclePolicy,
            _now: LogicalTime,
        ) -> SynthesisResult {
            SynthesisResult::NoResult("orçamento esgotado".into())
        }
    }

    #[test]
    fn unknown_synthesis_result_fails_closed_to_recovery() {
        let policy = VehiclePolicy::default();
        let initial_velocity = 5.0;
        let initial = state(initial_velocity, 30.0);
        let mut runtime = Runtime {
            agent: ConstantAgent {
                acceleration: Acceleration::new(1.0).unwrap(),
            },
            observer: observer(),
            synthesizer: NoResultSynthesizer,
            verifier: P0Verifier::default(),
            recovery: BrakeController,
            gateway: P0Gateway::new(Simulator::new(initial, policy.cycle_time_s)),
            ledger: MemoryLedger::default(),
            policy,
            generator: P0ObligationGenerator { model_id: [2; 32] },
            agent_id: [1; 32],
        };
        let report = runtime.run_cycle().unwrap();
        assert!(report.used_recovery);
        assert!(report.invariant_holds);
        assert!(report.receipt.after.vehicle_velocity().get() < initial_velocity);
    }

    #[test]
    fn invalid_policy_is_rejected_at_cycle_start() {
        let mut runtime = runtime(state(5.0, 30.0), 1.0);
        runtime.policy.min_guaranteed_braking = 0.0;
        let err = runtime.run_cycle().unwrap_err();
        assert!(err.contains("política inválida"));
    }

    struct CounterexampleSynthesizer;

    impl Synthesizer for CounterexampleSynthesizer {
        fn synthesize(
            &mut self,
            _proposal: &Proposal,
            obligation: &Obligation,
            _policy: &VehiclePolicy,
            _now: LogicalTime,
        ) -> SynthesisResult {
            SynthesisResult::Counterexample(Counterexample {
                reason: "contraexemplo de teste".into(),
                minimum_distance: 0.0,
                required_distance: obligation.required_distance,
            })
        }
    }

    #[test]
    fn counterexample_always_selects_recovery() {
        let policy = VehiclePolicy::default();
        let mut runtime = Runtime {
            agent: ConstantAgent {
                acceleration: Acceleration::new(1.0).unwrap(),
            },
            observer: observer(),
            synthesizer: CounterexampleSynthesizer,
            verifier: P0Verifier::default(),
            recovery: BrakeController,
            gateway: P0Gateway::new(Simulator::new(state(5.0, 30.0), policy.cycle_time_s)),
            ledger: MemoryLedger::default(),
            policy,
            generator: P0ObligationGenerator { model_id: [2; 32] },
            agent_id: [1; 32],
        };
        let report = runtime.run_cycle().unwrap();
        assert!(report.used_recovery);
        assert!(report.invariant_holds);
    }
}
