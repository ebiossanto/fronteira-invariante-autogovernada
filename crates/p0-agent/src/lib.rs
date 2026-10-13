#![forbid(unsafe_code)]
use p0_domain::*;
pub trait Agent {
    fn propose(&mut self, o: &Observation) -> Action;
}
pub struct ConstantAgent {
    pub acceleration: Acceleration,
}
impl Agent for ConstantAgent {
    fn propose(&mut self, _: &Observation) -> Action {
        Action::new(self.acceleration)
    }
}
