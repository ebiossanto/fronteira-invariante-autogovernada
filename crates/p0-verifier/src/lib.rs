#![forbid(unsafe_code)]
use p0_certificate::*;
use p0_domain::*;
use p0_obligation::*;
use p0_policy::VehiclePolicy;
use std::collections::HashSet;
use thiserror::Error;
#[derive(Debug, Error)]
pub enum VerificationError {
    #[error("contexto incompatível")]
    Context,
    #[error("expirado")]
    Expired,
    #[error("replay")]
    Replay,
    #[error("prova inválida")]
    Malformed,
}
#[derive(Debug)]
pub struct Uncertainty {
    pub reason: String,
}
#[derive(Debug)]
pub enum Verdict {
    Proven(ProvenAction),
    Refuted(Counterexample),
    Unknown(Uncertainty),
    Invalid(VerificationError),
}
#[derive(Debug)]
pub struct ProvenAction {
    action: Action,
    certificate_hash: Hash32,
    nonce: Nonce,
}
impl ProvenAction {
    pub fn action(&self) -> &Action {
        &self.action
    }
    pub fn certificate_hash(&self) -> Hash32 {
        self.certificate_hash
    }
    pub fn nonce(&self) -> Nonce {
        self.nonce
    }
}
pub trait CertificateVerifier {
    fn verify(
        &mut self,
        c: &Certificate,
        o: &Obligation,
        a: &Action,
        p: &VehiclePolicy,
        now: LogicalTime,
    ) -> Verdict;
}
#[derive(Default)]
pub struct P0Verifier {
    used: HashSet<Nonce>,
}
impl CertificateVerifier for P0Verifier {
    fn verify(
        &mut self,
        c: &Certificate,
        o: &Obligation,
        a: &Action,
        p: &VehiclePolicy,
        now: LogicalTime,
    ) -> Verdict {
        if c.policy_id != p.id()
            || c.model_id != o.model_id
            || c.obligation_id != o.id
            || c.state_hash != o.state_hash
            || c.action_hash != o.action_hash
        {
            return Verdict::Invalid(VerificationError::Context);
        }
        if now.0 > c.valid_until.0 {
            return Verdict::Invalid(VerificationError::Expired);
        }
        if self.used.contains(&c.nonce) {
            return Verdict::Invalid(VerificationError::Replay);
        }
        match c.proof {
            ProofArtifact::Interval {
                minimum_distance,
                successor_velocity_upper,
            } if minimum_distance >= o.required_distance
                && successor_velocity_upper <= p.max_velocity =>
            {
                self.used.insert(c.nonce);
                Verdict::Proven(ProvenAction {
                    action: a.clone(),
                    certificate_hash: canonical_hash(c),
                    nonce: c.nonce,
                })
            }
            ProofArtifact::Interval {
                minimum_distance, ..
            } => Verdict::Refuted(Counterexample {
                reason: "certificado não satisfaz a obrigação".into(),
                minimum_distance,
                required_distance: o.required_distance,
            }),
            ProofArtifact::Unsupported => Verdict::Unknown(Uncertainty {
                reason: "artefato não suportado".into(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p0_obligation::P0ObligationGenerator;

    fn policy() -> VehiclePolicy {
        VehiclePolicy::default()
    }

    fn state(velocity: f64, distance: f64) -> State {
        State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(velocity).unwrap(),
            Position::new(distance).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap()
    }

    fn proposal(distance: f64, acceleration: f64) -> Proposal {
        Proposal {
            observation: Observation::new(
                state(5.0, distance),
                ObservationBounds::new(0.1, 0.1, 0.05).unwrap(),
                LogicalTime(0),
            ),
            action: Action::new(Acceleration::new(acceleration).unwrap()),
            agent_id: [1; 32],
        }
    }

    fn obligation(p: &Proposal, pol: &VehiclePolicy) -> Obligation {
        P0ObligationGenerator { model_id: [2; 32] }.generate(p, pol)
    }

    fn valid_certificate(_p: &Proposal, o: &Obligation, pol: &VehiclePolicy) -> Certificate {
        Certificate {
            policy_id: pol.id(),
            model_id: o.model_id,
            obligation_id: o.id,
            state_hash: o.state_hash,
            action_hash: o.action_hash,
            proof: ProofArtifact::Interval {
                minimum_distance: o.required_distance + 1.0,
                successor_velocity_upper: 5.0,
            },
            issued_at: LogicalTime(0),
            valid_until: LogicalTime(1_000_000_000),
            cycle: Cycle(0),
            nonce: Nonce(1),
        }
    }

    #[test]
    fn accepts_valid_certificate() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let c = valid_certificate(&p, &o, &pol);
        let mut verifier = P0Verifier::default();
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(verdict, Verdict::Proven(_)));
    }

    #[test]
    fn rejects_replay() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let c = valid_certificate(&p, &o, &pol);
        let mut verifier = P0Verifier::default();
        let _ = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        // Segundo verify com mesmo nonce: replay.
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(
            verdict,
            Verdict::Invalid(VerificationError::Replay)
        ));
    }

    #[test]
    fn rejects_tampered_minimum_distance() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let mut c = valid_certificate(&p, &o, &pol);
        // Adultera o minimum_distance para um valor menor que o requerido.
        if let ProofArtifact::Interval {
            minimum_distance, ..
        } = &mut c.proof
        {
            *minimum_distance = o.required_distance - 1.0;
        }
        let mut verifier = P0Verifier::default();
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(verdict, Verdict::Refuted(_)));
    }

    #[test]
    fn rejects_context_confusion_wrong_state() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let mut c = valid_certificate(&p, &o, &pol);
        // Troca o state_hash (confusão de contexto).
        c.state_hash = [99u8; 32];
        let mut verifier = P0Verifier::default();
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(
            verdict,
            Verdict::Invalid(VerificationError::Context)
        ));
    }

    #[test]
    fn rejects_context_confusion_wrong_policy() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let mut c = valid_certificate(&p, &o, &pol);
        // Troca o policy_id (confusão de contexto).
        c.policy_id = [99u8; 32];
        let mut verifier = P0Verifier::default();
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(
            verdict,
            Verdict::Invalid(VerificationError::Context)
        ));
    }

    #[test]
    fn rejects_expired_certificate() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let c = valid_certificate(&p, &o, &pol);
        let mut verifier = P0Verifier::default();
        // agora > valid_until
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(2_000_000_000));
        assert!(matches!(
            verdict,
            Verdict::Invalid(VerificationError::Expired)
        ));
    }

    #[test]
    fn rejects_action_with_excessive_acceleration() {
        let pol = policy();
        let p = proposal(30.0, 1.0);
        let o = obligation(&p, &pol);
        let mut c = valid_certificate(&p, &o, &pol);
        // Adultera successor_velocity_upper para acima do limite.
        if let ProofArtifact::Interval {
            successor_velocity_upper,
            ..
        } = &mut c.proof
        {
            *successor_velocity_upper = pol.max_velocity + 1.0;
        }
        let mut verifier = P0Verifier::default();
        let verdict = verifier.verify(&c, &o, &p.action, &pol, LogicalTime(0));
        assert!(matches!(verdict, Verdict::Refuted(_)));
    }
}
