import MutaCoreP0.Domain
import MutaCoreP0.Transition

namespace MutaCoreP0

/-- Ação de recuperação: frenagem máxima. -/
def recoveryAction (maxBraking : Float) : Action :=
  ⟨-maxBraking⟩

/-- Gateway: decide qual ação executar. -/
def gateway (s : State) (a : Action) (c : Certificate) (recover : State → Action) : Action :=
  if verify c s a then a else recover s

/-- Política de falha fechada: se o certificado não é válido, executa recuperação. -/
def failClosed (c : Certificate) (s : State) (a : Action) (recover : State → Action) : Prop :=
  verify c s a = false → gateway s a c recover = recover s

/-- Aceitação executa a ação proposta. -/
def acceptExecutes (c : Certificate) (s : State) (a : Action) (recover : State → Action) : Prop :=
  verify c s a = true → gateway s a c recover = a

end MutaCoreP0
