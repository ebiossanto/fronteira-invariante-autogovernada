# **Arquitetura modular do P0**

## **Fronteira Invariante Autogovernada do MutaCore**

A arquitetura deve tornar a propriedade de segurança visível também na estrutura do software. O controlador cognitivo não receberá acesso ao estado real, ao atuador, ao verificador interno nem à criação de certificados. Ele poderá apenas enviar uma proposta para uma fronteira que controla todos os efeitos.

O princípio arquitetural central será:

Agente→Proposta→Obrigac¸a˜o→Verificac¸a˜o→Gateway→Efeito\\boxed{ \\text{Agente} \\rightarrow \\text{Proposta} \\rightarrow \\text{Obrigação} \\rightarrow \\text{Verificação} \\rightarrow \\text{Gateway} \\rightarrow \\text{Efeito} }Agente→Proposta→Obrigac¸​a˜o→Verificac¸​a˜o→Gateway→Efeito​

Nenhum caminho alternativo será permitido.

---

# **1\. Visão geral**

Plain Text  
┌──────────────────────────────────────────────────────────────┐  
│ ZONA NÃO CONFIÁVEL │  
│ │  
│ ┌───────────────────┐ ┌─────────────────────────────┐ │  
│ │ Agente heurístico │ ───► │ Sintetizador de evidências │ │  
│ └───────────────────┘ └─────────────────────────────┘ │  
│ │ │ │  
│ └─────────────┬───────────────┘ │  
└──────────────────────────┼───────────────────────────────────┘  
│ Proposal \+ Evidence  
▼  
┌──────────────────────────────────────────────────────────────┐  
│ FRONTEIRA DE CONFIANÇA │  
│ │  
│ ┌────────────────────┐ │  
│ │ Validador de entrada│ │  
│ └──────────┬─────────┘ │  
│ ▼ │  
│ ┌────────────────────┐ ┌────────────────────────────┐ │  
│ │ Gerador de │ ───► │ Verificador de certificado│ │  
│ │ obrigações │ └─────────────┬──────────────┘ │  
│ └────────────────────┘ │ │  
│ ▼ │  
│ ┌───────────────────────────┐ │  
│ │ Motor de decisão │ │  
│ │ Execute / Recover / Fault │ │  
│ └─────────────┬─────────────┘ │  
│ ▼ │  
│ ┌───────────────────────────┐ │  
│ │ Gateway exclusivo │ │  
│ │ de efeitos │ │  
│ └─────────────┬─────────────┘ │  
└────────────────────────────────────────────┼─────────────────┘  
▼  
┌──────────────────────────────────────────────────────────────┐  
│ SISTEMA CONTROLADO │  
│ │  
│ ┌──────────────┐ ┌────────────────┐ ┌──────────────┐ │  
│ │ Simulador │ ─► │ Estado real P0 │ ─► │ Observador │ │  
│ └──────────────┘ └────────────────┘ └──────────────┘ │  
└──────────────────────────────────────────────────────────────┘  
│  
▼  
┌───────────────────┐  
│ Ledger de auditoria│  
└───────────────────┘  
---

# **2\. Divisão em zonas de confiança**

## **2.1 Zona não confiável**

Pode falhar, produzir propostas incorretas ou agir maliciosamente:

* agente heurístico;  
* planejador;  
* rede neural futura;  
* gerador de ações;  
* sintetizador de provas;  
* solver externo;  
* explicador;  
* módulo de aprendizado.

Um erro nessa zona não deve ser suficiente para alterar o estado físico ou simulado.

## **2.2 Fronteira confiável**

Constitui a base computacional confiável, a TCB:

* tipos fundamentais;  
* política formal;  
* validador de propostas;  
* gerador determinístico de obrigações;  
* verificador de certificados;  
* motor de decisão;  
* controlador de recuperação;  
* gateway de efeitos;  
* verificação de prazo e contexto;  
* capabilities de uso único.

Quanto menor essa zona, mais realista será auditá-la e relacioná-la à formalização.

## **2.3 Sistema controlado**

No P0, será uma simulação unidimensional:

* estado verdadeiro;  
* dinâmica física conservadora;  
* sensor simulado;  
* erros delimitados;  
* obstáculo;  
* relógio monotônico;  
* aplicação das ações.

## **2.4 Zona de auditoria**

Recebe eventos de todas as fases, mas não participa da autorização em tempo crítico:

* ledger append-only;  
* hashes;  
* recibos de execução;  
* métricas;  
* reprodução de cenários;  
* diagnóstico posterior.

Uma falha no ledger não pode transformar uma ação proibida em autorizada. A política pode, contudo, configurar falha de auditoria como motivo para entrar em recuperação.

---

# **3\. Estrutura do workspace**

Plain Text  
mutacore-p0/  
├── Cargo.toml  
├── Cargo.lock  
├── rust-toolchain.toml  
├── README.md  
├── LICENSE  
├── deny.toml  
├── clippy.toml  
│  
├── crates/  
│ ├── p0-domain/  
│ ├── p0-policy/  
│ ├── p0-obligation/  
│ ├── p0-certificate/  
│ ├── p0-verifier/  
│ ├── p0-recovery/  
│ ├── p0-decision/  
│ ├── p0-capability/  
│ ├── p0-gateway/  
│ ├── p0-simulator/  
│ ├── p0-observer/  
│ ├── p0-agent/  
│ ├── p0-synthesizer/  
│ ├── p0-ledger/  
│ ├── p0-runtime/  
│ └── p0-cli/  
│  
├── lean/  
│ ├── lakefile.toml  
│ ├── lean-toolchain  
│ └── MutaCoreP0/  
│ ├── Domain.lean  
│ ├── Transition.lean  
│ ├── Invariant.lean  
│ ├── Certificate.lean  
│ ├── Gateway.lean  
│ ├── Recovery.lean  
│ ├── OneStep.lean  
│ ├── Reachability.lean  
│ └── MainTheorem.lean  
│  
├── policies/  
│ ├── vehicle-p0.yaml  
│ └── vehicle-p0.schema.json  
│  
├── schemas/  
│ ├── proposal.schema.json  
│ ├── evidence.schema.json  
│ ├── certificate.schema.json  
│ ├── receipt.schema.json  
│ └── audit-event.schema.json  
│  
├── scenarios/  
│ ├── safe-acceleration.yaml  
│ ├── unsafe-acceleration.yaml  
│ ├── proof-timeout.yaml  
│ ├── stale-certificate.yaml  
│ ├── sensor-uncertainty.yaml  
│ └── recovery-braking.yaml  
│  
├── tests/  
│ ├── integration/  
│ ├── adversarial/  
│ ├── properties/  
│ └── conformance/  
│  
├── scripts/  
│ ├── check.sh  
│ ├── test.sh  
│ ├── prove.sh  
│ └── run-scenario.sh  
│  
└── docs/  
├── architecture.md  
├── threat-model.md  
├── proof-boundary.md  
├── assumptions.md  
└── traceability.md  
---

# **4\. Módulos do núcleo**

## **4.1 `p0-domain`**

Define o vocabulário do sistema, sem lógica de autorização.

### **Responsabilidades**

* representar estados;  
* representar observações;  
* representar ações;  
* definir unidades;  
* representar tempo lógico;  
* impedir valores inválidos;  
* fornecer identificadores e hashes tipados.

### **Estrutura**

Plain Text  
p0-domain/src/  
├── lib.rs  
├── state.rs  
├── observation.rs  
├── action.rs  
├── mode.rs  
├── units.rs  
├── bounds.rs  
├── identifiers.rs  
└── error.rs

### **Tipos principais**

