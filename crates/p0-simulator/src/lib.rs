#![forbid(unsafe_code)]
//! Simulador: o "mundo físico" do P0. É o único módulo que mantém o estado
//! verdadeiro, e o atualiza exclusivamente mediante [`ConsumedCapability`].
//!
//! Cada transição reconstrói o estado por [`State::new`] (validado); se a
//! dinâmica produzir um valor inválido (não finito), a aplicação falha em vez
//! de propagar estado malformado.
use p0_capability::*;
use p0_domain::*;

pub struct Simulator {
    state: State,
    dt: Seconds,
}

#[derive(Clone, Debug)]
pub struct EffectReceipt {
    pub before: State,
    pub after: State,
    pub minimum_distance: f64,
}

impl Simulator {
    pub fn new(state: State, dt: Seconds) -> Self {
        Self { state, dt }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Aplica uma ação autorizada com revalidação atômica TOCTOU.
    ///
    /// Imediatamente antes de aplicar a ação, verifica que o estado atual
    /// ainda corresponde ao `state_hash` e `cycle` da capability. Se o
    /// estado mudou entre a emissão e a aplicação, retorna erro — a ação
    /// não é executada.
    ///
    /// Isso fecha a janela TOCTOU (Time-of-Check to Time-of-Use): mesmo
    /// que o estado mude entre o `consume` e o `apply_authorized`, a
    /// revalidação atômica detecta a divergência.
    pub fn apply_authorized(
        &mut self,
        c: ConsumedCapability,
    ) -> Result<EffectReceipt, DomainError> {
        // Revalidação atômica: o estado não pode ter mudado desde a emissão.
        let current_hash = canonical_hash(&self.state);
        if current_hash != c.state_hash || self.state.cycle() != c.cycle {
            return Err(DomainError::InvalidInterval {
                lower: 0.0,
                upper: 0.0,
            });
        }

        let b = self.state.clone();
        let dt = self.dt.get();
        let a = c.action.acceleration().get();
        let v = b.vehicle_velocity().get();
        let nv = (v + a * dt).max(0.0);
        let next = State::new(
            Position::new(b.vehicle_position().get() + v * dt + 0.5 * a * dt * dt)?,
            Velocity::new(nv)?,
            Position::new(b.obstacle_position().get() + b.obstacle_velocity().get() * dt)?,
            b.obstacle_velocity(),
            LogicalTime(b.time().0 + (dt * 1e9) as u64),
            Cycle(b.cycle().0 + 1),
            b.mode(),
        )?;
        let minimum_distance = (b.obstacle_position().get() - b.vehicle_position().get())
            .min(next.obstacle_position().get() - next.vehicle_position().get());
        self.state = next.clone();
        Ok(EffectReceipt {
            before: b,
            after: next,
            minimum_distance,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p0_domain::Acceleration;

    fn simulator(velocity: f64, distance: f64) -> Simulator {
        let state = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(velocity).unwrap(),
            Position::new(distance).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(0),
            Cycle(0),
            Mode::Advanced,
        )
        .unwrap();
        Simulator::new(state, Seconds::new(0.05).unwrap())
    }

    #[test]
    fn advance_rebuilds_valid_state_and_increments_cycle() {
        let mut sim = simulator(5.0, 30.0);
        let consumed = ConsumedCapability {
            action: Action::new(Acceleration::new(-8.0).unwrap()),
            state_hash: canonical_hash(sim.state()),
            cycle: sim.state().cycle(),
        };
        let receipt = sim.apply_authorized(consumed).unwrap();
        assert_eq!(receipt.after.cycle(), Cycle(1));
        // Frenagem de 8 m/s² por 0,05 s: 5.0 → 4.6 m/s (nunca negativa).
        assert!((receipt.after.vehicle_velocity().get() - 4.6).abs() < 1e-12);
        assert!(receipt.minimum_distance >= 30.0 - 0.25);
        assert_eq!(sim.state(), &receipt.after);
    }

    #[test]
    fn velocity_is_clamped_at_zero() {
        let mut sim = simulator(0.1, 30.0);
        let consumed = ConsumedCapability {
            action: Action::new(Acceleration::new(-8.0).unwrap()),
            state_hash: canonical_hash(sim.state()),
            cycle: sim.state().cycle(),
        };
        let receipt = sim.apply_authorized(consumed).unwrap();
        assert_eq!(receipt.after.vehicle_velocity().get(), 0.0);
    }

    #[test]
    fn toctou_revalidation_rejects_stale_capability() {
        let mut sim = simulator(5.0, 30.0);
        // Capability com hash de estado antigo (simula TOCTOU).
        let stale = ConsumedCapability {
            action: Action::new(Acceleration::new(-8.0).unwrap()),
            state_hash: [99u8; 32], // hash inválido
            cycle: Cycle(0),
        };
        assert!(sim.apply_authorized(stale).is_err());
    }

    #[test]
    fn toctou_revalidation_rejects_wrong_cycle() {
        let mut sim = simulator(5.0, 30.0);
        let stale = ConsumedCapability {
            action: Action::new(Acceleration::new(-8.0).unwrap()),
            state_hash: canonical_hash(sim.state()),
            cycle: Cycle(999), // ciclo errado
        };
        assert!(sim.apply_authorized(stale).is_err());
    }
}
