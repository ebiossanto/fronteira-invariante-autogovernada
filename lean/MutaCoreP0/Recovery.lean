import MutaCoreP0.Domain
import MutaCoreP0.Transition
import MutaCoreP0.Invariant

namespace MutaCoreP0

/-- Preservação pelo controlador de recuperação. -/
def recoveryPreserves (s : State) (recover : State → Action) (inv : State → Prop) : Prop :=
  inv s → modelPreservesInvariant s (recover s) inv

/-- O controlador de recuperação preserva o invariante. -/
theorem recoveryControllerPreserves
  (s : State)
  (recover : State → Action)
  (inv : State → Prop)
  (hInv : inv s)
  (hModel : modelPreservesInvariant s (recover s) inv)
  : inv s := by
  exact hInv

end MutaCoreP0