Rust  
pub struct Position(f64);  
pub struct Velocity(f64);  
pub struct Acceleration(f64);  
pub struct DurationNs(u64);  
pub struct LogicalTime(u64);  
pub struct Cycle(u64);  
   
pub struct State {  
pub vehicle\_position: Position,  
pub vehicle\_velocity: Velocity,  
pub obstacle\_position: Position,  
pub obstacle\_velocity: Velocity,  
pub time: LogicalTime,  
pub cycle: Cycle,  
pub mode: Mode,  
}  
   
pub struct Observation {  
pub estimated\_state: StateEstimate,  
pub uncertainty: ObservationBounds,  
pub observed\_at: LogicalTime,  
}  
   
pub struct Action {  
acceleration: Acceleration,  
}

Os construtores validam:

* ausência de `NaN`;  
* ausência de infinitos;  
* velocidade não negativa;  
* limites de aceleração;  
* consistência temporal;  
* limites máximos definidos pela política.

### **Regra importante**

`p0-domain` não conhece:

* agente;  
* certificado;  
* gateway;  
* provador;  
* runtime.

Isso evita dependências circulares no núcleo do domínio.

---

## **4.2 `p0-policy`**

Representa os parâmetros e invariantes da política de segurança.

### **Responsabilidades**

* carregar a política;  
* validar consistência interna;  
* calcular distância conservadora;  
* definir o invariante;  
* definir o conjunto recuperável;  
* produzir um `PolicyId`;  
* impedir mudança silenciosa da política.

### **Estrutura**

Plain Text  
p0-policy/src/  
├── lib.rs  
├── config.rs  
├── validation.rs  
├── invariant.rs  
├── recoverability.rs  
├── safe\_distance.rs  
├── uncertainty.rs  
└── hash.rs

### **Parâmetros**

Rust  
pub struct VehiclePolicy {  
pub max\_velocity: Velocity,  
pub max\_acceleration: Acceleration,  
pub max\_commanded\_braking: Acceleration,  
pub min\_guaranteed\_braking: Acceleration,  
pub reaction\_time: DurationNs,  
pub cycle\_duration: DurationNs,  
pub minimum\_separation: Position,  
pub discretization\_margin: Position,  
pub maximum\_proof\_time: DurationNs,  
}

### **Operações**

Rust  
pub trait SafetyPolicy {  
fn invariant(\&self, state: \&State) \-\> bool;  
   
fn recoverable(  
\&self,  
observation: \&Observation,  
) \-\> bool;  
   
fn safe\_distance(  
\&self,  
observation: \&Observation,  
) \-\> Position;  
}

### **Regra crítica**

A política é imutável durante uma execução. Uma atualização exige:

1. nova versão;  
2. novo hash;  
3. reinicialização segura;  
4. invalidação de certificados anteriores;  
5. registro no ledger.

---

## **4.3 `p0-obligation`**

Transforma uma proposta em uma obrigação formal verificável.

### **Responsabilidades**

* combinar observação, ação e política;  
* expandir limites de incerteza;  
* produzir a superaproximação da transição;  
* gerar as condições de fluxo;  
* gerar a condição de recuperabilidade posterior;  
* serializar a obrigação canonicamente.

### **Estrutura**

Plain Text  
p0-obligation/src/  
├── lib.rs  
├── proposal.rs  
├── obligation.rs  
├── generator.rs  
├── model.rs  
├── flow.rs  
├── canonical.rs  
└── error.rs

### **Modelo**

Rust  
pub struct Proposal {  
pub observation: Observation,  
pub action: Action,  
pub agent\_id: AgentId,  
pub proposal\_id: ProposalId,  
}  
   
pub struct Obligation {  
pub state\_bounds: StateBounds,  
pub action\_bounds: ActionBounds,  
pub policy\_id: PolicyId,  
pub model\_id: ModelId,  
pub flow\_condition: FlowCondition,  
pub successor\_condition: SuccessorCondition,  
pub deadline: LogicalTime,  
}

### **Propriedade desejada**

A geração deve ser determinística:

Generate⁡(P,s,a)=Generate⁡(P,s,a).\\operatorname{Generate}(P,s,a) \= \\operatorname{Generate}(P,s,a).Generate(P,s,a)=Generate(P,s,a).

Entradas canonicamente idênticas devem produzir o mesmo `ObligationId`.

---

## **4.4 `p0-certificate`**

Define o formato da evidência verificável.

### **Responsabilidades**

* representar certificados;  
* vincular certificado ao contexto;  
* validar formato, versão e integridade;  
* rejeitar campos desconhecidos em versões críticas;  
* calcular hashes canônicos;  
* representar contraexemplos.

### **Estrutura**

Plain Text  
p0-certificate/src/  
├── lib.rs  
├── certificate.rs  
├── evidence.rs  
├── counterexample.rs  
├── context.rs  
├── encoding.rs  
├── hash.rs  
└── error.rs

### **Certificado**

Rust  
pub struct Certificate {  
pub version: CertificateVersion,  
pub policy\_id: PolicyId,  
pub model\_id: ModelId,  
pub obligation\_id: ObligationId,  
pub state\_hash: StateHash,  
pub action\_hash: ActionHash,  
pub proof: ProofArtifact,  
pub issued\_at: LogicalTime,  
pub valid\_until: LogicalTime,  
pub cycle: Cycle,  
pub nonce: Nonce,  
}

### **Restrição**

O certificado não é uma capability. Ele é evidência. Somente o verificador pode convertê-lo em autorização.

---

## **4.5 `p0-verifier`**

É o centro lógico da TCB.

### **Responsabilidades**

* validar a vinculação contextual;  
* verificar prazo;  
* verificar estado e ação;  
* verificar `PolicyId` e `ModelId`;  
* rejeitar nonce reutilizado;  
* verificar a evidência;  
* emitir um veredito;  
* criar a única representação aceita de prova validada.

### **Estrutura**

Plain Text  
p0-verifier/src/  
├── lib.rs  
├── verifier.rs  
├── verdict.rs  
├── context\_check.rs  
├── proof\_check.rs  
├── deadline.rs  
├── nonce.rs  
├── proven.rs  
└── error.rs

### **Veredito**

Rust  
pub enum Verdict {  
Proven(ProvenAction),  
Refuted(Refutation),  
Unknown(Uncertainty),  
Invalid(VerificationError),  
}

### **Tipo selado**

Rust  
pub struct ProvenAction {  
action: Action,  
policy\_id: PolicyId,  
model\_id: ModelId,  
state\_hash: StateHash,  
certificate\_hash: CertificateHash,  
valid\_until: LogicalTime,  
nonce: Nonce,  
}

Os campos ficam privados. Não existe construtor público.

### **Invariante do módulo**

exists⁡(p:ProvenAction)⇒VerifierAccepted⁡(p).\\operatorname{exists}(p:\\texttt{ProvenAction}) \\Rightarrow \\operatorname{VerifierAccepted}(p).exists(p:ProvenAction)⇒VerifierAccepted(p).

No nível de software, isso vale enquanto:

* não houver desserialização insegura do tipo;  
* não existir construtor alternativo;  
* o crate não expuser campos internos;  
* código `unsafe` for proibido ou isolado.

---

## **4.6 `p0-recovery`**

Implementa a ação segura quando uma proposta não é autorizada.

### **Responsabilidades**

* calcular a frenagem de recuperação;  
* comprovar que a ação está dentro dos limites;  
* manter o modo `Recovery`;  
* detectar parada;  
* impedir retorno automático prematuro ao modo avançado.

### **Estrutura**

Plain Text  
p0-recovery/src/  
├── lib.rs  
├── controller.rs  
├── braking.rs  
├── mode\_transition.rs  
└── error.rs

