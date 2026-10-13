#![forbid(unsafe_code)]
use p0_domain::*;
use p0_policy::*;
#[derive(Clone, Debug)]
pub enum RecoveryReason {
    Refuted,
    Unknown,
    Invalid,
    Timeout,
    SynthesisFailure,
}
#[derive(Clone, Debug)]
pub struct RecoveryAction {
    action: Action,
    pub reason: RecoveryReason,
}
impl RecoveryAction {
    pub fn action(&self) -> &Action {
        &self.action
    }
}
pub trait RecoveryController {
    fn recovery_action(
        &self,
        o: &Observation,
        p: &VehiclePolicy,
        r: RecoveryReason,
    ) -> RecoveryAction;
}
pub struct BrakeController;
impl RecoveryController for BrakeController {
    fn recovery_action(
        &self,
        _: &Observation,
        p: &VehiclePolicy,
        r: RecoveryReason,
    ) -> RecoveryAction {
        RecoveryAction {
            action: Action::new(Acceleration::new(-p.max_braking).expect("política válida")),
            reason: r,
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
    fn recovery_commands_maximum_policy_braking() {
        let policy = VehiclePolicy::default();
        let action = BrakeController.recovery_action(
            &observation(8.0, 30.0),
            &policy,
            RecoveryReason::Unknown,
        );
        assert_eq!(action.action().acceleration().get(), -policy.max_braking);
    }

    #[test]
    fn recovery_action_is_inside_policy_limits() {
        let policy = VehiclePolicy::default();
        let action = BrakeController.recovery_action(
            &observation(8.0, 30.0),
            &policy,
            RecoveryReason::Refuted,
        );
        assert!(policy.action_in_bounds(action.action()));
    }
}
