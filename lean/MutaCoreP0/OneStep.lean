import MutaCoreP0.Domain
import MutaCoreP0.Transition
import MutaCoreP0.Invariant
import MutaCoreP0.Certificate
import MutaCoreP0.Gateway
import MutaCoreP0.Recovery

namespace MutaCoreP0

/-- Som preservador do modelo. -/
def modelPreserves (s : State) (a : Action) (inv : State → Prop) : Prop :=
  ∀ s', modelStep s a s' → inv s'

/-- Verificador correto: aceita apenas se o modelo preserva. -/
def verifierSound (c : Certificate) (s : State) (a : Action) (inv : State → Prop) : Prop :=
  verify c s a = true → modelPreserves s a inv

/-- Lema de um passo: preservação do invariante por ação certificada. -/
theorem invariantPreservedOneStep
  (s s' : State)
  (a : Action)
  (c : Certificate)
  (recover : State → Action)
  (inv : State → Prop)
  (hConservative : ConservativeModel)
  (hSound : verifierSound c s a inv)
  (hRecovery : recoveryPreserves s recover inv)
  (hFailClosed : failClosed c s a recover)
  (hAccept : acceptExecutes c s a recover)
  (hInv : inv s)
  (hStep : realStep s (gateway s a c recover) s')
  : inv s' := by
  by_cases hAccepted : verify c s a = true
  · -- Caso 1: certificado aceito
    have hGateway : gateway s a c recover = a := by
      exact hAccept c s a hAccepted
    have hModelPreserves : modelPreserves s a inv := by
      exact hSound c s a hAccepted
    have hRealProposed : realStep s a s' := by
      rw [hGateway] at hStep
      exact hStep
    have hModelStep : modelStep s a s' := by
      exact hConservative s a s' hRealProposed
    exact hModelPreserves s' hModelStep
  · -- Caso 2: certificado não aceito
    have hRejected : verify c s a = false := by
      by_contra hContra
      exact hAccepted (by simp [hContra])
    have hGateway : gateway s a c recover = recover s := by
      exact hFailClosed c s a hRejected
    have hRecoveryPreserves : modelPreserves s (recover s) inv := by
      exact hRecovery s hInv
    have hRealRecovery : realStep s (recover s) s' := by
      rw [hGateway] at hStep
      exact hStep
    have hModelStep : modelStep s (recover s) s' := by
      exact hConservative s (recover s) s' hRealRecovery
    exact hRecoveryPreserves s' hModelStep

end MutaCoreP0