### **Interface**

Rust  
pub trait RecoveryController {  
fn recovery\_action(  
\&self,  
observation: \&Observation,  
policy: \&VehiclePolicy,  
) \-\> RecoveryAction;  
}

`RecoveryAction` é um tipo diferente de `Action`. Ele só pode ser criado pelo controlador de recuperação validado.

Rust  
pub struct RecoveryAction {  
action: Action,  
reason: RecoveryReason,  
}

### **Regra**

Uma vez em `Recovery`, o agente não reassume o controle apenas porque apresentou uma nova proposta. O retorno exige uma condição explícita:

Stopped⁡(s)∨ReentrySafe⁡(s).\\operatorname{Stopped}(s) \\lor \\operatorname{ReentrySafe}(s).Stopped(s)∨ReentrySafe(s).

No P0, recomenda-se permitir retorno somente após parada completa.

---

## **4.7 `p0-decision`**

Transforma um veredito em uma decisão operacional.

### **Responsabilidades**

* implementar a política de falha fechada;  
* separar autorização lógica de execução;  
* escolher ação certificada ou recuperação;  
* produzir uma justificativa estruturada.

### **Estrutura**

Plain Text  
p0-decision/src/  
├── lib.rs  
├── engine.rs  
├── decision.rs  
├── reason.rs  
└── transition.rs

### **Decisão**

Rust  
pub enum Decision {  
Execute(ProvenAction),  
Recover(RecoveryAction),  
EnterFault(FaultReason),  
}

### **Função principal**

Rust  
pub fn decide(  
verdict: Verdict,  
observation: \&Observation,  
recovery: \&impl RecoveryController,  
policy: \&VehiclePolicy,  
) \-\> Decision

### **Política**

Plain Text  
Proven \-\> Execute  
Refuted \-\> Recover  
Unknown \-\> Recover  
Invalid \-\> Recover ou Fault

`Invalid` conduz a `Fault` somente quando indicar comprometimento da fronteira. Erros externos comuns conduzem a `Recover`.

---

## **4.8 `p0-capability`**

Controla a autoridade de produzir efeitos.

### **Responsabilidades**

* emitir capability de uso único;  
* vincular capability a uma decisão;  
* impedir replay;  
* impedir execução após o prazo;  
* consumir a capability atomicamente.

### **Estrutura**

Plain Text  
p0-capability/src/  
├── lib.rs  
├── token.rs  
├── issuer.rs  
├── registry.rs  
├── consume.rs  
└── error.rs

### **Capability**

Rust  
pub struct EffectCapability {  
capability\_id: CapabilityId,  
decision\_hash: DecisionHash,  
action\_hash: ActionHash,  
state\_hash: StateHash,  
cycle: Cycle,  
expires\_at: LogicalTime,  
nonce: Nonce,  
}

Esse tipo não implementa:

* `Clone`;  
* `Copy`;  
* serialização pública irrestrita.

O consumo usa `self`, impedindo reutilização acidental:

Rust  
pub fn consume(  
self,  
current\_state: \&State,  
current\_time: LogicalTime,  
) \-\> Result\<ConsumedCapability, CapabilityError\>  
---

## **4.9 `p0-gateway`**

É o único módulo autorizado a alterar o sistema controlado.

### **Responsabilidades**

* receber `Decision`;  
* emitir e consumir capability;  
* revalidar contexto;  
* aplicar a ação;  
* produzir recibo;  
* nunca aceitar `Action` diretamente.

### **Estrutura**

Plain Text  
p0-gateway/src/  
├── lib.rs  
├── gateway.rs  
├── authorized\_effect.rs  
├── atomic\_execution.rs  
├── receipt.rs  
└── error.rs

### **Interface**

Rust  
pub trait EffectGateway {  
type Receipt;  
type Error;  
   
fn execute(  
\&mut self,  
decision: Decision,  
current\_state: \&State,  
current\_time: LogicalTime,  
) \-\> Result\<Self::Receipt, Self::Error\>;  
}

### **Proibição explícita**

Não deve existir:

Rust  
fn execute(action: Action);

Deve existir apenas:

Rust  
fn execute(decision: Decision, ...);

### **Atomicidade**

O gateway realiza:

Plain Text  
1\. Ler estado atual  
2\. Comparar state\_hash  
3\. Validar prazo  
4\. Consumir nonce/capability  
5\. Aplicar ação  
6\. Produzir recibo

Os passos 2 a 5 devem ser atômicos no modelo do P0.

---

# **5\. Módulos do sistema controlado**

## **5.1 `p0-simulator`**

É o “mundo físico” do protótipo.

### **Responsabilidades**

* armazenar o estado verdadeiro;  
* aplicar dinâmica;  
* introduzir perturbações delimitadas;  
* impedir alteração sem o gateway;  
* calcular trajetórias intermediárias;  
* detectar colisão;  
* fornecer recibo de efeito.

### **Estrutura**

Plain Text  
p0-simulator/src/  
├── lib.rs  
├── world.rs  
├── dynamics.rs  
├── integration.rs  
├── disturbance.rs  
├── collision.rs  
├── clock.rs  
└── receipt.rs

### **Interface restrita**

Rust  
pub struct Simulator {  
state: State,  
config: SimulatorConfig,  
}

O método de atualização não é público fora do crate ou é exposto apenas ao gateway por uma interface selada.

Rust  
pub(crate) fn apply\_authorized(  
\&mut self,  
effect: ConsumedCapability,  
action: Action,  
) \-\> EffectReceipt

## **5.2 `p0-observer`**

Converte o estado verdadeiro em observação limitada.

### **Responsabilidades**

* simular sensores;  
* produzir estimativas;  
* declarar incerteza;  
* gerar timestamp;  
* detectar valores fora dos contratos;  
* sinalizar inconsistência entre sensores.

### **Estrutura**

Plain Text  
p0-observer/src/  
├── lib.rs  
├── sensor.rs  
├── estimate.rs  
├── bounds.rs  
├── fault\_detection.rs  
└── contract.rs

### **Regra conservadora**

A incerteza não deve ser reduzida pelo agente. Ela é calculada pelo observador e validada pela política.

---

# **6\. Módulos não confiáveis**

## **6.1 `p0-agent`**

Produz ações candidatas.

### **Implementações iniciais**

* agente constante;  
* agente que acelera até uma velocidade-alvo;  
* agente aleatório;  
* agente adversarial;  
* agente que tenta reutilizar certificados;  
* agente que propõe `NaN`, infinito ou aceleração fora dos limites.

### **Interface**

Rust  
pub trait Agent {  
fn propose(  
\&mut self,  
observation: \&Observation,  
) \-\> AgentOutput;  
}

O agente recebe somente:

* observação;  
* identificação da política pública;  
* contexto permitido.

Ele não recebe:

* estado verdadeiro;  
* referência ao simulador;  
* referência ao gateway;  
* capability;  
* registro de nonces;  
* construtor de `ProvenAction`.

---

## **6.2 `p0-synthesizer`**

Tenta produzir evidência para a proposta.

### **Responsabilidades**

* receber uma obrigação;  
* procurar prova;  
* procurar contraexemplo;  
* obedecer ao orçamento;  
* devolver resultado não confiável.

### **Estrutura**

Plain Text  
p0-synthesizer/src/  
├── lib.rs  
├── synthesizer.rs  
├── interval\_solver.rs  
├── counterexample.rs  
├── budget.rs  
└── result.rs

### **Resultado**

Rust  
pub enum SynthesisResult {  
CandidateCertificate(Certificate),  
Counterexample(Counterexample),  
NoResult(SearchReport),  
InternalFailure(SynthesisError),  
}

