#![forbid(unsafe_code)]
//! Política de segurança do veículo P0.
//!
//! Os campos permanecem públicos nesta etapa (mudança planejada no incremento
//! de endurecimento da política), mas [`VehiclePolicy::validate`] rejeita todo
//! parâmetro não finito ou fisicamente inconsistente, e o runtime a valida a
//! cada ciclo antes de autorizar efeitos.
use p0_domain::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VehiclePolicy {
    pub max_velocity: f64,
    pub max_acceleration: f64,
    pub max_braking: f64,
    pub min_guaranteed_braking: f64,
    pub reaction_time_s: Seconds,
    pub cycle_time_s: Seconds,
    pub minimum_separation: f64,
    pub discretization_margin: f64,
    pub proof_budget_ns: u64,
}

impl VehiclePolicy {
    pub fn id(&self) -> Hash32 {
        canonical_hash(self)
    }

    /// Valida a consistência interna da política. Todo parâmetro numérico deve
    /// ser finito; magnitudes exigidas positivas são verificadas; a frenagem
    /// máxima comandável não pode ser menor que a mínima garantida.
    pub fn validate(&self) -> Result<(), &'static str> {
        const NON_FINITE: &str = "parâmetro de política não finito";
        if !(self.max_velocity.is_finite()
            && self.max_acceleration.is_finite()
            && self.max_braking.is_finite()
            && self.min_guaranteed_braking.is_finite()
            && self.minimum_separation.is_finite()
            && self.discretization_margin.is_finite())
        {
            return Err(NON_FINITE);
        }
        if self.max_velocity <= 0.0 {
            return Err("velocidade máxima deve ser positiva");
        }
        if self.max_acceleration < 0.0 {
            return Err("aceleração máxima inválida");
        }
        if self.max_braking <= 0.0 {
            return Err("frenagem máxima deve ser positiva");
        }
        if self.min_guaranteed_braking <= 0.0 {
            return Err("frenagem mínima inválida");
        }
        if self.max_braking < self.min_guaranteed_braking {
            return Err("frenagem máxima menor que a mínima garantida");
        }
        if self.cycle_time_s.get() <= 0.0 {
            return Err("ciclo inválido");
        }
        if self.minimum_separation < 0.0 {
            return Err("separação mínima inválida");
        }
        if self.discretization_margin < 0.0 {
            return Err("margem de discretização inválida");
        }
        if self.proof_budget_ns == 0 {
            return Err("orçamento de prova nulo");
        }
        Ok(())
    }

    /// Distância segura conservadora para a observação dada.
    pub fn safe_distance(&self, o: &Observation) -> f64 {
        let s = o.estimated_state();
        let rel = (s.vehicle_velocity().get() - s.obstacle_velocity().get()).max(0.0)
            + 2.0 * o.uncertainty().velocity_error();
        rel * self.reaction_time_s.get()
            + rel * rel / (2.0 * self.min_guaranteed_braking)
            + self.minimum_separation
            + self.discretization_margin
            + 2.0 * o.uncertainty().position_error()
    }

    /// Verifica se o estado está no conjunto recuperável K(s).
    ///
    /// Um estado é recuperável quando a aplicação imediata e contínua do
    /// controlador de recuperação (frenagem máxima garantida) mantém a
    /// separação mínima até a parada.
    ///
    /// A condição é: `d >= v_rel² / (2 * b_min) + M0`, onde:
    /// - `v_rel = v - v_o` é a velocidade relativa de aproximação;
    /// - `b_min` é a frenagem mínima garantida;
    /// - `M0` é a separação mínima.
    ///
    /// Se `v_rel <= 0` (obstáculo se afastando), o estado é sempre recuperável.
    pub fn recoverable(&self, s: &State) -> bool {
        let d = s.obstacle_position().get() - s.vehicle_position().get();
        let v_rel = s.vehicle_velocity().get() - s.obstacle_velocity().get();
        if v_rel <= 0.0 {
            return true;
        }
        let braking_distance = v_rel * v_rel / (2.0 * self.min_guaranteed_braking);
        d >= braking_distance + self.minimum_separation
    }

    /// Invariante operacional: velocidade dentro do envelope, separação
    /// mínima preservada **e estado recuperável** (existe trajetória de
    /// frenagem segura até a parada).
    ///
    /// Formalmente: `I(s) ≡ WellFormed(s) ∧ v ≥ 0 ∧ v ≤ v_max ∧ d ≥ M0 ∧ K(s)`.
    /// `WellFormed` é garantido por construção ([`State::new`]).
    pub fn invariant(&self, s: &State) -> bool {
        let d = s.obstacle_position().get() - s.vehicle_position().get();
        s.vehicle_velocity().get() >= 0.0
            && s.vehicle_velocity().get() <= self.max_velocity
            && d >= self.minimum_separation
            && self.recoverable(s)
    }

    pub fn action_in_bounds(&self, a: &Action) -> bool {
        let x = a.acceleration().get();
        x >= -self.max_braking && x <= self.max_acceleration
    }
}

