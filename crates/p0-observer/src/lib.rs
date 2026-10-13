#![forbid(unsafe_code)]
//! Observador: converte o estado verdadeiro em observação com incerteza
//! declarada. Os limites são validados na construção ([`ObservationBounds::new`])
//! e nunca podem ser reduzidos pelo agente.
use p0_domain::*;

pub trait Observer {
    fn observe(&self, s: &State) -> Observation;
}

pub struct BoundedObserver {
    bounds: ObservationBounds,
}

impl BoundedObserver {
    /// Os limites já chegam validados (finitos e não negativos), portanto
    /// [`Observer::observe`] não pode falhar para um estado válido.
    pub fn new(bounds: ObservationBounds) -> Self {
        Self { bounds }
    }

    pub fn bounds(&self) -> &ObservationBounds {
        &self.bounds
    }
}

impl Observer for BoundedObserver {
    fn observe(&self, s: &State) -> Observation {
        Observation::new(s.clone(), self.bounds.clone(), s.time())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observer_preserves_bounds_and_time() {
        let bounds = ObservationBounds::new(0.1, 0.1, 0.05).unwrap();
        let observer = BoundedObserver::new(bounds.clone());
        let state = State::new(
            Position::new(0.0).unwrap(),
            Velocity::new(5.0).unwrap(),
            Position::new(30.0).unwrap(),
            Velocity::new(0.0).unwrap(),
            LogicalTime(42),
            Cycle(3),
            Mode::Advanced,
        )
        .unwrap();
        let o = observer.observe(&state);
        assert_eq!(o.uncertainty(), &bounds);
        assert_eq!(o.observed_at(), LogicalTime(42));
        assert_eq!(o.estimated_state(), &state);
    }
}
