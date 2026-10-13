#![forbid(unsafe_code)]
//! Domínio do MutaCore P0: vocabulário tipado com construtores validados.
//!
//! Regra central (Etapa 1 do BUILD_GUIDE): **nenhum estado malformado pode ser
//! criado por API pública segura**. Para garantir isso:
//!
//! - todo valor `f64` passa por construtores que rejeitam `NaN` e infinito;
//! - `-0.0` é normalizado para `0.0` na construção (hash e igualdade estáveis);
//! - `State::new` impede velocidade negativa do veículo;
//! - `ObservationBounds::new` exige incertezas finitas e não negativas;
//! - os campos de `State`, `Observation` e `ObservationBounds` são privados e a
//!   desserialização também passa pelas validações (não contorna o construtor).
//!
//! Decisão de modelagem: a **velocidade do obstáculo pode ser negativa**
//! (obstáculo aproximando-se do veículo, previsto na especificação `v_o ≤ 0`);
//! a **velocidade do veículo é sempre não negativa** — marcha à ré é modelada
//! como frenagem até a parada, nunca como velocidade invertida.
//!
//! Tolerância: não há igualdade semântica de floats neste crate; comparações
//! devem usar desigualdades conservadoras. Ponto fixo/racionais ficam para a
//! versão endurecida (ver `docs/CHALLENGES_AND_SOLUTIONS.md`).

use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

mod interval;
pub use interval::Interval;

/// Erros de validação do domínio. `&'static str` mantém o erro alocável-free
/// para propagação em TCB.
#[derive(Debug, Error, PartialEq, Clone, Copy)]
pub enum DomainError {
    #[error("valor não finito em {0}")]
    NonFinite(&'static str),
    #[error("valor negativo em {0}: {1}")]
    Negative(&'static str, f64),
    #[error("intervalo inválido: lower={lower} > upper={upper}")]
    InvalidInterval { lower: f64, upper: f64 },
}

impl From<DomainError> for &'static str {
    fn from(e: DomainError) -> Self {
        match e {
            DomainError::NonFinite(_) => "valor não finito no domínio",
            DomainError::Negative(..) => "valor negativo no domínio",
            DomainError::InvalidInterval { .. } => "intervalo inválido no domínio",
        }
    }
}

/// Normaliza `-0.0` para `0.0` antes de armazenar, garantindo estabilidade de
/// hash e de serialização canônica.
fn normalized(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Unidade escalar finita (sem restrição de sinal): posição é coordenada,
/// aceleração tem sinal, velocidade pode ser negativa apenas no obstáculo
/// (a restrição de sinal do veículo é aplicada em [`State::new`]).
macro_rules! unit {
    ($n:ident, $label:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
        pub struct $n(f64);

        impl $n {
            /// Constrói a unidade rejeitando `NaN`/infinito e normalizando `-0.0`.
            pub fn new(v: f64) -> Result<Self, DomainError> {
                if v.is_finite() {
                    Ok(Self(normalized(v)))
                } else {
                    Err(DomainError::NonFinite($label))
                }
            }

            pub fn get(self) -> f64 {
                self.0
            }
        }

        impl<'de> Deserialize<'de> for $n {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let v = f64::deserialize(deserializer)?;
                $n::new(v).map_err(serde::de::Error::custom)
            }
        }
    };
}

unit!(Position, "Position");
unit!(Velocity, "Velocity");
unit!(Acceleration, "Acceleration");

/// Duração em segundos. Não negativa por construção (rejeita `NaN`, infinito
/// e valores negativos).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
pub struct Seconds(f64);

impl Seconds {
    pub fn new(v: f64) -> Result<Self, DomainError> {
        if !v.is_finite() {
            return Err(DomainError::NonFinite("Seconds"));
        }
        if v < 0.0 {
            return Err(DomainError::Negative("Seconds", v));
        }
        Ok(Self(normalized(v)))
    }