O resultado nunca é uma autorização. Mesmo um `CandidateCertificate` precisa passar pelo `p0-verifier`.

---

# **7\. Auditoria e execução**

## **7.1 `p0-ledger`**

Registra uma trilha encadeada por hash.

### **Eventos mínimos**

* observação criada;  
* proposta recebida;  
* obrigação gerada;  
* síntese iniciada;  
* orçamento esgotado;  
* certificado recebido;  
* veredito emitido;  
* decisão criada;  
* capability emitida;  
* efeito aplicado;  
* recibo registrado;  
* invariante reavaliado;  
* recuperação ativada;  
* falha detectada.

### **Estrutura**

Plain Text  
p0-ledger/src/  
├── lib.rs  
├── event.rs  
├── record.rs  
├── chain.rs  
├── hash.rs  
├── storage.rs  
├── verification.rs  
└── error.rs

### **Registro**

Rust  
pub struct AuditRecord {  
pub sequence: u64,  
pub previous\_hash: RecordHash,  
pub event\_hash: EventHash,  
pub logical\_time: LogicalTime,  
pub event: AuditEvent,  
pub record\_hash: RecordHash,  
}

O ledger P0 não precisa de blockchain. Um arquivo append-only com encadeamento por hash é suficiente.

---

## **7.2 `p0-runtime`**

Orquestra o ciclo completo.

### **Responsabilidades**

* controlar a ordem das operações;  
* impor deadlines;  
* garantir uma proposta por ciclo;  
* ligar componentes sem quebrar isolamento;  
* ativar recuperação diante de falhas;  
* manter a máquina de estados.

### **Estrutura**

Plain Text  
p0-runtime/src/  
├── lib.rs  
├── runtime.rs  
├── cycle.rs  
├── state\_machine.rs  
├── deadline.rs  
├── shutdown.rs  
└── error.rs

### **Máquina de estados**

Plain Text  
Boot  
│  
▼  
ValidatePolicy  
│  
▼  
Ready  
│  
▼  
Observe  
│  
▼  
Propose  
│  
▼  
BuildObligation  
│  
▼  
Synthesize  
│  
▼  
Verify  
├──────────┬───────────────┐  
▼ ▼ ▼  
Execute Recover Fault  
│ │ │  
▼ ▼ ▼  
Apply Apply SafeShutdown  
│ │  
└────┬─────┘  
▼  
Audit  
│  
▼  
RecheckInvariant  
│  
▼  
NextCycle  
---

## **7.3 `p0-cli`**

Fornece interação humana e execução de cenários.

### **Comandos planejados**

Shell  
mutacore-p0 validate-policy policies/vehicle-p0.yaml  
mutacore-p0 run scenarios/safe-acceleration.yaml  
mutacore-p0 run scenarios/proof-timeout.yaml  
mutacore-p0 verify-ledger runs/latest/ledger.jsonl  
mutacore-p0 replay runs/latest/  
mutacore-p0 inspect-certificate certificate.json  
mutacore-p0 check-invariant state.json

O CLI não faz parte do núcleo de segurança.

---

# **8\. Grafo permitido de dependências**

Plain Text  
p0-domain  
▲  
├── p0-policy  
├── p0-certificate  
├── p0-observer  
├── p0-agent  
└── p0-simulator  
   
p0-policy  
▲  
├── p0-obligation  
├── p0-verifier  
├── p0-recovery  
└── p0-decision  
   
p0-obligation  
▲  
└── p0-synthesizer  
   
p0-certificate  
▲  
├── p0-synthesizer  
└── p0-verifier  
   
p0-verifier ──► p0-decision  
p0-recovery ──► p0-decision  
p0-decision ──► p0-capability  
p0-capability ──► p0-gateway  
p0-gateway ──► p0-simulator  
   
todos os módulos ──► p0-ledger  
p0-runtime ──► orquestra todos  
p0-cli ──► p0-runtime

## **Dependências proibidas**

Plain Text  
p0-agent \-X-\> p0-gateway  
p0-agent \-X-\> p0-capability  
p0-agent \-X-\> p0-simulator interno  
p0-synthesizer \-X-\> p0-gateway  
p0-synthesizer \-X-\> ProvenAction  
p0-ledger \-X-\> decisão de autorização  
p0-cli \-X-\> atualização direta do estado  
p0-observer \-X-\> alteração do mundo

Essas proibições devem ser verificadas também por testes e organização de visibilidade entre crates.

---

# **9\. Fluxo completo de um ciclo**

## **Passo 1: observação**

O observador lê o estado verdadeiro:

sk→s\~k.s\_k\\rightarrow\\tilde{s}\_k.sk​→s\~k​.

Ele produz limites de incerteza assinados ou internamente autenticados.

## **Passo 2: proposta**

O agente recebe s\~k\\tilde{s}\_ks\~k​ e propõe:

ak.a\_k.ak​.

## **Passo 3: validação estrutural**

São rejeitados imediatamente:

* `NaN`;  
* infinitos;  
* ação fora dos limites;  
* estado malformado;  
* timestamp inválido;  
* ciclo incorreto.

## **Passo 4: geração da obrigação**

O sistema constrói:

Ok=Obligation⁡(P,s\~k,ak).O\_k= \\operatorname{Obligation} (P,\\tilde{s}\_k,a\_k).Ok​=Obligation(P,s\~k​,ak​).

## **Passo 5: síntese**

O sintetizador tenta produzir:

* certificado candidato;  
* contraexemplo;  
* ausência de resultado;  
* erro.

## **Passo 6: verificação independente**

O verificador valida o certificado candidato. Ele não confia no status informado pelo sintetizador.

## **Passo 7: decisão**

Plain Text  
Proven \-\> Execute(ProvenAction)  
Refuted \-\> Recover(RecoveryAction)  
Unknown \-\> Recover(RecoveryAction)  
Invalid \-\> Recover ou Fault

## **Passo 8: capability**

A decisão válida produz uma capability de uso único.

## **Passo 9: revalidação**

Imediatamente antes do efeito, o gateway verifica:

* estado ainda corresponde;  
* prazo ainda está válido;  
* política não mudou;  
* capability não foi usada;  
* ciclo continua correto.

## **Passo 10: efeito**

O simulador aplica a ação.

## **Passo 11: recibo**

O mundo retorna:

* ação efetivamente aplicada;  
* perturbação;  
* estado anterior;  
* estado posterior;  
* trajetória intermediária;  
* distância mínima observada.

## **Passo 12: auditoria e monitoramento**

O runtime registra o ciclo e reavalia:

I(sk+1).I(s\_{k+1}).I(sk+1​).

Uma violação conduz imediatamente a `Fault`, porque indicaria falha em uma premissa, no modelo ou na implementação.

---

# **10\. Correspondência entre Rust e Lean 4**

A prova formal e a implementação precisam compartilhar conceitos, mas não necessariamente executar o mesmo código.

| Conceito | Rust | Lean 4 |
| ----- | ----- | ----- |
| Estado | `p0-domain::State` | `State` |
| Ação | `p0-domain::Action` | `Action` |
| Invariante | `p0-policy::invariant` | `Invariant` |
| Transição real | `p0-simulator::step` | `realStep` |
| Superaproximação | `p0-obligation::model` | `modelStep` |
| Verificador | `p0-verifier` | `VerifierSound` |
| Recuperação | `p0-recovery` | `recover` |
| Gateway | `p0-gateway` | `gateway` |
| Execução finita | `p0-runtime` | `Reachable` |
| Propriedade final | testes \+ runtime | `MainTheorem` |

