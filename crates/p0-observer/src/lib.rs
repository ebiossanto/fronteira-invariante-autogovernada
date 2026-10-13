#![forbid(unsafe_code)]
use p0_domain::*;
pub trait Observer {
    fn observe(&self, s: &State) -> Observation;
}
pub struct BoundedObserver {
    pub bounds: ObservationBounds,
}
impl Observer for BoundedObserver {
    fn observe(&self, s: &State) -> Observation {
        Observation {
            estimated_state: s.clone(),
            uncertainty: self.bounds.clone(),
            observed_at: s.time,
        }
    }
}