    pub fn get(self) -> f64 {
        self.0
    }
}

impl<'de> Deserialize<'de> for Seconds {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let v = f64::deserialize(deserializer)?;
        Seconds::new(v).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LogicalTime(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cycle(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Nonce(pub u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Advanced,
    Recovery,
    Stopped,
    Fault,
}

/// Estado do sistema controlado. Campos privados: use [`State::new`].
///
/// A velocidade do veículo é não negativa por construção. A velocidade do
/// obstáculo pode ser negativa (aproximação), conforme a especificação P0.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct State {
    vehicle_position: Position,
    vehicle_velocity: Velocity,
    obstacle_position: Position,
    obstacle_velocity: Velocity,
    time: LogicalTime,
    cycle: Cycle,
    mode: Mode,
}

impl State {
    /// Constrói um estado validado. Nenhuma outra forma de construção existe
    /// em código seguro (a desserialização também passa por aqui).
    pub fn new(
        vehicle_position: Position,
        vehicle_velocity: Velocity,
        obstacle_position: Position,
        obstacle_velocity: Velocity,
        time: LogicalTime,
        cycle: Cycle,
        mode: Mode,
    ) -> Result<Self, DomainError> {
        if vehicle_velocity.get() < 0.0 {
            return Err(DomainError::Negative(
                "vehicle_velocity",
                vehicle_velocity.get(),
            ));
        }
        Ok(Self {
            vehicle_position,
            vehicle_velocity,
            obstacle_position,
            obstacle_velocity,
            time,
            cycle,
            mode,
        })
    }

    pub fn vehicle_position(&self) -> Position {
        self.vehicle_position
    }

    pub fn vehicle_velocity(&self) -> Velocity {
        self.vehicle_velocity
    }

    pub fn obstacle_position(&self) -> Position {
        self.obstacle_position
    }

    pub fn obstacle_velocity(&self) -> Velocity {
        self.obstacle_velocity
    }

    pub fn time(&self) -> LogicalTime {
        self.time
    }

    pub fn cycle(&self) -> Cycle {
        self.cycle
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }
}

#[derive(Deserialize)]
struct StateRaw {
    vehicle_position: Position,
    vehicle_velocity: Velocity,
    obstacle_position: Position,
    obstacle_velocity: Velocity,
    time: LogicalTime,
    cycle: Cycle,
    mode: Mode,
}

impl<'de> Deserialize<'de> for State {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let r = StateRaw::deserialize(deserializer)?;
        State::new(
            r.vehicle_position,
            r.vehicle_velocity,
            r.obstacle_position,
            r.obstacle_velocity,
            r.time,
            r.cycle,
            r.mode,
        )
        .map_err(serde::de::Error::custom)
    }
}

/// Erros de observação (contratos de sensor). Finitos e não negativos por
/// construção. Campos privados: use [`ObservationBounds::new`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservationBounds {
    position_error: f64,
    velocity_error: f64,
    actuation_error: f64,
}

impl ObservationBounds {
    pub fn new(
        position_error: f64,
        velocity_error: f64,
        actuation_error: f64,
    ) -> Result<Self, DomainError> {
        for (v, label) in [
            (position_error, "position_error"),
            (velocity_error, "velocity_error"),
            (actuation_error, "actuation_error"),
        ] {
            if !v.is_finite() {
                return Err(DomainError::NonFinite(label));
            }
            if v < 0.0 {
                return Err(DomainError::Negative(label, v));
            }
        }
        Ok(Self {
            position_error: normalized(position_error),
            velocity_error: normalized(velocity_error),
            actuation_error: normalized(actuation_error),
        })
    }

    pub fn position_error(&self) -> f64 {
        self.position_error
    }

    pub fn velocity_error(&self) -> f64 {
        self.velocity_error
    }

    pub fn actuation_error(&self) -> f64 {
        self.actuation_error
    }
}

impl<'de> Deserialize<'de> for ObservationBounds {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Raw {
            position_error: f64,
            velocity_error: f64,
            actuation_error: f64,
        }
        let r = Raw::deserialize(deserializer)?;
        ObservationBounds::new(r.position_error, r.velocity_error, r.actuation_error)
            .map_err(serde::de::Error::custom)
    }
}

/// Observação entregue ao agente: estado estimado + incerteza declarada.
/// Campos privados: use [`Observation::new`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Observation {
    estimated_state: State,
    uncertainty: ObservationBounds,
    observed_at: LogicalTime,
}

impl Observation {
    /// Infallível: `State` e `ObservationBounds` já são validados por construção.
    pub fn new(
        estimated_state: State,
        uncertainty: ObservationBounds,
        observed_at: LogicalTime,
    ) -> Self {
        Self {
            estimated_state,
            uncertainty,
            observed_at,
        }
    }

    pub fn estimated_state(&self) -> &State {
        &self.estimated_state
    }

    pub fn uncertainty(&self) -> &ObservationBounds {
        &self.uncertainty
    }

    pub fn observed_at(&self) -> LogicalTime {
        self.observed_at
    }
}

impl<'de> Deserialize<'de> for Observation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Raw {
            estimated_state: State,
            uncertainty: ObservationBounds,
            observed_at: LogicalTime,
        }
        let r = Raw::deserialize(deserializer)?;
        Ok(Observation::new(
            r.estimated_state,
            r.uncertainty,
            r.observed_at,
        ))
    }
}