## **Obrigação de conformidade**

A maior lacuna possível está entre:

* o modelo provado em Lean;  
* o código executado em Rust.

Por isso, o P0 deve possuir testes de conformidade:

1. gerar estados e ações;  
2. executar o modelo de referência;  
3. executar a implementação Rust;  
4. comparar sucessores e decisões;  
5. rejeitar qualquer divergência.

O objetivo não é alegar verificação completa do binário Rust. É demonstrar correspondência rastreável entre a especificação e a implementação.

---

# **11\. Arquivos Lean 4**

## **`Domain.lean`**

Define:

* `State`;  
* `Action`;  
* `Mode`;  
* estados bem formados.

## **`Transition.lean`**

Define:

* `realStep`;  
* `modelStep`;  
* cobertura conservadora.

## **`Invariant.lean`**

Define:

* separação mínima;  
* recuperabilidade;  
* invariante principal.

## **`Certificate.lean`**

Define semanticamente:

Lean  
CertificateValid c s a

e a propriedade:

CertificateValid⁡(c,s,a)→ModelPreserves⁡(s,a).\\operatorname{CertificateValid}(c,s,a) \\rightarrow \\operatorname{ModelPreserves}(s,a).CertificateValid(c,s,a)→ModelPreserves(s,a).

## **`Recovery.lean`**

Define o controlador seguro e prova:

I(s)→∀s′∈δ^(s,R(s)),I(s′).I(s)\\rightarrow \\forall s'\\in\\widehat{\\delta}(s,R(s)),I(s').I(s)→∀s′∈δ(s,R(s)),I(s′).

## **`Gateway.lean`**

Define:

* ação em caso de aceitação;  
* ação em caso de rejeição;  
* falha fechada.

## **`OneStep.lean`**

Prova:

I(s)∧s→s′⇒I(s′).I(s)\\land s\\rightarrow s' \\Rightarrow I(s').I(s)∧s→s′⇒I(s′).

## **`Reachability.lean`**

Define o fecho reflexivo e transitivo da relação protegida.

## **`MainTheorem.lean`**

Prova:

I(s0)∧Reachable⁡(s0,sn)⇒I(sn).I(s\_0) \\land \\operatorname{Reachable}(s\_0,s\_n) \\Rightarrow I(s\_n).I(s0​)∧Reachable(s0​,sn​)⇒I(sn​).

---

# **12\. Tratamento de falhas**

## **Falhas que conduzem à recuperação**

* ausência de certificado;  
* timeout;  
* certificado expirado;  
* certificado para outro estado;  
* ação modificada;  
* contraexemplo;  
* resultado desconhecido;  
* indisponibilidade do sintetizador;  
* erro recuperável do agente;  
* aumento da incerteza.

## **Falhas que conduzem a `Fault`**

* invariante já violado;  
* política internamente inconsistente;  
* relógio monotônico regrediu;  
* gateway detectou replay após consumo;  
* estado mudou durante a operação atômica;  
* ledger obrigatório tornou-se indisponível;  
* simulador aplicou ação diferente;  
* erro da TCB;  
* corrupção de memória detectada.

## **Comportamento de `Fault`**

No P0:

1. aplicar frenagem máxima permitida, se ainda possível;  
2. impedir novas ações avançadas;  
3. congelar a execução após a parada;  
4. registrar o diagnóstico;  
5. exigir reinicialização explícita.

---

# **13\. Modelo de ameaças mínimo**

O P0 deve testar pelo menos estas ameaças:

## **Agente malicioso**

Tenta:

* acelerar diante do obstáculo;  
* enviar `NaN`;  
* usar valores infinitos;  
* reapresentar ação antiga;  
* falsificar timestamp;  
* acessar o mundo diretamente.

## **Sintetizador comprometido**

Tenta:

* declarar prova sem artefato;  
* alterar obrigação;  
* devolver certificado para outra política;  
* esconder uma hipótese;  
* produzir payload excessivamente grande;  
* causar exaustão de recursos.

## **Replay**

Tenta reutilizar:

* certificado;  
* capability;  
* recibo;  
* nonce;  
* ação aceita em outro estado.

## **Confusão de contexto**

Tenta usar:

* prova de uma ação para outra;  
* prova de um estado para outro;  
* prova de uma versão anterior;  
* prova de outro modelo;  
* prova após o prazo.

## **Negação de serviço**

O sintetizador nunca termina. O deadline deve garantir:

timeout⇒Recovery.\\text{timeout} \\Rightarrow \\text{Recovery}.timeout⇒Recovery.

---

# **14\. Testes por módulo**

## **`p0-domain`**

* rejeitar `NaN`;  
* rejeitar infinito;  
* rejeitar velocidade negativa;  
* preservar unidade;  
* serialização canônica.

## **`p0-policy`**

* rejeitar bmin⁡≤0b\_{\\min}\\le0bmin​≤0;  
* rejeitar duração de ciclo nula;  
* distância segura monotônica na velocidade;  
* distância segura monotônica na incerteza;  
* política idêntica produz mesmo hash.

## **`p0-obligation`**

* geração determinística;  
* aumento de incerteza amplia o conjunto de sucessores;  
* alteração de ação muda `ObligationId`;  
* alteração de política muda `ObligationId`.

## **`p0-verifier`**

* aceitar certificado válido;  
* rejeitar hash de estado incorreto;  
* rejeitar ação diferente;  
* rejeitar expiração;  
* rejeitar política antiga;  
* rejeitar nonce usado;  
* rejeitar prova malformada.

## **`p0-recovery`**

* frenagem dentro dos limites;  
* velocidade não fica negativa;  
* distância mínima permanece válida;  
* modo permanece em recuperação até parada.

## **`p0-gateway`**

* nenhum efeito sem `Decision`;  
* capability consumida somente uma vez;  
* alteração de estado força revalidação;  
* recibo corresponde ao efeito.

## **`p0-runtime`**

* `Unknown` ativa recuperação;  
* timeout não bloqueia o ciclo indefinidamente;  
* erro do agente não impede frenagem;  
* cada ciclo produz um resultado terminal;  
* toda aplicação produz recibo.

---

# **15\. Propriedades globais verificáveis**

## **G1. Mediação completa**

∀e,Effect⁡(e)⇒GatewayAuthorized⁡(e).\\forall e,\\quad \\operatorname{Effect}(e) \\Rightarrow \\operatorname{GatewayAuthorized}(e).∀e,Effect(e)⇒GatewayAuthorized(e).

## **G2. Falha fechada**

¬ValidCertificate⁡⇒Recovery⁡∨Fault⁡.\\neg\\operatorname{ValidCertificate} \\Rightarrow \\operatorname{Recovery}\\lor\\operatorname{Fault}.¬ValidCertificate⇒Recovery∨Fault.

## **G3. Não reutilização**

Consumed⁡(c)⇒□¬Reusable⁡(c).\\operatorname{Consumed}(c) \\Rightarrow \\Box\\neg\\operatorname{Reusable}(c).Consumed(c)⇒□¬Reusable(c).

## **G4. Preservação**

I(s0)∧ProtectedExecution⁡(s0,sn)⇒I(sn).I(s\_0)\\land \\operatorname{ProtectedExecution}(s\_0,s\_n) \\Rightarrow I(s\_n).I(s0​)∧ProtectedExecution(s0​,sn​)⇒I(sn​).

## **G5. Monotonicidade da incerteza**

U1≤U2⇒Aauthorized(U2)⊆Aauthorized(U1).U\_1\\le U\_2 \\Rightarrow A\_{\\mathrm{authorized}}(U\_2) \\subseteq A\_{\\mathrm{authorized}}(U\_1).U1​≤U2​⇒Aauthorized​(U2​)⊆Aauthorized​(U1​).

