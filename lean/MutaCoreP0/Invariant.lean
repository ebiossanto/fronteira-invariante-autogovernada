import MutaCoreP0.Domain

namespace MutaCoreP0

/-- Distância relativa. -/
def distance (s : State) : Float :=
  s.obstaclePosition - s.vehiclePosition

/-- Velocidade relativa de aproximação. -/
def relativeVelocity (s : State) : Float :=
  max 0 (s.vehicleVelocity - s.obstacleVelocity)

/-- Distância de frenagem: v² / (2 * b). -/
def brakingDistance (v b : Float) : Float :=
  v * v / (2 * b)

/-- Conjunto recuperável K(s): a frenagem máxima garante separação mínima. -/
def recoverable (s : State) (minBraking minSeparation : Float) : Prop :=
  distance s ≥ brakingDistance (relativeVelocity s) minBraking + minSeparation

/-- Invariante principal: I(s) ≡ WellFormed(s) ∧ v ≥ 0 ∧ v ≤ v_max ∧ d ≥ M0 ∧ K(s). -/
def invariant (s : State) (maxVelocity minBraking minSeparation : Float) : Prop :=
  WellFormed s
  ∧ s.vehicleVelocity ≥ 0
  ∧ s.vehicleVelocity ≤ maxVelocity
  ∧ distance s ≥ minSeparation
  ∧ recoverable s minBraking minSeparation

end MutaCoreP0
