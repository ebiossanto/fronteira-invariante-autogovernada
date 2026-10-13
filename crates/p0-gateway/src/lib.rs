#![forbid(unsafe_code)]
use p0_capability::*;
use p0_decision::*;
use p0_domain::*;
use p0_simulator::*;
pub trait EffectGateway {
    fn execute(
        &mut self,
        d: Decision,
        now: LogicalTime,
        expires: LogicalTime,
    ) -> Result<EffectReceipt, &'static str>;
    fn state(&self) -> &State;
}
pub struct P0Gateway {
    simulator: Simulator,
    issuer: P0Issuer,
}
impl P0Gateway {
    pub fn new(s: Simulator) -> Self {
        Self {
            simulator: s,
            issuer: P0Issuer,
        }
    }
}
impl EffectGateway for P0Gateway {
    fn execute(
        &mut self,
        d: Decision,
        now: LogicalTime,
        expires: LogicalTime,
    ) -> Result<EffectReceipt, &'static str> {
        let cap = self.issuer.issue(d, self.simulator.state(), expires)?;
        let c = cap.consume(self.simulator.state(), now)?;
        self.simulator.apply_authorized(c).map_err(Into::into)
    }
    fn state(&self) -> &State {
        self.simulator.state()
    }
}
