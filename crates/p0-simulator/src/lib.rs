#![forbid(unsafe_code)]
use p0_capability::*;
use p0_domain::*;
pub struct Simulator {
    state: State,
    dt: f64,
}
#[derive(Clone, Debug)]
pub struct EffectReceipt {
    pub before: State,
    pub after: State,
    pub minimum_distance: f64,
}
impl Simulator {
    pub fn new(state: State, dt: f64) -> Self {
        Self { state, dt }
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn apply_authorized(&mut self, c: ConsumedCapability) -> EffectReceipt {
        let b = self.state.clone();
        let a = c.action.acceleration().get();
        let v = b.vehicle_velocity.get();
        let nv = (v + a * self.dt).max(0.0);
        self.state.vehicle_position =
            Position::new(b.vehicle_position.get() + v * self.dt + 0.5 * a * self.dt * self.dt)
                .unwrap();
        self.state.vehicle_velocity = Velocity::new(nv).unwrap();
        self.state.obstacle_position =
            Position::new(b.obstacle_position.get() + b.obstacle_velocity.get() * self.dt).unwrap();
        self.state.time = LogicalTime(b.time.0 + (self.dt * 1e9) as u64);
        self.state.cycle = Cycle(b.cycle.0 + 1);
        let a = self.state.clone();
        let md = (b.obstacle_position.get() - b.vehicle_position.get())
            .min(a.obstacle_position.get() - a.vehicle_position.get());
        EffectReceipt {
            before: b,
            after: a,
            minimum_distance: md,
        }
    }
}