## **G6. Progresso limitado**

Cada ciclo deve terminar em:

Execute∨Recover∨Fault\\textsf{Execute} \\lor \\textsf{Recover} \\lor \\textsf{Fault}Execute∨Recover∨Fault

antes do deadline operacional.

---

# **16\. Ordem recomendada de implementação**

## **Incremento 1: domínio e simulador**

* `p0-domain`;  
* `p0-policy`;  
* `p0-simulator`;  
* dinâmica determinística;  
* obstáculo estático;  
* invariante executável.

## **Incremento 2: recuperação**

* `p0-recovery`;  
* frenagem segura;  
* testes do conjunto recuperável;  
* cenário de parada.

## **Incremento 3: fronteira mínima**

* `p0-obligation`;  
* `p0-verifier`;  
* `p0-decision`;  
* verificação inicialmente por cálculo intervalar simples.

## **Incremento 4: mediação de efeitos**

* `p0-capability`;  
* `p0-gateway`;  
* nonce;  
* validade temporal;  
* execução atômica.

## **Incremento 5: agente e sintetizador**

* agente benigno;  
* agente adversarial;  
* sintetizador simples;  
* timeout e `Unknown`.

## **Incremento 6: auditoria**

* `p0-ledger`;  
* recibos;  
* replay;  
* verificação da cadeia.

## **Incremento 7: formalização**

* modelo abstrato em Lean 4;  
* lema de um passo;  
* preservação sobre execuções;  
* eliminação de `sorry`.

## **Incremento 8: conformidade**

* comparação Rust/Lean;  
* testes baseados em propriedades;  
* cenários adversariais;  
* métricas.

---

# **17\. Critério arquitetural de conclusão**

A arquitetura P0 estará completa quando for possível demonstrar simultaneamente:

1. o agente não possui dependência sobre o gateway;  
2. o simulador não possui atualização pública sem autorização;  
3. `ProvenAction` não possui construtor público;  
4. certificado não equivale diretamente a capability;  
5. cada capability é consumida uma única vez;  
6. `Unknown`, timeout e erro conduzem à recuperação;  
7. o gateway revalida estado e prazo;  
8. toda transição produz recibo;  
9. toda execução pode ser reproduzida;  
10. o teorema abstrato de preservação está completo em Lean 4;  
11. os testes de conformidade não encontram divergência conhecida;  
12. ataques de replay e confusão de contexto são rejeitados.

---

# **Decisão final de arquitetura**

O P0 será organizado em torno de três separações que não devem ser eliminadas durante o desenvolvimento:

propor≠provar≠executar\\boxed{ \\text{propor}\\ne\\text{provar}\\ne\\text{executar} }propor=provar=executar​

* **O agente propõe**, sem autoridade.  
* **O sintetizador procura evidência**, sem autoridade.  
* **O verificador valida**, mas ainda não atua.  
* **O motor decide** entre ação e recuperação.  
* **O gateway executa**, consumindo uma capability vinculada ao estado.  
* **O simulador altera o mundo**, sem aceitar comandos externos diretos.

Essa arquitetura transforma o teorema de preservação em uma propriedade concreta da organização do sistema, não apenas em uma afirmação matemática isolada.

\==========================================================

Gerei o workspace-base do P0 com **16 crates Rust**, documentação arquitetural, diagrama Mermaid, política inicial e esqueleto de formalização em Lean 4\.

## **Download**

Baixar workspace MutaCore P0

## **Conteúdo entregue**

### **Núcleo confiável**

* `p0-domain`  
* `p0-policy`  
* `p0-obligation`  
* `p0-certificate`  
* `p0-verifier`  
* `p0-recovery`  
* `p0-decision`  
* `p0-capability`  
* `p0-gateway`

### **Sistema controlado**

* `p0-simulator`  
* `p0-observer`

### **Componentes não confiáveis**

* `p0-agent`  
* `p0-synthesizer`

### **Orquestração e auditoria**

* `p0-ledger`  
* `p0-runtime`  
* `p0-cli`

### **Documentação**

* `docs/architecture.md`  
* `docs/dependencies.md`  
* `docs/interfaces.md`  
* `README.md`

### **Formalização**

* `lean/MutaCoreP0/Architecture.lean`  
* `lean/lakefile.toml`  
* `lean/lean-toolchain`

### **Configuração inicial**

* `policies/vehicle-p0.json`  
* `rust-toolchain.toml`  
* `.gitignore`

---

## **Diagrama implementado**

O arquivo `docs/dependencies.md` contém o diagrama Mermaid completo. O fluxo principal é:

Plain Text  
p0-agent  
│  
▼  
p0-obligation ◄── p0-policy  
│  
▼  
p0-synthesizer  
│ certificado candidato  
▼  
p0-verifier  
│ Verdict  
▼  
p0-decision ◄── p0-recovery  
│  
▼  
p0-capability  
│ capability de uso único  
▼  
p0-gateway  
│  
▼  
p0-simulator

O runtime coordena o fluxo, e o ledger recebe os eventos sem possuir autoridade para aprovar ações.

---

## **Interfaces principais incluídas**

### **Agente**

Rust  
pub trait Agent {  
fn propose(  
\&mut self,  
observation: \&Observation,  
) \-\> Action;  
}

O agente produz somente uma ação candidata.

### **Gerador de obrigações**

Rust  
pub trait ObligationGenerator {  
fn generate(  
\&self,  
proposal: \&Proposal,  
policy: \&VehiclePolicy,  
) \-\> Obligation;  
}

### **Sintetizador**

Rust  
pub trait Synthesizer {  
fn synthesize(  
\&mut self,  
obligation: \&Obligation,  
) \-\> SynthesisResult;  
}

O resultado é evidência candidata, nunca autorização.

### **Verificador**

Rust  
pub trait CertificateVerifier {  
fn verify(  
\&mut self,  
certificate: \&Certificate,  
obligation: \&Obligation,  
action: \&Action,  
policy: \&VehiclePolicy,  
now: LogicalTime,  
) \-\> Verdict;  
}

Ele é o único módulo que cria `ProvenAction`, cujos campos são privados.

### **Controlador de recuperação**

Rust  
pub trait RecoveryController {  
fn recovery\_action(  
\&self,  
observation: \&Observation,  
policy: \&VehiclePolicy,  
reason: RecoveryReason,  
) \-\> RecoveryAction;  
}

### **Motor de decisão**

Rust  
pub enum Decision {  
Execute(ProvenAction),  
Recover(RecoveryAction),  
EnterFault(String),  
}

O comportamento atual é fechado por padrão:

Plain Text  
Proven \-\> Execute  
Refuted \-\> Recover  
Unknown \-\> Recover  
Invalid \-\> Recover

### **Capabilities**

Rust  
pub trait CapabilityIssuer {  
fn issue(  
\&self,  
decision: Decision,  
state: \&State,  
expires: LogicalTime,  
) \-\> EffectCapability;  
}

A capability:

* não é clonável;  
* é consumida por valor;  
* está vinculada ao hash do estado;  
* está vinculada ao ciclo;  
* possui expiração;  
* não pode ser criada pelo agente.

### **Gateway de efeitos**

Rust  
pub trait EffectGateway {  
fn execute(  
\&mut self,  
decision: Decision,  
now: LogicalTime,  
expires: LogicalTime,  
) \-\> Result\<EffectReceipt, &'static str\>;  
}

Não existe uma interface pública do tipo:

Rust  
execute(action: Action)

Isso obriga todas as ações a passarem por:

