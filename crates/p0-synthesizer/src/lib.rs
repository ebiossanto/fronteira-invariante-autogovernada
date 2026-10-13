#![forbid(unsafe_code)]
//! Sintetizador de evidência: tenta provar que uma ação proposta preserva o
//! invariante, usando aritmética intervalar com arredondamento externo.
//!
//! O resultado é sempre **evidência candidata** — nunca autorização. A
//! verificação independente é feita por [`p0_verifier`].
use p0_certificate::*;
use p0_domain::*;
use p0_obligation::*;
use p0_policy::VehiclePolicy;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub enum SynthesisResult {
    Candidate(Certificate),
    Counterexample(Counterexample),
    NoResult(String),
    Failure(String),
    Unknown { reason: String },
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
        let s = p.observation.estimated_state();
        let dt = o.cycle_time_s;
        if !(dt > 0.0 && dt.is_finite()) {
            return SynthesisResult::Failure("passo temporal inválido".into());
        }
        let uncertainty = p.observation.uncertainty();

        // Intervalos conservadores para posição, velocidade e aceleração.
        // Cada intervalo cobre todos os valores admitidos pelas incertezas
        // declaradas (contratos de sensor/atuador).
        let vehicle_x = Interval::new(
            s.vehicle_position().get() - uncertainty.position_error(),
            s.vehicle_position().get() + uncertainty.position_error(),
        )
        .expect("incerteza válida");
        let obstacle_x = Interval::new(
            s.obstacle_position().get() - uncertainty.position_error(),
            s.obstacle_position().get() + uncertainty.position_error(),
        )
        .expect("incerteza válida");
        let vehicle_v = Interval::new(
            (s.vehicle_velocity().get() - uncertainty.velocity_error()).max(0.0),
            (s.vehicle_velocity().get() + uncertainty.velocity_error()).max(0.0),
        )
        .expect("incerteza válida");
        let obstacle_v = Interval::new(
            s.obstacle_velocity().get() - uncertainty.velocity_error(),
            s.obstacle_velocity().get() + uncertainty.velocity_error(),
        )
        .expect("incerteza válida");
        let a = Interval::new(
            p.action.acceleration().get() - o.acceleration_error,
            p.action.acceleration().get() + o.acceleration_error,
        )
        .expect("erro de atuação válido");
        let dt_interval = Interval::point(dt).expect("dt válido");

        // Evolução no fim do ciclo (superaproximação conservadora):
        //   vehicle_end = vehicle_x + vehicle_v * dt + 0.5 * a * dt²
        //   obstacle_end = obstacle_x + obstacle_v * dt
        let vehicle_end = vehicle_x
            .add_interval(vehicle_v.mul_interval(dt_interval))
            .add_interval(
                a.mul_interval(dt_interval.mul_interval(dt_interval))
                    .mul_scalar(0.5),
            );
        let obstacle_end = obstacle_x.add_interval(obstacle_v.mul_interval(dt_interval));

        // Distância relativa no fim do ciclo: obstacle_end - vehicle_end.
        // O limite inferior é o pior caso (distância mínima).
        let distance = obstacle_end.sub_interval(vehicle_end);
        let mut minimum_distance = distance.lower();

        // Verificação intra-ciclo: a distância mínima pode ocorrer entre
        // os pontos inicial e final. Para aceleração constante e movimento
        // longitudinal, a distância relativa é:
        //   d(u) = (x_o - x) + (v_o - v)*u - 0.5*a*u²
        // A derivada é d'(u) = (v_o - v) - a*u. O ponto crítico é:
        //   u* = (v_o - v) / a
        // Se u* ∈ (0, dt), a distância mínima pode ocorrer ali.
        //
        // Para intervalos, verificamos se o ponto crítico pode estar
        // dentro do ciclo para qualquer combinação de valores.
        if a.lower() < 0.0 && a.upper() > 0.0 {
            // Aceleração muda de sinal: o ponto crítico pode estar em
            // qualquer lugar. Avaliamos nos extremos e no ponto médio.
            let u_mid = dt / 2.0;
            let d_mid = obstacle_x
                .add_interval(obstacle_v.mul_interval(Interval::point(u_mid).unwrap()))
                .sub_interval(
                    vehicle_x.add_interval(
                        vehicle_v
                            .mul_interval(Interval::point(u_mid).unwrap())
                            .add_interval(
                                a.mul_interval(Interval::point(u_mid * u_mid).unwrap())
                                    .mul_scalar(0.5),
                            ),
                    ),
                );
            minimum_distance = minimum_distance.min(d_mid.lower());
        } else if a.upper() < 0.0 {
            // Aceleração negativa (frenagem): o ponto crítico é u* = (v_o - v) / a.
            // Como a < 0, u* > 0 quando v_o < v (aproximação).
            // Verificamos se u* pode estar dentro de (0, dt).
            let v_rel = vehicle_v.sub_interval(obstacle_v);
            if v_rel.lower() > 0.0 {
                // v > v_o: o ponto crítico é positivo.
                // u* = (v_o - v) / a = v_rel / |a|
                // Como a < 0, u* = v_rel / (-a) = v_rel / |a|
                // O valor máximo de u* é v_rel.upper() / |a.lower()|
                // O valor mínimo de u* é v_rel.lower() / |a.upper()|
                let a_abs_lower = -a.upper(); // |a| mínimo
                let a_abs_upper = -a.lower(); // |a| máximo
                let u_star_max = v_rel.upper() / a_abs_lower;
                let u_star_min = v_rel.lower() / a_abs_upper;
                if u_star_max > 0.0 && u_star_min < dt {
                    // O ponto crítico pode estar dentro do ciclo.
                    // Avaliamos a distância no ponto crítico.
                    // d(u*) = d(0) - 0.5 * a * u*²
                    // Como a < 0, -0.5*a*u*² > 0, então d(u*) > d(0).
                    // Mas precisamos considerar os intervalos.
                    // d(u*) = (x_o - x) + (v_o - v)*u* - 0.5*a*u*²
                    // Para o pior caso (menor distância), queremos:
                    // - (x_o - x) mínimo: obstacle_x.lower() - vehicle_x.upper()
                    // - (v_o - v)*u* mínimo: v_rel.lower() * u* (se u* > 0)
                    // - -0.5*a*u*² mínimo: -0.5 * a.upper() * u*² (já que a < 0)
                    // O ponto crítico para o pior caso é u* = v_rel.lower() / |a.upper()|
                    let u_star = v_rel.lower() / a_abs_upper;
                    if u_star > 0.0 && u_star < dt {
                        let d_critical = obstacle_x.lower() - vehicle_x.upper()
                            + v_rel.lower() * u_star
                            - 0.5 * a.upper() * u_star * u_star;
                        minimum_distance = minimum_distance.min(d_critical);
                    }
                }
            }
        } else if a.lower() > 0.0 {
            // Aceleração positiva: o ponto crítico é u* = (v_o - v) / a.
            // Como a > 0, u* > 0 quando v_o > v (obstáculo se afastando).
            // Neste caso, a distância está aumentando, então o mínimo está
            // no início do ciclo. Não precisamos verificar o ponto crítico.
        }

        // Velocidade do veículo no fim do ciclo (límite superior = pior caso).
        let successor_velocity = vehicle_v
            .add_interval(a.mul_interval(dt_interval))
            .max_zero();
        let successor_velocity_upper = successor_velocity.upper();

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
            cycle: s.cycle(),
            nonce: self.nonce(),
        };
        SynthesisResult::Candidate(c)
    }
}

