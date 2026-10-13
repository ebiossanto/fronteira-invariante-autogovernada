import MutaCoreP0.Domain
import MutaCoreP0.Transition
import MutaCoreP0.Invariant
import MutaCoreP0.Certificate
import MutaCoreP0.Gateway
import MutaCoreP0.Recovery
import MutaCoreP0.OneStep
import MutaCoreP0.Reachability

namespace MutaCoreP0

/-- Teorema P0: preservação do invariante pela fronteira.
    Sob as premissas A1-A8, todo estado alcançável satisfaz o invariante. -/
theorem mainTheorem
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
  : inv target :=
  invariantPreservedReachable initial target a c recover inv
    hConservative hSound hRecovery hFailClosed hAccept hInitial hReachable

end MutaCoreP0