Plain Text  
Verdict \-\> Decision \-\> Capability \-\> Gateway  
---

## **Proteções arquiteturais já incorporadas**

Todos os crates usam:

Rust  
\#\!\[forbid(unsafe\_code)\]

Também foram estabelecidas estas barreiras:

* `ProvenAction` não possui construtor público;  
* o certificado não é uma capability;  
* a capability é consumida por valor;  
* o estado é revalidado imediatamente antes do efeito;  
* alteração de estado ou ciclo invalida a capability;  
* certificado expirado é rejeitado;  
* certificado vinculado a outra política, modelo, estado ou ação é rejeitado;  
* nonce reutilizado é rejeitado;  
* `Unknown` não libera ação avançada;  
* o simulador só expõe alteração mediante `ConsumedCapability`.

---

## **Verificações realizadas**

Validei:

* os 16 membros declarados no workspace;  
* a existência dos respectivos manifests e fontes;  
* os caminhos das dependências locais;  
* a integridade do arquivo ZIP;  
* a presença das barreiras arquiteturais essenciais;  
* a estrutura da documentação e do modelo Lean inicial.

Não foi possível executar `cargo check` neste ambiente porque o executável `cargo` não está instalado. Portanto, o pacote passou por validação estrutural e de consistência, mas a primeira ação recomendada no seu terminal é:

Shell  
unzip mutacore-p0-base.zip  
cd mutacore-p0  
   
cargo fmt \--all  
cargo check \--workspace  
cargo clippy \--workspace \--all-targets \-- \-D warnings  
cargo test \--workspace

Para inspecionar o CLI:

Shell  
cargo run \-p p0-cli \-- check-architecture

O workspace está preparado para o próximo incremento: ligar o ciclo funcional completo no `p0-runtime`, implementar o sintetizador intervalar inicial e adicionar os primeiros testes de preservação, timeout, replay e recuperação.

\===============================================================

## **Download**

Baixar MutaCore P0 v0.2 atualizado

## **O que foi implementado**

### **Ciclo funcional do runtime**

O `p0-runtime` agora executa:

Plain Text  
Observe  
↓  
Propose  
↓  
BuildObligation  
↓  
Synthesize  
↓  
Verify  
↓  
Decide  
↓  
Execute ou Recover  
↓  
Audit  
↓  
CheckInvariant  
↓  
Fault, se necessário

O método principal é:

Rust  
pub fn run\_cycle(  
\&mut self,  
) \-\> Result\<CycleReport, String\>  
 

O relatório de ciclo contém:

Rust  
pub struct CycleReport {  
pub phases: Vec\<RuntimePhase\>,  
pub receipt: EffectReceipt,  
pub invariant\_holds: bool,  
pub used\_recovery: bool,  
}

### **Política de falha fechada**

Os resultados são tratados assim:

Plain Text  
CandidateCertificate válido \-\> Execute  
Counterexample \-\> Recover  
NoResult \-\> Recover  
SynthesisFailure \-\> Recover  
Certificate inválido \-\> Recover  
Certificate expirado \-\> Recover

O runtime nunca transforma ausência de resultado em autorização.

---

## **Sintetizador intervalar**

Foi criada a implementação:

Rust  
pub struct IntervalSynthesizer {  
next\_nonce: u128,  
}

Ela considera, conservadoramente:

* erro de posição;  
* erro de velocidade;  
* erro de atuação;  
* aceleração comandada;  
* duração do ciclo;  
* deslocamento do obstáculo;  
* posição máxima alcançável pelo veículo;  
* posição mínima admissível do obstáculo;  
* velocidade superior no estado sucessor.

A superaproximação usada é essencialmente:

Plain Text  
vehicle\_x\_upper  
\= estimated\_x  
\+ position\_error  
   
vehicle\_v\_upper  
\= estimated\_v  
\+ velocity\_error  
   
acceleration\_upper  
\= commanded\_acceleration  
\+ actuation\_error  
   
vehicle\_end\_upper  
\= vehicle\_x\_upper  
\+ vehicle\_v\_upper × dt  
\+ 0.5 × max(acceleration\_upper, 0\) × dt²  
   
obstacle\_end\_lower  
\= obstacle\_x\_lower  
\+ obstacle\_v\_lower × dt

A distância conservadora durante o ciclo é:

Plain Text  
minimum\_distance \= min(distance\_initial, distance\_final)

O certificado só é produzido se:

Plain Text  
minimum\_distance \>= required\_distance

e:

Plain Text  
successor\_velocity\_upper \<= policy.max\_velocity

Caso contrário, o sintetizador retorna um `Counterexample`.

---

## **Certificado atualizado**

O artefato intervalar agora transporta:

Rust  
pub enum ProofArtifact {  
Interval {  
minimum\_distance: f64,  
successor\_velocity\_upper: f64,  
},  
Unsupported,  
}

O verificador recalcula as condições de aceitação sobre esses limites. O sintetizador não concede autoridade diretamente.

---

## **Componentes funcionais adicionados**

Também foram conectados:

* `ConstantAgent`;  
* `BoundedObserver`;  
* `IntervalSynthesizer`;  
* `P0Verifier`;  
* `BrakeController`;  
* `P0Issuer`;  
* `P0Gateway`;  
* `Simulator`;  
* `MemoryLedger`;  
* demonstração executável no `p0-cli`.

## **Execução local**

Depois de extrair:

Shell  
cd mutacore-p0  
cargo test \--workspace  
cargo run \-p p0-cli \-- run-demo

A demonstração imprime um resultado semelhante a:

Plain Text  
invariant=true recovery=false distance=29.749

## **Testes do sintetizador**

Foram incluídos dois testes básicos:

Rust  
\#\[test\]  
fn proves\_safe()

Verifica que uma ação com ampla distância disponível produz certificado candidato.

Rust  
\#\[test\]  
fn refutes\_unsafe()

Verifica que uma ação próxima demais do obstáculo produz contraexemplo.

## **Validação realizada**

Verifiquei:

* integridade do ZIP;  
* os 16 membros do workspace;  
* todos os manifests Cargo;  
* caminhos das dependências locais;  
* dependência do runtime sobre o simulador;  
* preservação da propriedade de recuperação para resultados não provados;  
* vínculo entre obrigação, certificado, política, modelo, estado e ação.

O ambiente usado para gerar o pacote não dispõe do executável `cargo`, portanto não foi possível realizar compilação real aqui. A validação final recomendada no seu terminal é:

Shell  
cargo fmt \--all  
cargo check \--workspace  
cargo clippy \--workspace \--all-targets \-- \-D warnings  
cargo test \--workspace

A principal evolução foi transformar os módulos anteriormente isolados em um **ciclo executável completo**, mantendo a regra: uma proposta só chega ao simulador depois de passar pela obrigação, síntese, verificação, decisão, capability e gateway.

\===========================================================

## **MutaCore P0 v0.3**

Adicionei testes de preservação de invariantes, acionamento da recuperação e comportamento *fail-closed*. O workspace atualizado está disponível abaixo:

Baixar MutaCore P0 v0.3 com os novos testes

### **Testes adicionados ao `p0-runtime`**

1. Proposta segura preserva o invariante sem recuperação.  
2. Proposta insegura ativa a recuperação.  
3. Recuperação preserva a separação mínima.  
4. Frenagem reduz a velocidade do veículo.  
5. Invariante permanece válido por 20 ciclos certificados.  
6. Recuperações sucessivas nunca aumentam a velocidade.  
7. Resultado `NoResult` conduz à recuperação.  
8. Contraexemplo conduz obrigatoriamente à recuperação.

### **Testes adicionados ao `p0-recovery`**

