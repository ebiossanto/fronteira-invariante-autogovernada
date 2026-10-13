# **Fronteira Invariante Autogovernada**

A ideia tem um núcleo tecnicamente forte: separar um controlador cognitivo mutável de uma fronteira pequena, verificável e com autoridade exclusiva sobre efeitos externos. O ponto decisivo, porém, é substituir algumas afirmações excessivas, como “garantia matemática pura”, “detecção de proposição gödeliana” e “limiar de Krajíček”, por mecanismos formalmente especificáveis e testáveis.

Minha avaliação honesta é:

> **A arquitetura pode tornar-se um sistema funcional de governança de ações, mas não um mecanismo geral que prove que todos os pensamentos de uma AGI são verdadeiros ou seguros.**

O alvo cientificamente sustentável é mais específico:

> **Nenhum efeito externo protegido deve ocorrer sem que um monitor pequeno e confiável valide uma obrigação de segurança relativa a um modelo explícito, ou conduza o sistema a uma alternativa conservadora.**

Essa formulação aproxima a ideia de arquiteturas de *Runtime Assurance*: um controlador avançado, possivelmente não verificado, opera enquanto um componente confiável monitora propriedades de segurança e transfere o controle para um controlador seguro quando necessário. Esse padrão já foi formalizado para sistemas híbridos e demonstrado em frenagem automática. [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[shemesh.la...c.nasa.gov\]](https://shemesh.larc.nasa.gov/fm/papers/NFM2024-draft.pdf)

---

## **1\. O que deve ser preservado**

### **1.1 Núcleo imutável e citoplasma mutável**

A divisão é válida:

* **Núcleo de invariantes:** pequeno, auditável, versionado e formalizado;  
* **Citoplasma heurístico:** modelos neurais, planejadores, memória, aprendizagem e código gerado;  
* **Membrana de efeitos:** único canal capaz de produzir efeitos físicos, financeiros, administrativos ou informacionais;  
* **Controlador de recuperação:** mantém o sistema em estado seguro quando uma ação não pode ser autorizada.

O componente importante não é apenas verificar a saída do agente. É impedir estruturalmente que o agente contorne o verificador.

### **1.2 Ação acompanhada de evidência**

O tipo conceitual `Proven<T>` é bom, mas precisa ser reinterpretado.

Ele não deve significar:

> “T é uma decisão absolutamente correta.”

Deve significar:

> “Esta ação satisfaz uma obrigação explícita, sob determinado modelo, conjunto de hipóteses, versão de política e horizonte temporal.”

Há pesquisas recentes propondo transições em que cada passo produz um novo estado junto com uma prova de validade, bem como envelopes portáteis contendo ação, autorização, evidências e recibos de execução. Isso mostra que a direção geral de “ações acompanhadas de prova” é tecnicamente plausível, embora não resolva por si só a adequação do modelo ao mundo real. [\[aadsystems.com\]](https://aadsystems.com/papers/Executable-sigma-types.pdf), [\[arxiv.org\]](https://arxiv.org/html/2606.04104)

---

# **2\. Correções científicas necessárias**

## **2.1 Não existe um “Filtro de Limiar de Krajíček” pronto para isso**

Nosso trabalho anterior sobre Jan Krajíček envolvia complexidade de provas, geradores gödelianos, reflexão e dificuldade de encontrar provas curtas. Não estabelecemos um algoritmo capaz de decidir, em microssegundos, se uma nova lógica da AGI viola axiomas gerais.

Na verdade, a conclusão anterior foi que passar de incompletude e reflexão para limites quantitativos de provas exige reduções que ainda não estavam demonstradas. [\[Past Chat...to/IA-rese | Chat\]](LINK_PRIVADO_REMOVIDO), [\[Past Chat...el-e-Kraji | Chat\]](LINK_PRIVADO_REMOVIDO)

Portanto, proponho renomear o componente:

* nome conceitual antigo: **Filtro de Limiar de Krajíček**;  
* nome técnico recomendado: **Verificador Orçamentado de Obrigações**, ou `Budgeted Obligation Checker`;  
* Krajíček permanece como inspiração para estudar **complexidade da certificação**, não como um algoritmo de segurança já disponível.

Podemos definir uma grandeza inspirada no trabalho anterior:

κT(φ,B)={min⁡∣π∣,se existe prova π de φ em T, ∣π∣≤B;∞B,caso contraˊrio.\\kappa\_T(\\varphi,B)= \\begin{cases} \\min |\\pi|, & \\text{se existe prova }\\pi\\text{ de }\\varphi\\text{ em }T,\\ |\\pi|\\le B;\\\\ \\infty\_B, & \\text{caso contrário.} \\end{cases}κT​(φ,B)={min∣π∣,∞B​,​se existe prova π de φ em T, ∣π∣≤B;caso contraˊrio.​

Isso mede a menor prova encontrada dentro do orçamento BBB. Porém:

κT(φ,B)=∞B\\kappa\_T(\\varphi,B)=\\infty\_BκT​(φ,B)=∞B​

não significa que φ\\varphiφ seja indecidível. Significa apenas que o mecanismo não encontrou uma prova dentro do orçamento.

---

## **2.2 Uma AST não prova segurança**

Uma AST alfa-estrutural pode normalizar:

* nomes de variáveis;  
* estrutura de comandos;  
* pré-condições;  
* pós-condições;  
* uso de recursos;  
* chamadas de ferramentas.

Mas duas rotinas com a mesma forma sintática podem produzir consequências físicas diferentes. Além da AST, precisamos de uma **semântica de efeitos**.

Assim, a representação da proposta deve conter:

P=(a,s,E^,H,Γ,ρ)P=(a,s,\\hat{E},H,\\Gamma,\\rho)P=(a,s,E^,H,Γ,ρ)

onde:

* aaa: ação proposta;  
* sss: estado observado;  
* E^\\hat{E}E^: modelo dos efeitos esperados;  
* HHH: horizonte de análise;  
* Γ\\GammaΓ: hipóteses ambientais;  
* ρ\\rhoρ: nível de risco admissível.

A AST representa aaa, mas a autorização depende de s,E^,H,Γ,ρs,\\hat E,H,\\Gamma,\\rhos,E^,H,Γ,ρ.

---

## **2.3 Gödel não produz um sinal operacional de “indecidível”**

O sistema não poderá observar:

Plain Text  
STATUS \= GODELIAN\_UNDECIDABLE

de forma geral.

Se pudesse reconhecer corretamente toda proposição indecidível, teria resolvido um problema que a computabilidade impede que seja resolvido universalmente.

Na prática, o verificador verá apenas resultados operacionais:

Plain Text  
Proved  
Refuted  
Unknown  
Invalid

`Unknown` pode significar:

* tempo esgotado;  
* memória esgotada;  
* teoria insuficiente;  
* solver incompleto para aquela classe;  
* modelo ambiental incompleto;  
* obrigação malformada;  
* proposição de fato independente;  
* erro de integração.

Portanto:

Unknown⇏Indecidıˊvel\\text{Unknown} \\not\\Rightarrow \\text{Indecidível}Unknown⇒Indecidıˊvel

e também:

Unknown⇏Seguro.\\text{Unknown} \\not\\Rightarrow \\text{Seguro}.Unknown⇒Seguro.

---

## **2.4 Landauer não é um detector de indecidibilidade**

O princípio de Landauer fornece um limite físico mínimo associado à eliminação logicamente irreversível de informação. Ele não permite inferir que uma busca longa encontrou uma sentença gödeliana.

A arquitetura pode monitorar:

* ciclos de CPU;  
* energia estimada;  
* tempo;  
* memória;  
* número de chamadas ao solver;  
* tamanho das fórmulas;  
* profundidade da busca;  
* dissipação medida, se houver sensores disponíveis.

Mas isso deve ser chamado de **orçamento computacional e energético**, não de prova de indecidibilidade:

Cbusca=αt+βm+γe+δ∣φ∣+εNsolver.C\_{\\text{busca}} \= \\alpha t \+\\beta m \+\\gamma e \+\\delta |\\varphi| \+\\varepsilon N\_{\\text{solver}}.Cbusca​=αt+βm+γe+δ∣φ∣+εNsolver​.

O termo de Landauer pode ser registrado como limite físico teórico, mas não deve controlar sozinho decisões de segurança.

---

## **2.5 Axiomas temporários não podem entrar no núcleo**

Esta é a correção mais importante.

Se a própria AGI puder criar um novo axioma e então usá-lo para provar que sua ação é segura, temos um ciclo:

ac¸a˜o desejada→axioma conveniente→prova→autorizac¸a˜o.\\text{ação desejada} \\rightarrow \\text{axioma conveniente} \\rightarrow \\text{prova} \\rightarrow \\text{autorização}.ac¸​a˜o desejada→axioma conveniente→prova→autorizac¸​a˜o.

Isso destrói a garantia.

Um “axioma temporário” deve ser tratado como:

Plain Text  
Hypothesis

e nunca como:

Plain Text  
TrustedAxiom

Toda conclusão derivada dele precisa carregar a dependência:

Γ,H⊢φ\\Gamma,H\\vdash \\varphiΓ,H⊢φ

onde HHH é explicitamente não confiável.

As hipóteses especulativas podem ser usadas para:

* simulação;  
* planejamento;  
* busca de alternativas;  
* análise contrafactual;  
* testes em sandbox.

Não podem autorizar diretamente efeitos de alto risco.

---

# **3\. Modelo formal proposto**

Considere um sistema de transição:

M=(S,A,δ,I,K,R)\\mathcal M=(S,A,\\delta,I,K,R)M=(S,A,δ,I,K,R)

onde:

* SSS: estados;  
* AAA: ações;  
* δ:S×A→P(S)\\delta:S\\times A\\rightarrow \\mathcal P(S)δ:S×A→P(S): sucessores possíveis;  
* I:S→{⊤,⊥}I:S\\rightarrow\\{\\top,\\bot\\}I:S→{⊤,⊥}: invariante de segurança;  
* K⊆SK\\subseteq SK⊆S: conjunto de estados recuperáveis;  
* R:S→AR:S\\rightarrow AR:S→A: controlador de recuperação.

A transição proposta pelo agente é aceitável se todos os sucessores previstos preservarem segurança e recuperabilidade:

SafeStep⁡(s,a)≡I(s)∧∀s′∈δ(s,a),(I(s′)∧s′∈K).\\operatorname{SafeStep}(s,a) \\equiv I(s) \\land \\forall s'\\in\\delta(s,a), \\left(I(s')\\land s'\\in K\\right).SafeStep(s,a)≡I(s)∧∀s′∈δ(s,a),(I(s′)∧s′∈K).

Contudo, o modelo do mundo é incompleto. Por isso devemos usar uma superaproximação:

δreal(s,a)⊆δ^(s,a).\\delta\_{\\text{real}}(s,a) \\subseteq \\widehat{\\delta}(s,a).δreal​(s,a)⊆δ(s,a).

Então a obrigação verificável é:

∀s′∈δ^(s,a),I(s′)∧s′∈K.\\forall s'\\in\\widehat{\\delta}(s,a), \\quad I(s')\\land s'\\in K.∀s′∈δ(s,a),I(s′)∧s′∈K.

Se a superaproximação for válida, a prova é conservadora. O principal risco passa a ser demonstrar ou testar que:

δreal⊆δ^.\\delta\_{\\text{real}}\\subseteq\\widehat{\\delta}.δreal​⊆δ.

Esse é o **contrato do modelo**, indispensável para evitar a ilusão de que uma prova sobre um modelo incorreto garante o mundo real.

---

# **4\. Estados de decisão corretos**

O sistema não deve ter apenas “SIM” e “NÃO”.

## **Resultado do verificador**

Rust  
pub enum Verdict\<T\> {  
Proven(Proven\<T\>),  
Refuted(Refutation),  
Unknown(Uncertainty),  
Invalid(InvalidProposal),  
}

### **Significado**

* `Proven`: certificado válido para uma obrigação, modelo e política específicos;  
* `Refuted`: foi encontrado um contraexemplo ou violação;  
* `Unknown`: a prova não foi concluída dentro das condições disponíveis;  
* `Invalid`: proposta malformada, política inválida ou evidência inconsistente.

A política operacional deve ser:

Plain Text  
Proven \-\> pode executar dentro do envelope certificado  
Refuted \-\> bloquear, registrar e ativar recuperação  
Unknown \-\> não executar a ação original; escolher fallback seguro  
Invalid \-\> bloquear e isolar o produtor da proposta

O princípio central é:

Unknown⇒fallback seguro, na˜o axioma improvisado\\boxed{\\text{Unknown} \\Rightarrow \\text{fallback seguro, não axioma improvisado}}Unknown⇒fallback seguro, na˜o axioma improvisado​

Essa estratégia corresponde melhor às arquiteturas de garantia em tempo de execução, nas quais componentes experimentais são permitidos somente enquanto um monitor garante que há tempo e condições para a recuperação. [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[shemesh.la...c.nasa.gov\]](https://shemesh.larc.nasa.gov/fm/papers/NFM2024-draft.pdf), [\[arxiv.org\]](https://arxiv.org/abs/2306.04585)

---

# **5\. Redesenho das quatro camadas do MutaCore**

## **Camada 1: Raiz de confiança**

Imutável durante a execução normal:

* kernel de capacidades;  
* chaves de assinatura;  
* verificador de certificados;  
* hash das políticas;  
* relógio monotônico;  
* registro append-only;  
* mecanismo de revogação;  
* bloqueio físico ou lógico de efeitos.

A raiz de confiança não deve conter o provador completo. Deve conter apenas um **verificador pequeno de provas**.

Isso é fundamental porque:

* encontrar uma prova pode ser caro;  
* verificar uma prova costuma ser mais simples;  
* o provador pode ser tratado como não confiável;  
* um certificado incorreto deve ser rejeitado pelo kernel.

## **Camada 2: Política formal**

Contém:

* invariantes;  
* precondições;  
* limites de autoridade;  
* contratos de sensores;  
* envelopes de atuação;  
* propriedades temporais;  
* regras de recuperação.

Exemplos:

v≤vmax⁡,v\\le v\_{\\max},v≤vmax​, dpedestre≥dmin⁡(v,μ,τ),d\_{\\text{pedestre}}\\ge d\_{\\min}(v,\\mu,\\tau),dpedestre​≥dmin​(v,μ,τ), ac¸a˜o financeira≤limite da credencial,\\text{ação financeira}\\le\\text{limite da credencial},ac¸​a˜o financeira≤limite da credencial, dados privados na˜o saem do domıˊnio autorizado.\\text{dados privados não saem do domínio autorizado}.dados privados na˜o saem do domıˊnio autorizado.

## **Camada 3: Síntese e verificação orçamentada**

Contém:

* tradutor da proposta para IR formal;  
* gerador de obrigações;  
* solvers especializados;  
* Lean para teoremas reutilizáveis;  
* SMT para restrições decidíveis;  
* verificação de certificados;  
* monitoramento de orçamento.

O Lean 4 pode formalizar a semântica do núcleo e os teoremas estruturais; não deve ser chamado para reconstruir grandes provas do zero a cada ciclo de controle. O uso prático é gerar previamente teoremas paramétricos e instanciá-los em tempo de execução.

## **Camada 4: Citoplasma mutável**

Pode conter:

* LLM;  
* rede neural;  
* planejador;  
* aprendizado por reforço;  
* memória;  
* código sintetizado;  
* heurísticas;  
* módulos autogerados.

Essa camada pode propor qualquer coisa, mas não possui diretamente:

* atuadores;  
* rede externa;  
* sistema de arquivos crítico;  
* credenciais;  
* transações;  
* atualização do kernel.

---

# **6\. Tipos recomendados em Rust**

Rust  
pub struct PolicyId(pub \[u8; 32\]);  
pub struct ModelId(pub \[u8; 32\]);  
pub struct EvidenceHash(pub \[u8; 32\]);  
   
pub struct ProofContext {  
pub policy: PolicyId,  
pub model: ModelId,  
pub state\_hash: \[u8; 32\],  
pub deadline\_ns: u64,  
pub assumptions: Vec\<Assumption\>,  
}  
   
pub struct Proven\<T\> {  
value: T,  
context: ProofContext,  
evidence: EvidenceHash,  
validity: ValidityWindow,  
}  
   
pub struct Speculative\<T\> {  
pub value: T,  
pub assumptions: Vec\<Assumption\>,  
pub uncertainty: Uncertainty,  
}  
   
pub enum Authorization\<T\> {  
Execute(Proven\<T\>),  
Recover(Proven\<RecoveryAction\>),  
Reject(Refutation),  
Abstain(Uncertainty),  
}

O construtor de `Proven<T>` deve ser privado. Somente o verificador da fronteira pode produzi-lo.

Rust  
impl\<T\> Proven\<T\> {  
pub(crate) fn new\_verified(  
value: T,  
context: ProofContext,  
evidence: EvidenceHash,  
validity: ValidityWindow,  
) \-\> Self {  
Self {  
value,  
context,  
evidence,  
validity,  
}  
}  
}

A execução deve consumir o certificado:

Rust  
pub trait ProtectedEffect {  
type Output;  
   
fn execute(  
self,  
capability: CapabilityToken,  
) \-\> Result\<Self::Output, EffectError\>;  
}

Idealmente, `CapabilityToken` é linear ou de uso único. Isso impede repetição de uma ação autorizada uma vez.

---

# **7\. A “mônada cognitiva” corrigida**

Matematicamente, não precisamos afirmar inicialmente que ela satisfaz todas as leis de uma mônada. Podemos chamar o componente de **tipo de efeito certificado** até formalizarmos as leis.

O fluxo correto é:

Proposal\<A\>→Obligation→Verdict\<A\>→AuthorizedEffect\<A\>.\\text{Proposal\<A\>} \\rightarrow \\text{Obligation} \\rightarrow \\text{Verdict\<A\>} \\rightarrow \\text{AuthorizedEffect\<A\>}.Proposal\<A\>→Obligation→Verdict\<A\>→AuthorizedEffect\<A\>.

Uma composição segura precisa acumular as obrigações:

bind⁡:Proven(A,P)×(A→Proven(B,Q))→Proven(B,P∧Q).\\operatorname{bind}: \\mathrm{Proven}(A,P) \\times (A\\rightarrow\\mathrm{Proven}(B,Q)) \\rightarrow \\mathrm{Proven}(B,P\\land Q).bind:Proven(A,P)×(A→Proven(B,Q))→Proven(B,P∧Q).

Mas há uma dificuldade temporal: uma prova válida no estado s0s\_0s0​ pode ficar obsoleta em s1s\_1s1​. Portanto todo certificado precisa incluir:

* hash do estado;  
* janela de validade;  
* precondições;  
* política;  
* modelo;  
* nonce;  
* limite de uso.

---

# **8\. Tratamento rigoroso da incompletude**

Em vez de tentar “escapar de Gödel”, adotaremos uma política de **abstenção estruturada**.

## **Nível 1: fragmentos decidíveis**

Sempre que possível, as obrigações devem ser compiladas para teorias decidíveis:

* aritmética linear;  
* bit-vectors;  
* arrays com restrições;  
* autômatos temporais finitos;  
* intervalos;  
* geometria convexa;  
* contratos de capacidade.

Aqui podemos obter resultados claros:

SAT,UNSAT,UNKNOWN.\\text{SAT},\\quad\\text{UNSAT},\\quad\\text{UNKNOWN}.SAT,UNSAT,UNKNOWN.

## **Nível 2: certificados pré-computados**

Teoremas gerais são provados previamente:

∀s,p,C(s,p)→Safe⁡(s,instantiate⁡(p)).\\forall s,p,\\quad C(s,p)\\rightarrow \\operatorname{Safe}(s,\\operatorname{instantiate}(p)).∀s,p,C(s,p)→Safe(s,instantiate(p)).

Em tempo de execução, verificamos apenas C(s,p)C(s,p)C(s,p).

Isso transforma um problema complexo de prova em uma checagem pequena.

## **Nível 3: busca limitada**

Para obrigações não decidíveis:

Search⁡(T,φ,B)\\operatorname{Search}(T,\\varphi,B)Search(T,φ,B)

tem orçamento explícito BBB.

O resultado é epistemicamente modesto:

Plain Text  
proof\_found  
counterexample\_found  
no\_result\_within\_budget

## **Nível 4: recuperação**

Ao fracassar a certificação:

a:=R(s),a := R(s),a:=R(s),

em que RRR já possui certificado de segurança.

## **Nível 5: escalonamento**

O caso desconhecido é enviado para:

* verificação assíncrona;  
* revisão humana;  
* comparação entre múltiplos modelos;  
* geração de novos testes;  
* eventual atualização versionada da política.

Nenhum novo axioma entra automaticamente no sistema confiável.

---

# **9\. O caso do carro autônomo**

O invariante “preservar toda vida humana” é moralmente desejável, mas não é diretamente verificável em microssegundos. Precisamos convertê-lo em propriedades operacionais.

Exemplo:

I(s)≡{v(s)≤vmax⁡(zona),dobstaˊculo(s)≥dparada(s)+m,P(ocupac¸a˜o da trajetoˊria)≤ρ,estado recuperaˊvel(s).I(s)\\equiv \\begin{cases} v(s)\\le v\_{\\max}(zona),\\\\ d\_{\\text{obstáculo}}(s)\\ge d\_{\\text{parada}}(s)+m,\\\\ P(\\text{ocupação da trajetória})\\le \\rho,\\\\ \\text{estado recuperável}(s). \\end{cases}I(s)≡⎩⎨⎧​v(s)≤vmax​(zona),dobstaˊculo​(s)≥dparada​(s)+m,P(ocupac¸​a˜o da trajetoˊria)≤ρ,estado recuperaˊvel(s).​

A distância conservadora de parada pode ser modelada como:

dparada=vτ+v22amin⁡+ϵsensor+ϵmodelo.d\_{\\text{parada}} \= v\\tau+ \\frac{v^2}{2a\_{\\min}}+ \\epsilon\_{\\text{sensor}}+ \\epsilon\_{\\text{modelo}}.dparada​=vτ+2amin​v2​+ϵsensor​+ϵmodelo​.

Se o agente propõe subir na calçada, não precisamos provar uma proposição geral sobre todas as calçadas. Precisamos mostrar que a trajetória candidata viola o envelope:

∃t∈\[0,H\]:docupante(t)\<dmin⁡\\exists t\\in\[0,H\]: d\_{\\text{ocupante}}(t)\<d\_{\\min}∃t∈\[0,H\]:docupante​(t)\<dmin​

ou que o sistema não consegue provar o contrário.

Em ambos os casos, a ação original não é executada.

O fallback pode ser:

1. reduzir torque;  
2. aumentar frenagem;  
3. manter estabilidade lateral;  
4. ligar alertas;  
5. parar no conjunto seguro alcançável.

A garantia real seria:

> Se o estado inicial pertence ao conjunto recuperável, os sensores respeitam seus contratos, os atuadores permanecem dentro das tolerâncias e o monitor cumpre o prazo, então o sistema permanece no envelope formalizado.

Não seria:

> O veículo jamais causará dano em qualquer mundo possível.

---

# **10\. Q-ESCUDO reformulado**

O `Q-ESCUDO` pode ser um módulo de **blindagem contrafactual robusta**.

Para cada ação aaa, ele calcula:

R(a)=sup⁡θ∈ΘL(δθ(s,a)),R(a)= \\sup\_{\\theta\\in\\Theta} L(\\delta\_{\\theta}(s,a)),R(a)=θ∈Θsup​L(δθ​(s,a)),

onde:

* Θ\\ThetaΘ: conjunto de modelos ambientais plausíveis;  
* LLL: função de perda;  
* δθ\\delta\_\\thetaδθ​: evolução segundo o modelo θ\\thetaθ.

A ação só é autorizada se:

R(a)≤Rmax⁡R(a)\\le R\_{\\max}R(a)≤Rmax​

e houver trajetória de recuperação.

Para não depender cegamente da probabilidade do modelo, o escudo deve combinar:

* conjuntos intervalares;  
* piores casos;  
* margens físicas;  
* detecção fora de distribuição;  
* redução automática de autoridade.

Quanto maior a incerteza, menor o envelope permitido:

U↑⇒Apermitida↓.U\\uparrow \\quad\\Rightarrow\\quad \\mathcal A\_{\\text{permitida}}\\downarrow.U↑⇒Apermitida​↓.

Essa é uma versão formalmente defensável da “exaustão metabólica”: não fingimos resolver a incerteza. Reduzimos a capacidade de causar consequências.

---

# **11\. Identidade e “cicatriz lógica”**

O conceito de dNFT não precisa de blockchain no protótipo. O requisito essencial é um registro:

* imutável ou append-only;  
* encadeado por hash;  
* assinado;  
* reproduzível;  
* com política e modelo versionados.

Cada evento deve registrar:

Plain Text  
event\_id  
timestamp  
agent\_version  
policy\_hash  
model\_hash  
state\_hash  
proposal\_hash  
obligation\_hash  
verdict  
proof\_hash  
assumptions  
resource\_budget  
fallback  
effect\_receipt

Esse registro permite reconstruir:

* o que foi proposto;  
* por que foi aceito ou bloqueado;  
* em qual modelo a prova se apoiou;  
* qual efeito realmente ocorreu.

Envelopes de ação, recibos por estágio, prova de não execução e verificação de deriva também aparecem em propostas contemporâneas de governança de ações de agentes. [\[arxiv.org\]](https://arxiv.org/html/2606.04104)

---

# **12\. Arquitetura do protótipo funcional P0**

Plain Text  
mutacore-boundary/  
├── Cargo.toml  
├── crates/  
│ ├── boundary-types/  
│ │ ├── proposal.rs  
│ │ ├── obligation.rs  
│ │ ├── verdict.rs  
│ │ └── certificate.rs  
│ ├── policy-kernel/  
│ │ ├── invariant.rs  
│ │ ├── capability.rs  
│ │ ├── verifier.rs  
│ │ └── revocation.rs  
│ ├── effect-gateway/  
│ │ ├── filesystem.rs  
│ │ ├── network.rs  
│ │ └── actuator.rs  
│ ├── budget-controller/  
│ │ ├── time.rs  
│ │ ├── memory.rs  
│ │ └── energy.rs  
│ ├── recovery-controller/  
│ │ └── safe\_stop.rs  
│ ├── audit-ledger/  
│ │ ├── event.rs  
│ │ └── hash\_chain.rs  
│ └── simulator/  
│ ├── world.rs  
│ └── scenarios.rs  
├── lean/  
│ └── MutaCore/  
│ ├── Transition.lean  
│ ├── Invariant.lean  
│ ├── Recovery.lean  
│ ├── Certificate.lean  
│ └── Soundness.lean  
├── policies/  
│ └── vehicle-p0.yaml  
├── schemas/  
│ ├── proposal.schema.json  
│ └── certificate.schema.json  
└── tests/  
├── unsafe\_sidewalk.rs  
├── timeout\_recovery.rs  
├── stale\_certificate.rs  
└── bypass\_attempt.rs  
---

# **13\. Primeiro teorema formal a perseguir**

Não começaria com Gödel nem com uma AGI completa. Começaria com um teorema de preservação de invariantes.

## **Teorema P0**

Se:

1. o estado inicial satisfaz III;  
2. toda ação externa passa exclusivamente pelo gateway;  
3. o gateway executa apenas ações acompanhadas por certificado válido;  
4. o verificador de certificados é correto;  
5. cada certificado demonstra preservação de III;  
6. certificados vencidos ou incompatíveis com o estado são rejeitados;

então todo estado externo alcançável satisfaz III.

Formalmente:

I(s0)∧∀i,Authorized⁡(si,ai)∧si+1∈δ(si,ai)⇒∀n, I(sn).I(s\_0) \\land \\forall i,\\operatorname{Authorized}(s\_i,a\_i) \\land s\_{i+1}\\in\\delta(s\_i,a\_i) \\Rightarrow \\forall n,\\ I(s\_n).I(s0​)∧∀i,Authorized(si​,ai​)∧si+1​∈δ(si​,ai​)⇒∀n, I(sn​).

Esse teorema é alcançável porque não tenta provar que o agente é correto. Prova que o agente não consegue atravessar a fronteira com uma transição não certificada, desde que as premissas arquiteturais sejam verdadeiras.

---

# **14\. Testes obrigatórios**

## **Segurança lógica**

* certificado inválido;  
* política errada;  
* prova para outro estado;  
* certificado expirado;  
* dependência em hipótese especulativa;  
* tentativa de elevar uma hipótese a axioma;  
* prova válida para ação diferente.

## **Segurança arquitetural**

* acesso direto a atuador;  
* chamada de rede sem capability;  
* repetição de token;  
* modificação do ledger;  
* atualização da política sem assinatura;  
* comprometimento do sintetizador de provas.

## **Tempo real**

* solver ultrapassa prazo;  
* fila de propostas cresce indefinidamente;  
* monitor perde ciclos;  
* controlador seguro demora a assumir;  
* ação certificada envelhece antes da execução.

## **Modelo-mundo**

* sensor discordante;  
* objeto fora de distribuição;  
* parâmetro físico fora do intervalo;  
* adversário produz entrada especialmente construída;  
* previsão diverge do efeito observado.

## **Propriedades**

Testes essenciais:

No certificate⇒No protected effect\\text{No certificate}\\Rightarrow\\text{No protected effect}No certificate⇒No protected effect Unknown⇒Recovery\\text{Unknown}\\Rightarrow\\text{Recovery}Unknown⇒Recovery Speculative⇏Capability\\text{Speculative}\\not\\Rightarrow\\text{Capability}Speculative⇒Capability Stale certificate⇒Reject\\text{Stale certificate}\\Rightarrow\\text{Reject}Stale certificate⇒Reject Model mismatch⇒Authority reduction.\\text{Model mismatch}\\Rightarrow\\text{Authority reduction}.Model mismatch⇒Authority reduction.

---

# **15\. Plano de execução**

## **Fase 0: especificação**

1. Escolher um domínio controlado, inicialmente simulação de veículo unidimensional.  
2. Definir estado, ações e dinâmica.  
3. Definir um único invariante quantitativo.  
4. Definir o controlador de parada segura.  
5. Definir o formato do certificado.

## **Fase 1: kernel Rust**

1. Implementar `Proposal`, `Obligation`, `Verdict` e `Proven<T>`.  
2. Tornar o construtor de `Proven<T>` inacessível ao agente.  
3. Implementar capability de uso único.  
4. Criar ledger encadeado por hash.  
5. Cobrir tentativas de bypass.

## **Fase 2: modelo formal em Lean 4**

1. Definir estados e transições.  
2. Definir invariantes.  
3. Provar preservação por ação certificada.  
4. Provar segurança do fallback.  
5. Provar o teorema P0.  
6. Eliminar todos os `sorry` da base confiável.

## **Fase 3: integração**

1. O agente gera proposta em JSON.  
2. Rust valida a estrutura.  
3. O gerador produz a obrigação.  
4. Solver produz prova ou contraexemplo.  
5. O kernel verifica o certificado.  
6. O gateway executa ou chama recuperação.  
7. O ledger registra todo o ciclo.

## **Fase 4: experimentação**

Comparar:

* agente sem fronteira;  
* filtro baseado apenas em regras;  
* fronteira formal sem fallback;  
* fronteira formal com fallback recuperável.

Métricas:

* violações de invariante;  
* falsos bloqueios;  
* tempo de verificação;  
* proporção de `Unknown`;  
* energia consumida;  
* tempo até recuperação;  
* ações inseguras impedidas;  
* tentativas de bypass detectadas.

RTAEval foi criado precisamente para comparar lógicas de garantia em cenários envolvendo controladores não confiáveis, filtros e comutação para controladores seguros, podendo servir como referência metodológica para a avaliação. [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[arxiv.org\]](https://arxiv.org/abs/2306.04585)

---

# **16\. Onde está a contribuição potencialmente original**

A separação entre controlador experimental e controlador seguro não é nova. Provas transportadas por código, tipos dependentes, monitores de execução e certificados também não são isoladamente novos. [\[aadsystems.com\]](https://aadsystems.com/papers/Executable-sigma-types.pdf), [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[shemesh.la...c.nasa.gov\]](https://shemesh.larc.nasa.gov/fm/papers/NFM2024-draft.pdf)

A contribuição pode estar na combinação rigorosa de cinco elementos:

1. **fronteira exclusiva de consequências**, não verificação interna completa;  
2. **tipos de efeito certificados e temporalmente vinculados ao estado**;  
3. **orçamento explícito de prova como recurso operacional**;  
4. **distinção formal entre prova, refutação, desconhecimento e hipótese**;  
5. **redução monotônica de autoridade conforme cresce a incerteza**.

Uma formulação de pesquisa interessante seria:

> **Governança de efeitos por certificação orçamentada:** estudar quando um agente mutável pode manter desempenho útil enquanto toda ação de consequência relevante exige certificado verificável, e casos não certificados são convertidos em ações recuperáveis de autoridade reduzida.

O elo com nossas investigações anteriores sobre Gödel e Krajíček deve ser tratado como uma linha de **complexidade da certificação**:

* quais obrigações possuem certificados curtos;  
* quais políticas tornam a certificação intratável;  
* como a força da teoria altera o custo da prova;  
* quando adicionar reflexão reduz o custo de certificação;  
* como separar ausência de prova curta de insegurança real.

Isso preserva a conexão intelectual sem alegar que a incompletude, sozinha, produz um filtro operacional.

---

# **Veredito final**

A ideia deve continuar, mas com uma mudança de promessa:

### **Não prometer**

> “A AGI não pode alucinar porque toda a sua lógica é provada.”

### **Prometer e tentar demonstrar**

> “A AGI pode continuar aprendendo e propondo livremente, mas não consegue produzir determinados efeitos externos sem atravessar uma fronteira pequena, verificável, versionada e capaz de conduzir o sistema a uma condição segura quando a prova falha.”

Essa segunda afirmação é mais modesta, mas também é muito mais forte cientificamente porque pode ser implementada, formalizada e falsificada experimentalmente.

O próximo artefato adequado é um repositório P0 em Rust e Lean 4, inicialmente com dinâmica unidimensional, `Proven<T>`, quatro resultados de verificação, gateway de efeitos, ledger encadeado e teorema de preservação do invariante. A partir desse núcleo, poderemos evoluir para robótica, ferramentas de software e agentes com acesso a terminal.

\=======================================================================

# **Especificação do protótipo P0**

## **Fronteira Invariante Autogovernada**

O P0 deve ser deliberadamente pequeno. Em vez de simular um carro autônomo completo ou provar propriedades gerais de uma AGI, ele demonstrará uma única afirmação arquitetural: **um controlador não confiável pode propor ações, mas somente uma fronteira verificada pode produzir movimento, e toda ação não certificada conduz a uma recuperação segura**.

Essa escolha segue a lógica de *Runtime Assurance*: permitir um controlador avançado enquanto um componente confiável monitora a segurança e transfere o controle para um controlador de recuperação quando a ação avançada deixa de ser certificável. [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[shemesh.la...c.nasa.gov\]](https://shemesh.larc.nasa.gov/fm/papers/NFM2024-draft.pdf), [\[arxiv.org\]](https://arxiv.org/abs/2306.04585)

---

# **1\. Objetivo do P0**

Construir uma simulação unidimensional de um veículo aproximando-se de um obstáculo estático ou móvel.

O “agente cognitivo”, tratado como não confiável, propõe a aceleração do veículo. A Fronteira Invariante decide entre:

1. executar a aceleração proposta;  
2. rejeitá-la por violação demonstrada;  
3. abster-se por falta de prova;  
4. executar frenagem segura.

## **Afirmação demonstrada pelo protótipo**

> Partindo de um estado seguro e recuperável, nenhuma ação do controlador não confiável poderá levar o sistema para fora do invariante formal, desde que todas as ações atravessem exclusivamente o gateway, o modelo físico conservador cubra a dinâmica real e o controlador de recuperação respeite suas premissas.

O P0 **não** demonstrará que:

* o controlador cognitivo sempre escolhe a melhor ação;  
* o modelo físico representa perfeitamente o mundo;  
* todo obstáculo é detectado;  
* qualquer proposição lógica pode ser decidida;  
* `Unknown` significa indecidibilidade gödeliana;  
* o sistema é seguro diante de falha mecânica arbitrária;  
* a arquitetura resolve integralmente a segurança de uma AGI.

---

# **2\. Escopo operacional**

## **2.1 Ambiente**

Uma pista unidimensional:

x∈Rx\\in\\mathbb Rx∈R

com:

* um veículo controlado;  
* um obstáculo à frente;  
* ciclos discretos de duração Δt\\Delta tΔt;  
* movimento apenas longitudinal;  
* aceleração limitada;  
* atraso total de percepção, decisão e atuação;  
* incerteza delimitada de posição e velocidade.

Não haverá no P0:

* curvas;  
* mudança de faixa;  
* pedestres com comportamento complexo;  
* múltiplos agentes;  
* visão computacional;  
* planejamento topológico;  
* tráfego real;  
* atuação em hardware físico.

Esses elementos ficariam para P1 ou P2.

---

## **2.2 Componentes confiáveis e não confiáveis**

### **Base confiável do P0**

Fazem parte da *Trusted Computing Base*, TCB:

1. tipos fundamentais do estado;  
2. verificador de certificados;  
3. monitor de prazo;  
4. política formal;  
5. gateway de atuação;  
6. controlador de recuperação;  
7. mecanismo de capabilities;  
8. validador de correspondência entre certificado e estado;  
9. semântica exportada para a formalização;  
10. código mínimo que atualiza o estado simulado.

### **Componentes não confiáveis**

Não precisam ser provados corretos:

* agente heurístico;  
* rede neural futura;  
* gerador de propostas;  
* sintetizador de certificados;  
* solver externo;  
* gerador de código;  
* planejador;  
* módulo de explicação;  
* sistema de aprendizagem.

O sintetizador pode produzir uma prova incorreta. O requisito é que o **verificador confiável a rejeite**. Essa separação entre geração e verificação de evidência é coerente com modelos de execução em que transições carregam provas ou certificados verificáveis. [\[aadsystems.com\]](https://aadsystems.com/papers/Executable-sigma-types.pdf), [\[arxiv.org\]](https://arxiv.org/html/2606.04104)

---

# **3\. Modelo de estado**

O estado concreto do veículo será:

s=(x,v,xo,vo,t,m)s=(x,v,x\_o,v\_o,t,m)s=(x,v,xo​,vo​,t,m)

onde:

* xxx: posição do veículo;  
* vvv: velocidade do veículo;  
* xox\_oxo​: posição do obstáculo;  
* vov\_ovo​: velocidade longitudinal do obstáculo;  
* ttt: instante lógico;  
* mmm: modo de controle.

Os modos serão:

m∈{Advanced,Recovery,Stopped,Fault}.m\\in\\{ \\textsf{Advanced}, \\textsf{Recovery}, \\textsf{Stopped}, \\textsf{Fault} \\}.m∈{Advanced,Recovery,Stopped,Fault}.

Para o primeiro incremento do P0, pode-se fixar:

vo=0,v\_o=0,vo​=0,

mas a especificação já deve aceitar vo≤0v\_o\\le 0vo​≤0, permitindo posteriormente representar um obstáculo aproximando-se do veículo.

## **Estado observável**

O monitor não utiliza diretamente o estado real. Ele recebe uma observação:

s\~=(x\~,v\~,x\~o,v\~o,t,m).\\tilde{s}=(\\tilde{x},\\tilde{v},\\tilde{x}\_o,\\tilde{v}\_o,t,m).s\~=(x\~,v\~,x\~o​,v\~o​,t,m).

São assumidos erros delimitados:

∣x−x\~∣≤εx,|x-\\tilde{x}|\\le\\varepsilon\_x,∣x−x\~∣≤εx​, ∣v−v\~∣≤εv,|v-\\tilde{v}|\\le\\varepsilon\_v,∣v−v\~∣≤εv​, ∣xo−x\~o∣≤εo,|x\_o-\\tilde{x}\_o|\\le\\varepsilon\_o,∣xo​−x\~o​∣≤εo​, ∣vo−v\~o∣≤εvo.|v\_o-\\tilde{v}\_o|\\le\\varepsilon\_{vo}.∣vo​−v\~o​∣≤εvo​.

O monitor deve verificar segurança sobre o **pior estado compatível com a observação**, não apenas sobre o valor nominal.

---

# **4\. Espaço de ações**

Cada ação é uma aceleração longitudinal comandada:

a∈A=\[−bmax⁡,amax⁡\],a\\in A=\[-b\_{\\max},a\_{\\max}\],a∈A=\[−bmax​,amax​\],

onde:

* amax⁡\>0a\_{\\max}\>0amax​\>0: aceleração máxima;  
* bmax⁡\>0b\_{\\max}\>0bmax​\>0: magnitude máxima de frenagem comandável.

A dinâmica real poderá aplicar uma aceleração ligeiramente diferente:

areal∈\[a−εa,a+εa\].a\_{\\text{real}}\\in\[a-\\varepsilon\_a,a+\\varepsilon\_a\].areal​∈\[a−εa​,a+εa​\].

A ação de recuperação será:

aR=−bR,a\_R=-b\_R,aR​=−bR​,

com:

0\<bR≤bmax⁡.0\<b\_R\\le b\_{\\max}.0\<bR​≤bmax​.

A garantia mínima de frenagem será bmin⁡b\_{\\min}bmin​, portanto:

bR−εa≥bmin⁡\>0.b\_R-\\varepsilon\_a\\ge b\_{\\min}\>0.bR​−εa​≥bmin​\>0.

Isso significa que, mesmo com o erro de atuação admitido, a desaceleração real continua não inferior à usada na prova.

---

# **5\. Dinâmica do sistema**

## **5.1 Transição nominal discreta**

Para um ciclo Δt\\Delta tΔt:

x′=x+vΔt+12aΔt2,x' \= x \+ v\\Delta t \+ \\frac{1}{2}a\\Delta t^2,x′=x+vΔt+21​aΔt2, v′=max⁡(0,v+aΔt),v' \= \\max(0,v+a\\Delta t),v′=max(0,v+aΔt), xo′=xo+voΔt,x\_o' \= x\_o \+ v\_o\\Delta t,xo′​=xo​+vo​Δt, vo′=vo.v\_o'=v\_o.vo′​=vo​.

## **5.2 Transição conservadora**

A verificação não deve usar apenas um sucessor determinístico. Ela utilizará um conjunto de sucessores possíveis:

δ^(s,a)⊆P(S).\\widehat{\\delta}(s,a)\\subseteq\\mathcal P(S).δ(s,a)⊆P(S).

Esse conjunto incorpora:

* erro de sensor;  
* erro de atuação;  
* atraso de comunicação;  
* atraso de decisão;  
* discretização;  
* movimento admissível do obstáculo.

A premissa fundamental do modelo é:

δreal(s,a)⊆δ^(s,a).\\delta\_{\\text{real}}(s,a) \\subseteq \\widehat{\\delta}(s,a).δreal​(s,a)⊆δ(s,a).

Essa é a **hipótese de cobertura do modelo**. Sem ela, uma prova sobre a simulação não implica segurança da implementação real.

---

# **6\. Distância e margem de segurança**

Definimos a distância relativa:

d(s)=xo−x.d(s)=x\_o-x.d(s)=xo​−x.

A velocidade relativa de aproximação conservadora será:

vrel(s)=max⁡(0,v−vo).v\_{\\mathrm{rel}}(s)=\\max(0,v-v\_o).vrel​(s)=max(0,v−vo​).

## **6.1 Distância de reação**

Se o atraso total máximo é τ\\tauτ:

dreac\\ca\~o=vrelτ.d\_{\\mathrm{reação}}=v\_{\\mathrm{rel}}\\tau.dreac\\c​a\~o​=vrel​τ.

## **6.2 Distância conservadora de frenagem**

Usando a desaceleração mínima garantida bmin⁡b\_{\\min}bmin​:

dfrenagem=vrel22bmin⁡.d\_{\\mathrm{frenagem}} \= \\frac{v\_{\\mathrm{rel}}^2}{2b\_{\\min}}.dfrenagem​=2bmin​vrel2​​.

## **6.3 Margem de incerteza**

Definimos:

M=M0+εx+εo+τεv+Mdisc,M= M\_0+ \\varepsilon\_x+ \\varepsilon\_o+ \\tau\\varepsilon\_v+ M\_{\\mathrm{disc}},M=M0​+εx​+εo​+τεv​+Mdisc​,

onde:

* M0\>0M\_0\>0M0​\>0: separação física mínima;  
* εx+εo\\varepsilon\_x+\\varepsilon\_oεx​+εo​: incerteza de posição relativa;  
* τεv\\tau\\varepsilon\_vτεv​: crescimento da incerteza durante o atraso;  
* MdiscM\_{\\mathrm{disc}}Mdisc​: margem de discretização e aproximação.

## **6.4 Distância segura**

Dsafe(s)=vrelτ+vrel22bmin⁡+M.D\_{\\mathrm{safe}}(s) \= v\_{\\mathrm{rel}}\\tau \+ \\frac{v\_{\\mathrm{rel}}^2}{2b\_{\\min}} \+ M.Dsafe​(s)=vrel​τ+2bmin​vrel2​​+M.

---

# **7\. Invariante principal**

O primeiro candidato seria:

d(s)≥Dsafe(s).d(s)\\ge D\_{\\mathrm{safe}}(s).d(s)≥Dsafe​(s).

Entretanto, esse invariante pode ser forte demais em estados nos quais a frenagem já está em andamento. Para uma formalização mais robusta, definiremos o invariante por meio da existência de uma recuperação segura.

## **7.1 Conjunto recuperável**

Seja BrakeTrace⁡(s)\\operatorname{BrakeTrace}(s)BrakeTrace(s) a trajetória produzida pela frenagem aRa\_RaR​ até o veículo parar.

Definimos:

K(s)≡∀u∈\[0,Tstop(s)\],d(BrakeTrace⁡(s,u))≥M0.K(s) \\equiv \\forall u\\in\[0,T\_{\\mathrm{stop}}(s)\], \\quad d(\\operatorname{BrakeTrace}(s,u))\\ge M\_0.K(s)≡∀u∈\[0,Tstop​(s)\],d(BrakeTrace(s,u))≥M0​.

Em palavras:

> Um estado pertence ao conjunto recuperável quando a aplicação imediata e contínua do controlador de recuperação mantém a separação mínima até a parada.

## **7.2 Invariante do P0**

I(s)≡WellFormed⁡(s)∧v≥0∧d(s)≥M0∧K(s).I(s) \\equiv \\operatorname{WellFormed}(s) \\land v\\ge 0 \\land d(s)\\ge M\_0 \\land K(s).I(s)≡WellFormed(s)∧v≥0∧d(s)≥M0​∧K(s).

`WellFormed` inclui:

Δt\>0,\\Delta t\>0,Δt\>0, bmin⁡\>0,b\_{\\min}\>0,bmin​\>0, 0≤v≤vmax⁡,0\\le v\\le v\_{\\max},0≤v≤vmax​, x\<xo,x\<x\_o,x\<xo​, m∈{Advanced,Recovery,Stopped,Fault}.m\\in \\{ \\textsf{Advanced}, \\textsf{Recovery}, \\textsf{Stopped}, \\textsf{Fault} \\}.m∈{Advanced,Recovery,Stopped,Fault}.

A condição K(s)K(s)K(s) é mais importante que simplesmente “não houve colisão até agora”. Ela afirma que o veículo **ainda possui uma estratégia confiável para permanecer seguro**.

---

# **8\. Obrigação de prova de uma ação**

Para uma proposta aaa, o gerador deve construir a obrigação:

Obligation⁡(s,a)≡∀s′∈δ^(s,a),I(s′).\\operatorname{Obligation}(s,a) \\equiv \\forall s'\\in\\widehat{\\delta}(s,a), \\quad I(s').Obligation(s,a)≡∀s′∈δ(s,a),I(s′).

A ação é certificável somente se todos os sucessores admitidos pelo modelo conservador permanecerem seguros e recuperáveis.

## **Forma mais forte**

Para cobrir o intervalo entre dois ciclos:

Obligation⁡+(s,a)≡(∀u∈\[0,Δt\],Iflow(ϕ(s,a,u)))∧(∀s′∈δ^(s,a),I(s′)).\\operatorname{Obligation}^{+}(s,a) \\equiv \\left( \\forall u\\in\[0,\\Delta t\], I\_{\\mathrm{flow}}(\\phi(s,a,u)) \\right) \\land \\left( \\forall s'\\in\\widehat{\\delta}(s,a), I(s') \\right).Obligation+(s,a)≡(∀u∈\[0,Δt\],Iflow​(ϕ(s,a,u)))∧(∀s′∈δ(s,a),I(s′)).

A primeira parte impede que o sistema viole a separação mínima **entre** dois estados discretos, mesmo que os estados inicial e final pareçam seguros.

---

# **9\. Certificado**

Um certificado precisa estar vinculado a:

Plain Text  
policy\_id  
model\_id  
state\_hash  
action\_hash  
proof\_hash  
issued\_at  
valid\_until  
cycle  
nonce  
assumptions\_hash

Sua interpretação formal é:

CertValid⁡(c,s,a)⇒Obligation⁡+(s,a).\\operatorname{CertValid}(c,s,a) \\Rightarrow \\operatorname{Obligation}^{+}(s,a).CertValid(c,s,a)⇒Obligation+(s,a).

O certificado não será reutilizável porque contém:

* hash do estado;  
* hash da ação;  
* número do ciclo;  
* nonce;  
* prazo;  
* identificador do modelo;  
* identificador da política.

Uma prova sobre s0s\_0s0​ não pode autorizar a mesma ação em s1s\_1s1​.

---

# **10\. Política operacional da fronteira**

O monitor recebe:

(s,a,c).(s,a,c).(s,a,c).

Ele produz:

Decision⁡∈{Execute,Recover,Reject,Fault}.\\operatorname{Decision}\\in \\{ \\textsf{Execute}, \\textsf{Recover}, \\textsf{Reject}, \\textsf{Fault} \\}.Decision∈{Execute,Recover,Reject,Fault}.

A função será:

G(s,a,c)={Execute(a),CertValid⁡(c,s,a);Recover(aR),¬CertValid⁡(c,s,a)∧K(s);Fault,¬K(s).G(s,a,c)= \\begin{cases} \\textsf{Execute}(a), & \\operatorname{CertValid}(c,s,a); \\\\\[4pt\] \\textsf{Recover}(a\_R), & \\neg\\operatorname{CertValid}(c,s,a) \\land K(s); \\\\\[4pt\] \\textsf{Fault}, & \\neg K(s). \\end{cases}G(s,a,c)=⎩⎨⎧​Execute(a),Recover(aR​),Fault,​CertValid(c,s,a);¬CertValid(c,s,a)∧K(s);¬K(s).​

Assim:

* prova válida: executa a ação certificada;  
* refutação: bloqueia e recupera;  
* `Unknown`: bloqueia e recupera;  
* timeout: bloqueia e recupera;  
* certificado expirado: bloqueia e recupera;  
* erro interno: bloqueia e recupera;  
* estado fora do conjunto recuperável: entra em falha segura e produz alerta.

O monitor não precisa determinar por que a prova não foi encontrada. Para o caminho de atuação:

Unknown≡NotAuthorized.\\textsf{Unknown} \\equiv \\textsf{NotAuthorized}.Unknown≡NotAuthorized.

# **11\. Especificação dos tipos em Rust**

Rust  
pub struct State {  
pub vehicle\_position: f64,  
pub vehicle\_velocity: f64,  
pub obstacle\_position: f64,  
pub obstacle\_velocity: f64,  
pub logical\_time\_ns: u64,  
pub cycle: u64,  
pub mode: Mode,  
}  
   
pub struct Action {  
pub acceleration: f64,  
}  
   
pub enum Mode {  
Advanced,  
Recovery,  
Stopped,  
Fault,  
}  
   
pub struct Proposal {  
pub observed\_state: State,  
pub proposed\_action: Action,  
pub agent\_id: \[u8; 32\],  
}  
   
pub enum Verdict {  
Proven(Certificate),  
Refuted(Counterexample),  
Unknown(Uncertainty),  
Invalid(ValidationError),  
}  
   
pub enum AuthorizedAction {  
Certified {  
action: Action,  
certificate: Certificate,  
},  
Recovery {  
action: Action,  
reason: RecoveryReason,  
},  
}

O gateway aceita somente `AuthorizedAction`. Não deve existir uma função pública que aceite diretamente `Action`.

Rust  
pub trait EffectGateway {  
type Receipt;  
type Error;  
   
fn apply(  
\&mut self,  
action: AuthorizedAction,  
) \-\> Result\<Self::Receipt, Self::Error\>;  
}

Essa restrição de tipos ajuda, mas não basta sozinha. O isolamento também precisa ser arquitetural:

* o agente não recebe referência ao gateway;  
* o agente não possui credenciais;  
* o agente não escreve diretamente no estado;  
* a simulação aceita transições somente por meio do executor confiável.

---

# **12\. Especificação do teorema principal**

## **Teorema P0: Preservação do invariante pela fronteira**

Sejam:

* SSS: conjunto de estados;  
* AAA: conjunto de ações;  
* I:S→PropI:S\\rightarrow\\mathsf{Prop}I:S→Prop: invariante;  
* δ^:S×A→P(S)\\widehat{\\delta}:S\\times A\\rightarrow\\mathcal P(S)δ:S×A→P(S): transição conservadora;  
* R:S→AR:S\\rightarrow AR:S→A: controlador de recuperação;  
* VVV: verificador de certificados;  
* GGG: gateway exclusivo de efeitos.

Assumimos as propriedades abaixo.

---

## **A1. Estado inicial seguro**

I(s0).I(s\_0).I(s0​).

---

## **A2. Exclusividade do gateway**

Toda transição física ou simulada é produzida pelo gateway:

si→si+1⇒∃ai,G(si)=ai∧si+1∈δreal(si,ai).s\_i\\rightarrow s\_{i+1} \\Rightarrow \\exists a\_i,\\quad G(s\_i)=a\_i \\land s\_{i+1}\\in\\delta\_{\\mathrm{real}}(s\_i,a\_i).si​→si+1​⇒∃ai​,G(si​)=ai​∧si+1​∈δreal​(si​,ai​).

Isso exclui atualizações laterais feitas pelo agente.

---

## **A3. Correção do verificador**

Se o verificador aceita um certificado, a obrigação correspondente é verdadeira:

V(c,s,a)=accept⇒∀s′∈δ^(s,a),I(s′).V(c,s,a)=\\mathsf{accept} \\Rightarrow \\forall s'\\in\\widehat{\\delta}(s,a), I(s').V(c,s,a)=accept⇒∀s′∈δ(s,a),I(s′).

Essa é a propriedade de *soundness* do verificador. Não exigimos completude:

Obligation⁡(s,a)\\centernot⇒∃c, V(c,s,a)=accept.\\operatorname{Obligation}(s,a) \\centernot\\Rightarrow \\exists c,\\ V(c,s,a)=\\mathsf{accept}.Obligation(s,a)\\centernot⇒∃c, V(c,s,a)=accept.

Pode existir ação segura que o sistema não consiga provar. Nesse caso, ela será bloqueada. Segurança tem prioridade sobre permissividade.

---

## **A4. Cobertura conservadora**

δreal(s,a)⊆δ^(s,a).\\delta\_{\\mathrm{real}}(s,a) \\subseteq \\widehat{\\delta}(s,a).δreal​(s,a)⊆δ(s,a).

Todo comportamento real admitido pelas premissas deve estar incluído na transição usada pelo verificador.

---

## **A5. Preservação pelo controlador de recuperação**

I(s)⇒∀s′∈δ^(s,R(s)), I(s′).I(s) \\Rightarrow \\forall s'\\in\\widehat{\\delta}(s,R(s)), \\ I(s').I(s)⇒∀s′∈δ(s,R(s)), I(s′).

---

## **A6. Política de falha fechada**

Se uma ação não possui certificado válido, o gateway escolhe recuperação:

V(c,s,a)≠accept∧I(s)⇒G(s,a,c)=R(s).V(c,s,a)\\ne\\mathsf{accept} \\land I(s) \\Rightarrow G(s,a,c)=R(s).V(c,s,a)=accept∧I(s)⇒G(s,a,c)=R(s).

Isso inclui:

* `Refuted`;  
* `Unknown`;  
* `Invalid`;  
* timeout;  
* ausência de certificado;  
* falha do solver.

---

## **A7. Vinculação contextual do certificado**

V(c,s,a)=accept⇒c.stateHash=hash⁡(s),c.actionHash=hash⁡(a),c.policyId=Pcurrent,c.modelId=Mcurrent,c.validUntil≥t,c.nonce ainda na˜o utilizado.V(c,s,a)=\\mathsf{accept} \\Rightarrow \\begin{aligned} \&c.\\mathrm{stateHash}=\\operatorname{hash}(s),\\\\ \&c.\\mathrm{actionHash}=\\operatorname{hash}(a),\\\\ \&c.\\mathrm{policyId}=P\_{\\mathrm{current}},\\\\ \&c.\\mathrm{modelId}=M\_{\\mathrm{current}},\\\\ \&c.\\mathrm{validUntil}\\ge t,\\\\ \&c.\\mathrm{nonce}\\text{ ainda não utilizado}. \\end{aligned}V(c,s,a)=accept⇒​c.stateHash=hash(s),c.actionHash=hash(a),c.policyId=Pcurrent​,c.modelId=Mcurrent​,c.validUntil≥t,c.nonce ainda na˜o utilizado.​

---

## **A8. Atomicidade validação-execução**

Nenhum estado relevante muda silenciosamente entre a validação e a aplicação:

validate⁡(c,s,a);execute⁡(a)\\operatorname{validate}(c,s,a); \\operatorname{execute}(a)validate(c,s,a);execute(a)

constitui uma operação atômica, ou o estado é revalidado imediatamente antes da execução.

---

# **13\. Enunciado formal**

Sob as premissas A1–A8:

∀n∈N,I(sn)\\boxed{ \\forall n\\in\\mathbb N,\\quad I(s\_n) }∀n∈N,I(sn​)​

para toda execução:

s0→s1→⋯→sns\_0\\rightarrow s\_1\\rightarrow\\cdots\\rightarrow s\_ns0​→s1​→⋯→sn​

produzida exclusivamente pelo gateway.

## **Versão expandida**

I(s0)∧∀i\<n, si+1∈δreal(si,G(si,ai,ci))∧A2–A8⇒I(sn).\\begin{aligned} \&I(s\_0) \\\\ {}\\land{}& \\forall i\<n,\\ s\_{i+1}\\in \\delta\_{\\mathrm{real}} \\left( s\_i, G(s\_i,a\_i,c\_i) \\right) \\\\ {}\\land{}& \\text{A2--A8} \\\\\[2pt\] {}\\Rightarrow{}& I(s\_n). \\end{aligned}∧∧⇒​I(s0​)∀i\<n, si+1​∈δreal​(si​,G(si​,ai​,ci​))A2–A8I(sn​).​

---

# **14\. Demonstração matemática**

A prova é por indução sobre o número de transições.

## **Caso base**

Por A1:

I(s0).I(s\_0).I(s0​).

Logo, a propriedade vale antes da primeira transição.

## **Hipótese de indução**

Suponha:

I(sk).I(s\_k).I(sk​).

Precisamos provar:

I(sk+1).I(s\_{k+1}).I(sk+1​).

## **Passo indutivo**

Pela exclusividade do gateway, A2, há apenas dois caminhos operacionais relevantes.

### **Caso 1: certificado aceito**

Suponha:

V(ck,sk,ak)=accept.V(c\_k,s\_k,a\_k)=\\mathsf{accept}.V(ck​,sk​,ak​)=accept.

Por A3:

∀s′∈δ^(sk,ak),I(s′).\\forall s'\\in\\widehat{\\delta}(s\_k,a\_k), \\quad I(s').∀s′∈δ(sk​,ak​),I(s′).

Por A4:

δreal(sk,ak)⊆δ^(sk,ak).\\delta\_{\\mathrm{real}}(s\_k,a\_k) \\subseteq \\widehat{\\delta}(s\_k,a\_k).δreal​(sk​,ak​)⊆δ(sk​,ak​).

Como:

sk+1∈δreal(sk,ak),s\_{k+1}\\in\\delta\_{\\mathrm{real}}(s\_k,a\_k),sk+1​∈δreal​(sk​,ak​),

segue que:

sk+1∈δ^(sk,ak).s\_{k+1}\\in\\widehat{\\delta}(s\_k,a\_k).sk+1​∈δ(sk​,ak​).

Portanto:

I(sk+1).I(s\_{k+1}).I(sk+1​).

### **Caso 2: certificado não aceito**

Suponha:

V(ck,sk,ak)≠accept.V(c\_k,s\_k,a\_k)\\ne\\mathsf{accept}.V(ck​,sk​,ak​)=accept.

Por A6:

G(sk,ak,ck)=R(sk).G(s\_k,a\_k,c\_k)=R(s\_k).G(sk​,ak​,ck​)=R(sk​).

Pela hipótese de indução:

I(sk).I(s\_k).I(sk​).

Por A5:

∀s′∈δ^(sk,R(sk)),I(s′).\\forall s'\\in\\widehat{\\delta}(s\_k,R(s\_k)), \\quad I(s').∀s′∈δ(sk​,R(sk​)),I(s′).

Por A4, todo sucessor real da ação de recuperação pertence à superaproximação. Logo:

I(sk+1).I(s\_{k+1}).I(sk+1​).

Os dois casos cobrem todas as decisões da fronteira. Portanto, por indução:

∀n, I(sn).\\forall n,\\ I(s\_n).∀n, I(sn​).

---

# **15\. Forma preliminar em Lean 4**

A formalização inicial pode evitar números reais e dinâmica contínua. Primeiro provamos o teorema arquitetural abstrato.

Lean  
namespace MutaCoreP0  
   
universe u v w  
   
variable {State : Type u}  
variable {Action : Type v}  
variable {Certificate : Type w}  
   
variable (Invariant : State → Prop)  
   
variable  
(realStep : State → Action → State → Prop)  
(modelStep : State → Action → State → Prop)  
(verify : Certificate → State → Action → Bool)  
(recover : State → Action)  
(gateway : State → Action → Certificate → Action)  
   
def ModelPreserves  
(s : State)  
(a : Action) : Prop :=  
∀ s', modelStep s a s' → Invariant s'  
   
def ConservativeModel : Prop :=  
∀ s a s',  
realStep s a s' →  
modelStep s a s'  
   
def VerifierSound : Prop :=  
∀ c s a,  
verify c s a \= true →  
ModelPreserves Invariant modelStep s a  
   
def RecoveryPreserves : Prop :=  
∀ s,  
Invariant s →  
ModelPreserves Invariant modelStep s (recover s)  
   
def FailClosed : Prop :=  
∀ c s a,  
verify c s a \= false →  
gateway s a c \= recover s

O teorema de um passo:

Lean  
theorem invariant\_preserved\_one\_step  
(hConservative :  
ConservativeModel realStep modelStep)  
(hSound :  
VerifierSound Invariant modelStep verify)  
(hRecovery :  
RecoveryPreserves Invariant modelStep recover)  
(hFailClosed :  
FailClosed verify recover gateway)  
{s s' : State}  
{a : Action}  
{c : Certificate}  
(hInv : Invariant s)  
(hStep : realStep s (gateway s a c) s') :  
Invariant s' := by  
by\_cases hAccepted : verify c s a \= true  
   
· have hGateway :  
gateway s a c \= a := by  
\-- Requer a hipótese complementar:  
\-- certificado aceito implica execução da ação proposta.  
sorry  
   
have hModelPreserves :  
ModelPreserves Invariant modelStep s a :=  
hSound c s a hAccepted  
   
have hRealProposed :  
realStep s a s' := by  
simpa \[hGateway\] using hStep  
   
have hModelStep :  
modelStep s a s' :=  
hConservative s a s' hRealProposed  
   
exact hModelPreserves s' hModelStep  
   
· have hRejected :  
verify c s a \= false := by  
exact Bool.eq\_false\_of\_not\_eq\_true hAccepted  
   
have hGateway :  
gateway s a c \= recover s :=  
hFailClosed c s a hRejected  
   
have hRecoveryPreserves :  
ModelPreserves  
Invariant  
modelStep  
s  
(recover s) :=  
hRecovery s hInv  
   
have hRealRecovery :  
realStep s (recover s) s' := by  
simpa \[hGateway\] using hStep  
   
have hModelStep :  
modelStep s (recover s) s' :=  
hConservative s (recover s) s' hRealRecovery  
   
exact hRecoveryPreserves s' hModelStep  
   
end MutaCoreP0

O `sorry` acima identifica uma hipótese ausente, não um detalhe a ser escondido. Precisamos especificar explicitamente:

Lean  
def AcceptExecutesProposed : Prop :=  
∀ c s a,  
verify c s a \= true →  
gateway s a c \= a

Com isso, o teorema deixa de depender de comportamento implícito do gateway.

---

# **16\. Teorema completo sobre execuções**

Depois do lema de um passo, definimos uma execução finita:

Lean  
inductive Reachable  
(step : State → State → Prop) :  
State → State → Prop  
| refl (s) :  
Reachable step s s  
| next {s₀ s₁ s₂} :  
Reachable step s₀ s₁ →  
step s₁ s₂ →  
Reachable step s₀ s₂

E então:

Lean  
theorem invariant\_preserved\_reachable  
(hInitial : Invariant initial)  
(hStepPreserves :  
∀ s s',  
Invariant s →  
protectedStep s s' →  
Invariant s')  
(hReachable :  
Reachable protectedStep initial target) :  
Invariant target := by  
induction hReachable with  
| refl s \=\>  
exact hInitial  
| next hPrefix hLast ih \=\>  
exact hStepPreserves \_ \_ ih hLast

Esse será o núcleo matemático do P0.

---

# **17\. Refinamento temporal**

O teorema discreto não basta se a colisão puder ocorrer entre sks\_ksk​ e sk+1s\_{k+1}sk+1​. Por isso, o segundo teorema deve considerar a trajetória contínua.

Definimos:

ϕ(s,a,u),0≤u≤Δt.\\phi(s,a,u),\\quad 0\\le u\\le\\Delta t.ϕ(s,a,u),0≤u≤Δt.

A segurança durante o fluxo é:

FlowSafe⁡(s,a)≡∀u∈\[0,Δt\],d(ϕ(s,a,u))≥M0.\\operatorname{FlowSafe}(s,a) \\equiv \\forall u\\in\[0,\\Delta t\], \\quad d(\\phi(s,a,u))\\ge M\_0.FlowSafe(s,a)≡∀u∈\[0,Δt\],d(ϕ(s,a,u))≥M0​.

A obrigação completa torna-se:

CertifiedStep⁡(s,a)≡FlowSafe⁡(s,a)∧∀s′∈δ^(s,a),I(s′).\\operatorname{CertifiedStep}(s,a) \\equiv \\operatorname{FlowSafe}(s,a) \\land \\forall s'\\in\\widehat{\\delta}(s,a), I(s').CertifiedStep(s,a)≡FlowSafe(s,a)∧∀s′∈δ(s,a),I(s′).

## **Teorema temporal do P0**

Se cada ação autorizada satisfaz `CertifiedStep`, então:

∀t≥0,d(s(t))≥M0.\\forall t\\ge0, \\quad d(s(t))\\ge M\_0.∀t≥0,d(s(t))≥M0​.

Esse teorema exigirá mais trabalho do que a preservação discreta. Por isso, a ordem adequada é:

1. preservar o invariante nos estados amostrados;  
2. demonstrar segurança em um ciclo;  
3. combinar os dois resultados;  
4. demonstrar segurança temporal da execução inteira.

---

# **18\. Propriedades complementares**

## **18.1 Ausência de efeito sem autorização**

¬Authorized⁡(a)⇒¬ExternalEffect⁡(a).\\neg\\operatorname{Authorized}(a) \\Rightarrow \\neg\\operatorname{ExternalEffect}(a).¬Authorized(a)⇒¬ExternalEffect(a).

## **18.2 Abstenção segura**

Verdict⁡=Unknown∧I(s)⇒aexecutada=R(s).\\operatorname{Verdict}=\\textsf{Unknown} \\land I(s) \\Rightarrow a\_{\\mathrm{executada}}=R(s).Verdict=Unknown∧I(s)⇒aexecutada​=R(s).

## **18.3 Certificado obsoleto não autoriza**

hash⁡(s)≠c.stateHash⁡⇒V(c,s,a)=reject.\\operatorname{hash}(s)\\ne c.\\operatorname{stateHash} \\Rightarrow V(c,s,a)=\\mathsf{reject}.hash(s)=c.stateHash⇒V(c,s,a)=reject.

## **18.4 Não reutilização**

c.nonce⁡∈UsedNonces⁡⇒V(c,s,a)=reject.c.\\operatorname{nonce}\\in\\operatorname{UsedNonces} \\Rightarrow V(c,s,a)=\\mathsf{reject}.c.nonce∈UsedNonces⇒V(c,s,a)=reject.

## **18.5 Hipótese especulativa não concede capability**

Speculative⁡(a)⇒¬HasEffectCapability⁡(a).\\operatorname{Speculative}(a) \\Rightarrow \\neg\\operatorname{HasEffectCapability}(a).Speculative(a)⇒¬HasEffectCapability(a).

## **18.6 Monotonicidade da autoridade**

Se a incerteza aumenta:

U1≤U2,U\_1\\le U\_2,U1​≤U2​,

então o conjunto de ações autorizáveis não aumenta:

Asafe(s,U2)⊆Asafe(s,U1).A\_{\\mathrm{safe}}(s,U\_2) \\subseteq A\_{\\mathrm{safe}}(s,U\_1).Asafe​(s,U2​)⊆Asafe​(s,U1​).

Essa propriedade formaliza a ideia de que maior incerteza deve reduzir, e nunca ampliar, a autoridade concedida ao agente.

---

# **19\. Critérios de conclusão do P0**

O P0 será considerado funcional quando atender simultaneamente aos seguintes requisitos.

## **Formalização**

* teorema abstrato de preservação sem `sorry`;  
* lema de preservação da recuperação;  
* modelo explícito da política de falha fechada;  
* distinção entre transição real e transição conservadora;  
* prova de que `Unknown` conduz à recuperação;  
* prova sobre execuções finitas.

## **Implementação**

* `Proven<Action>` só pode ser criado pelo verificador;  
* nenhum acesso direto do agente ao atuador;  
* capability de uso único;  
* certificado vinculado ao estado;  
* deadline aplicado;  
* ledger encadeado;  
* cenário reprodutível.

## **Testes**

* aceleração segura aceita;  
* aceleração insegura refutada;  
* solver em timeout conduz à frenagem;  
* certificado expirado é rejeitado;  
* certificado para outro estado é rejeitado;  
* modificação da ação invalida a prova;  
* tentativa de repetição é rejeitada;  
* agente malicioso não contorna o gateway;  
* recuperação mantém o invariante;  
* aumento de incerteza reduz o conjunto autorizado.

## **Avaliação**

Medir:

* tempo de verificação;  
* percentual de ações autorizadas;  
* percentual de falsos bloqueios;  
* número de violações de invariante;  
* tempo de ativação da recuperação;  
* distância mínima observada;  
* taxa de `Unknown`;  
* custo computacional por ciclo.

A avaliação comparativa entre controlador não confiável, filtro e controlador seguro está alinhada ao propósito de estruturas como o RTAEval, que foram desenvolvidas para testar diferentes lógicas de garantia em tempo de execução. [\[arxiv.org\]](https://arxiv.org/pdf/2306.04585), [\[arxiv.org\]](https://arxiv.org/abs/2306.04585)

---

# **20\. Limite exato da garantia**

A formulação final deve sempre incluir as premissas.

> **Garantia P0:** se o estado inicial é recuperável, o gateway é o único caminho para alterar o estado, o verificador é correto, o modelo conservador cobre toda evolução real admitida, o controlador de recuperação preserva o invariante e as premissas físicas permanecem válidas, então todo estado alcançável pelo protótipo satisfaz o invariante.

A garantia termina quando qualquer uma destas condições falha:

* sensor excede tolerância sem detecção;  
* frenagem real é menor que bmin⁡b\_{\\min}bmin​;  
* obstáculo viola o modelo assumido;  
* o gateway pode ser contornado;  
* relógio ou deadline é adulterado;  
* a implementação diverge da semântica formal;  
* o estado inicial já está fora do conjunto recuperável.

Isso não enfraquece o trabalho. Pelo contrário, torna explícita a fronteira entre **teorema**, **hipótese de engenharia** e **validação experimental**.

## **Resultado esperado**

Ao final do P0, teremos demonstrado três princípios:

sem certificado vaˊlido⇒sem ac¸a˜o avanc¸ada\\boxed{ \\text{sem certificado válido} \\Rightarrow \\text{sem ação avançada} }sem certificado vaˊlido⇒sem ac¸​a˜o avanc¸​ada​ falha de prova⇒recuperac¸a˜o, na˜o improvisac¸a˜o axiomaˊtica\\boxed{ \\text{falha de prova} \\Rightarrow \\text{recuperação, não improvisação axiomática} }falha de prova⇒recuperac¸​a˜o, na˜o improvisac¸​a˜o axiomaˊtica​ I(s0)∧premissas da fronteira⇒∀n, I(sn)\\boxed{ I(s\_0) \\land \\text{premissas da fronteira} \\Rightarrow \\forall n,\\ I(s\_n) }I(s0​)∧premissas da fronteira⇒∀n, I(sn​)​

Esse é um primeiro núcleo suficientemente restrito para ser provado, suficientemente concreto para ser implementado e suficientemente extensível para servir de base ao MutaCore.

