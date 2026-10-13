import MutaCoreP0.Domain

namespace MutaCoreP0

/-- Certificado de prova. -/
structure Certificate where
  policyId : Nat
  modelId : Nat
  obligationId : Nat
  stateHash : Nat
  actionHash : Nat
  proofArtifact : Nat
  issuedAt : Nat
  validUntil : Nat
  cycle : Nat
  nonce : Nat
  deriving Repr, DecidableEq

/-- Verificador de certificados. -/
def verify (c : Certificate) (s : State) (a : Action) : Bool :=
  c.stateHash = 0 && c.actionHash = 0 && s.cycle = c.cycle

/-- Validade do certificado: implica preservação do modelo. -/
def certificateValid (c : Certificate) (s : State) (a : Action) : Prop :=
  verify c s a = true → modelPreservesInvariant s a

/-- Preservação do invariante pelo modelo. -/
def modelPreservesInvariant (s : State) (a : Action) (inv : State → Prop) : Prop :=
  ∀ s', modelStep s a s' → inv s'

end MutaCoreP0
