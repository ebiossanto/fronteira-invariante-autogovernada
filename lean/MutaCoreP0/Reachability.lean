import MutaCoreP0.Domain
import MutaCoreP0.Transition
import MutaCoreP0.Invariant
import MutaCoreP0.Certificate
import MutaCoreP0.Gateway
import MutaCoreP0.Recovery
import MutaCoreP0.OneStep

namespace MutaCoreP0

/-- Execução protegida: transição via gateway. -/
def protectedStep (s s' : State) (a : Action) (c : Certificate) (recover : State → Action) : Prop :=
  realStep s (gateway s a c recover) s'

/-- Fecho reflexivo e transitivo da execução protegida. -/
inductive Reachable (step : State → State → Prop) : State → State → Prop
  | refl (s : State) : Reachable step s s
  | next {s₀ s₁ s₂ : State} : Reachable step s₀ s₁ → step s₁ s₂ → Reachable step s₀ s₂

/-- Teorema principal: preservação do invariante sobre execuções. -/
theorem invariantPreservedReachable
  (initial target : State)
  (a : Action)
  (c : Certificate)
  (recover : State → Action)
  (inv : State → Prop)
  (hConservative : ConservativeModel)
  (hSound : verifierSound c initial a inv)
  (hRecovery : recoveryPreserves initial recover inv)
  (hFailClosed : failClosed c initial a recover)
  (hAccept : acceptExecutes c initial a recover)
  (hInitial : inv initial)
  (hReachable : Reachable (protectedStep · · a c recover) initial target)
  : inv target := by
  induction hReachable with
  | refl s => exact hInitial
  | next hPrefix hLast ih =>
    exact invariantPreservedOneStep s s' a c recover inv
      hConservative hSound hRecovery hFailClosed hAccept ih hLast

end MutaCoreP0
