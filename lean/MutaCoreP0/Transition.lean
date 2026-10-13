import MutaCoreP0.Domain

namespace MutaCoreP0

/-- Transição real: a dinâmica física real. -/
def realStep (s : State) (a : Action) (s' : State) : Prop :=
  s'.vehiclePosition = s.vehiclePosition + s.vehicleVelocity * 0.05 + 0.5 * a.acceleration * 0.05 * 0.05
  ∧ s'.vehicleVelocity = max 0 (s.vehicleVelocity + a.acceleration * 0.05)
  ∧ s'.obstaclePosition = s.obstaclePosition + s.obstacleVelocity * 0.05
  ∧ s'.obstacleVelocity = s.obstacleVelocity
  ∧ s'.time = s.time + 50000000
  ∧ s'.cycle = s.cycle + 1
  ∧ s'.mode = s.mode

/-- Transição do modelo: superaproximação conservadora. -/
def modelStep (s : State) (a : Action) (s' : State) : Prop :=
  ∃ δv δa δo,
    δv ≥ 0 ∧ δv ≤ 0.1 ∧
    δa ≥ 0 ∧ δa ≤ 0.05 ∧
    δo ≥ 0 ∧ δo ≤ 0.1 ∧
    s'.vehiclePosition = s.vehiclePosition + (s.vehicleVelocity + δv) * 0.05 + 0.5 * (a.acceleration + δa) * 0.05 * 0.05
    ∧ s'.vehicleVelocity = max 0 (s.vehicleVelocity + (a.acceleration + δa) * 0.05)
    ∧ s'.obstaclePosition = s.obstaclePosition + (s.obstacleVelocity - δo) * 0.05
    ∧ s'.obstacleVelocity = s.obstacleVelocity
    ∧ s'.time = s.time + 50000000
    ∧ s'.cycle = s.cycle + 1
    ∧ s'.mode = s.mode

/-- Cobertura conservadora: toda transição real está contida no modelo. -/
def ConservativeModel : Prop :=
  ∀ s a s', realStep s a s' → modelStep s a s'

end MutaCoreP0