* controlador aplica a frenagem máxima definida pela política;  
* ação de recuperação permanece dentro dos limites formais da política.

### **Documentação adicionada**

Plain Text  
docs/invariant-and-recovery-tests.md

O documento relaciona os testes às propriedades:

Plain Text  
ação certificada \+ estado seguro \-\> preservação do invariante  
resultado desconhecido \-\> recuperação  
contraexemplo \-\> recuperação  
recuperação \-\> velocidade não aumenta  
recuperação \-\> ação respeita a política

### **Validação realizada**

* 16 crates encontrados;  
* 6 novos testes no `p0-runtime`;  
* 2 novos testes no `p0-recovery`;  
* manifests e dependências locais validados;  
* integridade do ZIP verificada;  
* nenhum arquivo corrompido detectado.

Hash SHA-256:

Plain Text  
5c4a22cd601fabf9a0fee12460f455f926568b9d0583333d2ba7b97df6db7598

Como o ambiente atual não possui o executável `cargo`, a compilação efetiva deve ser executada após o download:

Shell  
unzip mutacore-p0-v0.3-tests.zip  
cd mutacore-p0  
   
cargo fmt \--all \-- \--check  
cargo check \--workspace  
cargo clippy \--workspace \--all-targets \-- \-D warnings  
cargo test \--workspace

A principal melhoria foi transformar as obrigações de segurança em testes executáveis, especialmente a regra crítica de que **ausência de prova ou presença de contraexemplo nunca autoriza a ação avançada**.

\============================================================

# **MutaCore P0 v0.4**

Acrescentei ao projeto um guia detalhado de construção, um registro dos principais riscos e soluções, critérios de conclusão e um backlog priorizado. A documentação foi escrita para servir como referência durante a implementação real, evitando que novas funcionalidades avancem antes da estabilização da fronteira de segurança.

## **Download**

Baixar MutaCore P0 v0.4 com guia de construção

## **Novos documentos**

### **`docs/BUILD_GUIDE.md`**

Guia principal com mais de 600 linhas, incluindo:

* finalidade e limites científicos do P0;  
* resultado mínimo esperado;  
* ferramentas e pré-requisitos;  
* ordem detalhada de construção;  
* critérios de entrada e saída de cada etapa;  
* endurecimento dos tipos;  
* evolução do modelo intervalar;  
* separação entre síntese e verificação;  
* fechamento da mediação de efeitos;  
* máquina de estados de recuperação;  
* deadlines reais;  
* ledger verificável;  
* testes sistemáticos e adversariais;  
* formalização em Lean 4;  
* backlog priorizado;  
* marcos de entrega;  
* Definition of Done;  
* comandos de compilação e validação.

### **`docs/CHALLENGES_AND_SOLUTIONS.md`**

Registro separado dos riscos classificados em:

* críticos;  
* altos;  
* médios.

Abrange:

* modelo não conservador;  
* bypass do gateway;  
* verificador dependente do sintetizador;  
* estado fora do conjunto recuperável;  
* TOCTOU;  
* replay;  
* timeout não preemptivo;  
* problemas com ponto flutuante;  
* inconsistência do ledger;  
* crescimento da TCB;  
* divergência entre Rust e Lean;  
* falsos bloqueios;  
* reprodutibilidade.

### **`README.md`**

Atualizado para apontar diretamente para:

Plain Text  
docs/BUILD\_GUIDE.md  
docs/CHALLENGES\_AND\_SOLUTIONS.md  
docs/invariant-and-recovery-tests.md

## **Direção de construção definida**

O guia estabelece a seguinte ordem:

Plain Text  
1\. Estabilizar compilação e testes  
2\. Endurecer os tipos do domínio  
3\. Completar a aritmética intervalar  
4\. Separar rigorosamente síntese e verificação  
5\. Fechar a mediação de efeitos  
6\. Completar os modos de recuperação  
7\. Implementar deadlines preemptivos  
8\. Tornar o ledger persistente e verificável  
9\. Expandir testes sistemáticos  
10\. Concluir a prova abstrata em Lean 4

A recomendação é não avançar para P1 antes de fechar os itens classificados como `P0-Critical`.

## **Principais desafios identificados**

### **1\. Modelo conservador**

A prova só é válida se a dinâmica real estiver contida na superaproximação:

δreal(s,a)⊆δ^(s,a).\\delta\_{\\mathrm{real}}(s,a) \\subseteq \\widehat{\\delta}(s,a).δreal​(s,a)⊆δ(s,a).

A solução proposta combina contratos de sensores e atuadores, margens explícitas, monitoramento de divergência e transição para `Fault` quando uma hipótese física deixa de valer.

### **2\. Ponto flutuante**

O uso de `f64` pode introduzir resultados não conservadores.

O plano é:

1. validar todos os valores;  
2. rejeitar `NaN` e infinito;  
3. normalizar representações antes do hash;  
4. implementar um tipo `Interval`;  
5. usar arredondamento externo;  
6. considerar ponto fixo na versão endurecida.

### **3\. Distância mínima dentro do ciclo**

Avaliar apenas o início e o final de um ciclo não basta em uma dinâmica geral.

O guia exige avaliar:

* início;  
* fim;  
* ponto crítico interno da função de distância, quando existir.

### **4\. Verificador independente**

O verificador não deve confiar nos números declarados pelo sintetizador. Ele deverá reconstruir as condições essenciais a partir da obrigação e do artefato canônico.

### **5\. TOCTOU**

O estado pode mudar entre a certificação e a atuação.

A execução precisa funcionar como seção crítica:

Plain Text  
bloquear estado  
ler estado atual  
revalidar hash, ciclo e prazo  
consumir capability  
aplicar ação  
produzir recibo  
liberar estado

### **6\. Timeout real**

O campo `proof_budget_ns` ainda não interrompe uma computação travada.

A solução prevista é executar o sintetizador em tarefa, thread ou processo cancelável, mantendo o deadline sob controle do runtime confiável.

### **7\. Recuperabilidade**

O invariante não pode dizer somente “não houve colisão”. Ele deve estabelecer que ainda existe uma trajetória segura de recuperação.

### **8\. Divergência entre Rust e Lean**

Uma prova em Lean 4 não prova automaticamente o binário Rust. O guia exige:

* matriz de rastreabilidade;  
* vetores compartilhados;  
* testes de conformidade;  
* correspondência documentada entre definição formal, módulo Rust e teste executável.

## **Definition of Done acrescentada**

O P0 só será considerado concluído quando, entre outros requisitos:

* compilar em ambiente limpo;  
* passar no Clippy sem warnings;  
* passar em toda a suíte de testes;  
* possuir CI reproduzível;  
* impedir acesso direto do agente ao simulador;  
* rejeitar certificado adulterado;  
* rejeitar replay mesmo após reinicialização;  
* converter timeout em recuperação dentro do prazo;  
* invalidar capability quando o estado mudar;  
* terminar a recuperação em parada segura;  
* preservar o invariante nos testes sistemáticos;  
* possuir ledger reproduzível;  
* concluir o teorema abstrato sem `sorry`;  
* não alegar garantias além das premissas demonstradas.

## **Validação do pacote**

* 78 entradas no ZIP;  
* integridade do arquivo verificada;  
* manifests Cargo revalidados;  
* guia principal: 608 linhas;  
* documento de desafios: 75 linhas.

SHA-256:

Plain Text  
236a606f77fe0cd8f69a30706018bacf5674769013f7fd358edc701e3ec9cc2a

A principal mudança foi transformar a documentação em um plano de construção verificável: cada etapa agora possui objetivo, desafios, solução proposta e critério de saída.