impl Default for VehiclePolicy {
    fn default() -> Self {
        fn secs(v: f64) -> Seconds {
            Seconds::new(v).expect("constante de política padrão é válida")
        }
        Self {
            max_velocity: 30.0,
            max_acceleration: 3.0,
            max_braking: 8.0,
            min_guaranteed_braking: 6.0,
            reaction_time_s: secs(0.25),
            cycle_time_s: secs(0.05),
            minimum_separation: 2.0,
            discretization_margin: 0.5,
            proof_budget_ns: 5_000_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(velocity: f64, distance: f64) -> Observation {
        Observation::new(
            State::new(
                Position::new(0.0).unwrap(),
                Velocity::new(velocity).unwrap(),
                Position::new(distance).unwrap(),
                Velocity::new(0.0).unwrap(),
                LogicalTime(0),
                Cycle(0),
                Mode::Advanced,
            )
            .unwrap(),
            ObservationBounds::new(0.1, 0.1, 0.05).unwrap(),
            LogicalTime(0),
        )
    }

    #[test]
    fn default_policy_is_valid() {
        assert_eq!(VehiclePolicy::default().validate(), Ok(()));
    }

    #[test]
    fn rejects_zero_or_negative_min_braking() {
        let p = VehiclePolicy {
            min_guaranteed_braking: 0.0,
            ..VehiclePolicy::default()
        };
        assert!(p.validate().is_err());
        let p = VehiclePolicy {
            min_guaranteed_braking: -1.0,
            ..VehiclePolicy::default()
        };
        assert!(p.validate().is_err());
    }

    #[test]
    fn rejects_non_positive_cycle() {
        let p = VehiclePolicy {
            cycle_time_s: Seconds::new(0.0).unwrap(),
            ..VehiclePolicy::default()
        };
        assert_eq!(p.validate(), Err("ciclo inválido"));
    }

    #[test]
    fn rejects_max_braking_below_min_guaranteed() {
        let p = VehiclePolicy {
            max_braking: 5.0,
            ..VehiclePolicy::default()
        }; // < min_guaranteed_braking (6.0)
        assert_eq!(
            p.validate(),
            Err("frenagem máxima menor que a mínima garantida")
        );
    }

    #[test]
    fn rejects_non_finite_fields() {
        let p = VehiclePolicy {
            max_velocity: f64::NAN,
            ..VehiclePolicy::default()
        };
        assert_eq!(p.validate(), Err("parâmetro de política não finito"));
    }

    #[test]
    fn rejects_negative_separation_and_margin() {
        let p = VehiclePolicy {
            minimum_separation: -0.1,
            ..VehiclePolicy::default()
        };
        assert!(p.validate().is_err());
        let p = VehiclePolicy {
            discretization_margin: -0.1,
            ..VehiclePolicy::default()
        };
        assert!(p.validate().is_err());
    }

    #[test]
    fn rejects_zero_proof_budget() {
        let p = VehiclePolicy {
            proof_budget_ns: 0,
            ..VehiclePolicy::default()
        };
        assert_eq!(p.validate(), Err("orçamento de prova nulo"));
    }

    #[test]
    fn identical_policy_produces_identical_hash() {
        assert_eq!(VehiclePolicy::default().id(), VehiclePolicy::default().id());
    }

    #[test]
    fn safe_distance_grows_with_velocity() {
        let p = VehiclePolicy::default();
        let slow = p.safe_distance(&observation(2.0, 50.0));
        let fast = p.safe_distance(&observation(10.0, 50.0));
        assert!(fast > slow);
    }

    #[test]
    fn safe_distance_grows_with_uncertainty() {
        let p = VehiclePolicy::default();
        let tight = Observation::new(
            observation(5.0, 50.0).estimated_state().clone(),
            ObservationBounds::new(0.1, 0.1, 0.05).unwrap(),
            LogicalTime(0),
        );
        let wide = Observation::new(
            observation(5.0, 50.0).estimated_state().clone(),
            ObservationBounds::new(1.0, 1.0, 0.05).unwrap(),
            LogicalTime(0),
        );
        assert!(p.safe_distance(&wide) > p.safe_distance(&tight));
    }

    #[test]
    fn invariant_checks_velocity_and_separation() {
        let p = VehiclePolicy::default();
        let ok = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(30.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(p.invariant(&ok));

        let too_fast = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(p.max_velocity + 1.0).unwrap(),
            Position::new(30.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(!p.invariant(&too_fast));

        let too_close = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(p.minimum_separation - 0.5).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(!p.invariant(&too_close));
    }

    #[test]
    fn recoverable_requires_braking_distance() {
        let p = VehiclePolicy::default();
        // v=10, b_min=6: braking_distance = 100/12 ≈ 8.33
        // Need d >= 8.33 + 2.0 = 10.33
        let safe = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(10.0).unwrap(),
            Position::new(15.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(p.recoverable(&safe));

        let not_safe = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(10.0).unwrap(),
            Position::new(5.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(!p.recoverable(&not_safe));
    }

    #[test]
    fn recoverable_with_approaching_obstacle() {
        let p = VehiclePolicy::default();
        // v=5, v_o=-2: v_rel=7, braking_distance = 49/12 ≈ 4.08
        // Need d >= 4.08 + 2.0 = 6.08
        let safe = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(10.0).unwrap(),
            Velocity::new(-2.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(p.recoverable(&safe));

        let not_safe = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(4.0).unwrap(),
            Velocity::new(-2.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(!p.recoverable(&not_safe));
    }

    #[test]
    fn recoverable_when_obstacle_receding() {
        let p = VehiclePolicy::default();
        // v_o > v: obstacle receding, always recoverable
        let s = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(3.0).unwrap(),
            Velocity::new(10.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(p.recoverable(&s));
    }

    #[test]
    fn invariant_includes_recoverability() {
        let p = VehiclePolicy::default();
        // Estado com separação mínima mas sem distância de frenagem:
        // d=2.0 (exatamente M0), v=10 → não recuperável
        let not_recoverable = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(10.0).unwrap(),
            Position::new(2.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert!(!p.recoverable(&not_recoverable));
        assert!(!p.invariant(&not_recoverable));
    }

    #[test]
    fn json_policy_file_shape_still_deserializes() {
        // Compatibilidade com policies/vehicle-p0.json (Seconds é transparente).
        let json = r#"{"max_velocity":30.0,"max_acceleration":3.0,"max_braking":8.0,"min_guaranteed_braking":6.0,"reaction_time_s":0.25,"cycle_time_s":0.05,"minimum_separation":2.0,"discretization_margin":0.5,"proof_budget_ns":5000000}"#;
        let p: VehiclePolicy = serde_json::from_str(json).unwrap();
        assert_eq!(p.validate(), Ok(()));
        assert_eq!(p.cycle_time_s.get(), 0.05);
    }
}