/// Sintetizador com deadline preemptivo.
///
/// Envolve qualquer [`Synthesizer`] e executa a síntese em thread separada.
/// Se o deadline expirar, retorna [`SynthesisResult::Unknown`] com motivo
/// "timeout" — o runtime converte isso em recuperação (fail-closed).
///
/// O deadline é medido por relógio monotônico ([`Instant`]) e o runtime
/// mantém autoridade do prazo sem depender da cooperação do sintetizador.
pub struct DeadlineSynthesizer<S: Synthesizer + Send + 'static> {
    inner: Arc<Mutex<S>>,
}

impl<S: Synthesizer + Send + 'static> DeadlineSynthesizer<S> {
    pub fn new(inner: S) -> Self {
        Self {
            inner: Arc::new(Mutex::new(inner)),
        }
    }
}

impl<S: Synthesizer + Send + 'static> Synthesizer for DeadlineSynthesizer<S> {
    fn synthesize(
        &mut self,
        p: &Proposal,
        o: &Obligation,
        policy: &VehiclePolicy,
        now: LogicalTime,
    ) -> SynthesisResult {
        let budget = Duration::from_nanos(policy.proof_budget_ns);
        let (tx, rx) = mpsc::channel();

        let proposal = p.clone();
        let obligation = o.clone();
        let policy_clone = policy.clone();
        let inner = Arc::clone(&self.inner);

        let _handle = thread::spawn(move || {
            let mut synthesizer = inner.lock().unwrap();
            let result = synthesizer.synthesize(&proposal, &obligation, &policy_clone, now);
            let _ = tx.send(result);
        });

        match rx.recv_timeout(budget) {
            Ok(result) => result,
            Err(_) => SynthesisResult::Unknown {
                reason: "timeout".into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(distance: f64) -> (Proposal, Obligation, VehiclePolicy) {
        let policy = VehiclePolicy::default();
        let s = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(distance).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        let p = Proposal {
            observation: Observation::new(
                s,
                ObservationBounds::new(0.1, 0.1, 0.05).unwrap(),
                LogicalTime(0),
            ),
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

    #[test]
    fn refutes_action_out_of_bounds() {
        let (mut p, o, policy) = fixture(30.0);
        p.action = Action::new(Acceleration::new(100.0).unwrap());
        assert!(matches!(
            IntervalSynthesizer::default().synthesize(&p, &o, &policy, LogicalTime(0)),
            SynthesisResult::Counterexample(_)
        ))
    }

    #[test]
    fn interval_arithmetic_is_conservative() {
        // Verifica que a superaproximação intervalar cobre o pior caso.
        // Com v=5, dt=0.05, a=1: vehicle_end_upper = 0 + 5*0.05 + 0.5*1*0.0025 = 0.25125
        // Com incertezas: vehicle_x ∈ [-0.1, 0.1], vehicle_v ∈ [4.9, 5.1], a ∈ [0.95, 1.05]
        // O intervalo de vehicle_end deve conter 0.25125.
        let (p, o, _policy) = fixture(30.0);
        let s = p.observation.estimated_state();
        let uncertainty = p.observation.uncertainty();
        let dt = o.cycle_time_s;

        let vehicle_x = Interval::new(
            s.vehicle_position().get() - uncertainty.position_error(),
            s.vehicle_position().get() + uncertainty.position_error(),
        )
        .unwrap();
        let vehicle_v = Interval::new(
            (s.vehicle_velocity().get() - uncertainty.velocity_error()).max(0.0),
            (s.vehicle_velocity().get() + uncertainty.velocity_error()).max(0.0),
        )
        .unwrap();
        let a = Interval::new(
            p.action.acceleration().get() - o.acceleration_error,
            p.action.acceleration().get() + o.acceleration_error,
        )
        .unwrap();
        let dt_interval = Interval::point(dt).unwrap();

        let vehicle_end = vehicle_x
            .add_interval(vehicle_v.mul_interval(dt_interval))
            .add_interval(
                a.mul_interval(dt_interval.mul_interval(dt_interval))
                    .mul_scalar(0.5),
            );

        // O valor nominal (sem incerteza) deve estar contido no intervalo.
        let nominal = 0.0 + 5.0 * dt + 0.5 * 1.0 * dt * dt;
        assert!(vehicle_end.contains(nominal));
    }
}