/// Ação candidata (aceleração comandada). A validação de limites é da política
/// (`VehiclePolicy::action_in_bounds`); aqui garante-se apenas finitude.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Action {
    acceleration: Acceleration,
}

impl Action {
    pub fn new(a: Acceleration) -> Self {
        Self { acceleration: a }
    }

    pub fn acceleration(&self) -> Acceleration {
        self.acceleration
    }
}

pub type Hash32 = [u8; 32];

/// Hash canônico SHA-256 sobre a serialização JSON. Com os construtores
/// normalizando `-0.0`, estados semanticamente iguais produzem o mesmo hash.
pub fn canonical_hash<T: Serialize>(x: &T) -> Hash32 {
    Sha256::digest(serde_json::to_vec(x).expect("serializável")).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_reject_nan_and_infinity() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Position::new(bad).is_err());
            assert!(Velocity::new(bad).is_err());
            assert!(Acceleration::new(bad).is_err());
            assert!(Seconds::new(bad).is_err());
        }
    }

    #[test]
    fn units_normalize_minus_zero() {
        let p = Position::new(-0.0).unwrap();
        assert!(!p.get().is_sign_negative());
        assert_eq!(p, Position::new(0.0).unwrap());
    }

    #[test]
    fn seconds_reject_negative() {
        assert_eq!(
            Seconds::new(-0.1),
            Err(DomainError::Negative("Seconds", -0.1))
        );
        assert_eq!(Seconds::new(0.0).unwrap().get(), 0.0);
    }

    #[test]
    fn state_rejects_negative_vehicle_velocity() {
        let err = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(-0.5).unwrap(),
            Position::new(30.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        );
        assert_eq!(err, Err(DomainError::Negative("vehicle_velocity", -0.5)));
    }

    #[test]
    fn state_accepts_negative_obstacle_velocity() {
        // Obstáculo aproximando-se do veículo (v_o < 0) é admitido pela especificação.
        let s = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(30.0).unwrap(),
            Velocity::new(-2.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        assert_eq!(s.obstacle_velocity().get(), -2.0);
        assert_eq!(s.vehicle_velocity().get(), 5.0);
        assert_eq!(s.mode(), Mode::Advanced);
        assert_eq!(s.cycle(), Cycle(0));
        assert_eq!(s.time(), LogicalTime(0));
    }

    #[test]
    fn observation_bounds_reject_negative_and_nan() {
        assert!(ObservationBounds::new(-0.1, 0.1, 0.05).is_err());
        assert!(ObservationBounds::new(0.1, f64::NAN, 0.05).is_err());
        assert!(ObservationBounds::new(0.1, 0.1, f64::INFINITY).is_err());
        let b = ObservationBounds::new(0.1, 0.1, 0.05).unwrap();
        assert_eq!(b.position_error(), 0.1);
        assert_eq!(b.velocity_error(), 0.1);
        assert_eq!(b.actuation_error(), 0.05);
    }

    #[test]
    fn deserialization_of_state_validates() {
        // A desserialização não pode contornar State::new.
        let bad = r#"{"vehicle_position":0.0,"vehicle_velocity":-1.0,"obstacle_position":30.0,"obstacle_velocity":0.0,"time":0,"cycle":0,"mode":"Advanced"}"#;
        assert!(serde_json::from_str::<State>(bad).is_err());

        let good = r#"{"vehicle_position":0.0,"vehicle_velocity":5.0,"obstacle_position":30.0,"obstacle_velocity":0.0,"time":0,"cycle":0,"mode":"Advanced"}"#;
        let s: State = serde_json::from_str(good).unwrap();
        assert_eq!(s.vehicle_velocity().get(), 5.0);
    }

    #[test]
    fn deserialization_of_bounds_validates() {
        let bad = r#"{"position_error":-0.1,"velocity_error":0.1,"actuation_error":0.05}"#;
        assert!(serde_json::from_str::<ObservationBounds>(bad).is_err());
    }

    #[test]
    fn canonical_hash_is_stable_under_normalized_zero() {
        assert_eq!(
            canonical_hash(&Position::new(-0.0).unwrap()),
            canonical_hash(&Position::new(0.0).unwrap())
        );
    }

    #[test]
    fn action_preserves_validated_acceleration() {
        let a = Action::new(Acceleration::new(-8.0).unwrap());
        assert_eq!(a.acceleration().get(), -8.0);
    }
}
