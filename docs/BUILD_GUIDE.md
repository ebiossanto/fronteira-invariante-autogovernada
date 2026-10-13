# Guia de construção do MutaCore P0

## 1. Finalidade do P0

O P0 demonstra uma propriedade arquitetural limitada, porém verificável:

> Um controlador não confiável pode propor ações, mas somente a fronteira confiável pode produzir efeitos; quando uma obrigação de segurança não é provada, o sistema executa uma ação de recuperação.

O protótipo usa um veículo longitudinal unidimensional, um obstáculo à frente, observações com incerteza delimitada, dinâmica discreta e frenagem de recuperação.

O P0 não pretende provar a segurança geral de uma AGI, resolver indecidibilidade ou garantir que o modelo representa perfeitamente o mundo. A garantia é condicional às hipóteses documentadas.

---

## 2. Resultado mínimo esperado

Ao concluir o P0, o repositório deverá demonstrar:

1. toda alteração do simulador passa pelo gateway;
2. o agente não consegue construir `ProvenAction`;
3. o sintetizador produz apenas evidência candidata;
4. o verificador confere contexto e conteúdo do certificado;
5. `Refuted`, `Unknown`, erro ou timeout ativam recuperação;
6. capabilities são vinculadas ao estado, ciclo e prazo;
7. uma capability não pode ser reutilizada;
8. a ação de recuperação não aumenta a velocidade;
9. o invariante permanece válido nos cenários dentro das hipóteses;
10. cada ciclo produz trilha de auditoria e recibo.

---

## 3. Pré-requisitos

### Ferramentas

- Rust estável com `cargo`, `rustfmt` e `clippy`;
- Git;
- Lean 4 e Lake, quando a formalização for retomada;
- opcionalmente `cargo-deny`, `cargo-audit` e um gerador de cobertura.

### Instalação Rust

```bash
rustup toolchain install stable
rustup component add rustfmt clippy
rustc --version
cargo --version
```

### Verificação inicial

```bash
cargo metadata --no-deps
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Nenhuma nova funcionalidade deve ser construída antes de o workspace compilar e os testes existentes passarem.

---

## 4. Ordem recomendada de construção

## Etapa 0: estabilizar a base

### Objetivo

Eliminar erros de compilação, padronizar formatação e estabelecer integração contínua.

### Ações

1. Executar `cargo check --workspace`.
2. Corrigir imports, tipos e dependências ausentes.
3. Executar os testes adicionados em `p0-runtime`, `p0-recovery` e `p0-synthesizer`.
4. Configurar CI para executar formatação, Clippy e testes em cada alteração.
5. Proibir `unsafe` em todo o workspace.

### Critério de saída

```text
cargo fmt     -> sucesso
cargo check   -> sucesso
cargo clippy  -> zero warnings
cargo test    -> todos os testes passam
```

---

## Etapa 1: endurecer os tipos do domínio

### Objetivo

Impedir estados inválidos antes que cheguem à política ou ao verificador.

### Ações

- separar unidades de posição, velocidade, aceleração, duração e distância;
- rejeitar `NaN`, infinito e valores incompatíveis;
- impedir velocidade negativa no construtor;
- validar incertezas como números finitos e não negativos;
- criar `State::new`, `Observation::new` e `Policy::validate`;
- remover construção irrestrita de campos críticos.

### Desafio principal

O uso direto de `f64` torna igualdade, hashing e limites numéricos delicados.

### Solução P0

- não comparar floats por igualdade semântica;
- usar desigualdades conservadoras;
- normalizar `-0.0` para `0.0` antes do hash;
- rejeitar valores não finitos;
- documentar tolerâncias usadas;
- futuramente migrar campos críticos para ponto fixo ou racionais limitados.

### Critério de saída

Nenhum estado malformado pode ser criado por API pública segura.

---

## Etapa 2: completar o modelo intervalar

### Objetivo

Garantir que a superaproximação inclua todos os estados admitidos pelas incertezas declaradas.

### Ações

1. Implementar um tipo `Interval { lower, upper }`.
2. Validar `lower <= upper`.
3. Implementar soma e multiplicação intervalar com arredondamento conservador.
4. Calcular intervalos para posição, velocidade e aceleração.
5. verificar segurança durante todo o ciclo, não apenas nos extremos;
6. guardar no certificado os limites necessários para verificação independente.

### Desafio principal

A distância mínima pode ocorrer entre os pontos inicial e final. Verificar apenas os extremos não é suficiente para uma dinâmica geral.

### Solução P0

Para aceleração constante e movimento longitudinal, analisar a derivada da distância relativa. Avaliar:

- início do ciclo;
- fim do ciclo;
- ponto crítico interno, se existir dentro de `[0, dt]`.

Se o solver não puder demonstrar o limite, retornar `NoResult`, nunca uma aprovação aproximada.

### Critério de saída

Testes de fronteira devem cobrir posição crítica interna, aceleração extrema, erro máximo de atuação e obstáculo em aproximação.

---

## Etapa 3: separar síntese e verificação

### Objetivo

Assegurar que um sintetizador comprometido não consiga autorizar uma ação.

### Ações

- manter o sintetizador fora da TCB;
- tornar o artefato de prova autocontido;
- fazer o verificador recalcular as condições essenciais;
- tornar o construtor de `ProvenAction` privado;
- impedir desserialização direta de `ProvenAction`;
- incluir versão do formato de certificado.

### Desafio principal

Se o verificador apenas confiar nos números informados pelo sintetizador, o certificado não possui valor de segurança.

### Solução

O certificado deve conter dados suficientes para o verificador reproduzir a checagem. A versão P0 pode verificar fórmulas intervalares simples diretamente, sem executar código fornecido pelo sintetizador.

### Critério de saída

Um certificado adulterado, trocado de contexto ou matematicamente falso é rejeitado.

---

## Etapa 4: fechar a mediação de efeitos

### Objetivo

Fazer do gateway o único caminho para alteração do mundo.

### Ações

- não expor atualização pública no simulador;
- aceitar apenas `Decision`, nunca `Action`, no gateway;
- vincular a capability ao hash do estado e da ação;
- consumir a capability por movimento de propriedade;
- manter registro persistente de nonces usados;
- revalidar estado e prazo imediatamente antes da execução;
- tornar validação e aplicação uma seção crítica atômica.

### Desafio principal

Existe uma janela TOCTOU entre verificar um estado e aplicar a ação.

### Solução

Usar uma transação lógica:

```text
lock state
read state
validate state hash and deadline
consume capability
apply action
produce receipt
unlock state
```

Em hardware real, o gateway deve estar no mesmo domínio de autoridade do atuador.

### Critério de saída

Nenhum teste, CLI, agente ou sintetizador consegue alterar o simulador sem capability válida.

---

## Etapa 5: completar recuperação e modos

### Objetivo

Transformar recuperação em uma máquina de estados explícita.

### Modos

```text
Advanced -> Recovery -> Stopped
     |          |
     +--------> Fault
```

### Regras

- `Unknown`, timeout, certificado inválido e contraexemplo ativam `Recovery`;
- em `Recovery`, novas propostas avançadas não reassumem controle;
- retorno a `Advanced` no P0 somente após parada e reinicialização explícita;
- `Fault` aplica a melhor ação segura ainda disponível e bloqueia o agente.

### Desafio principal

Uma ação segura isolada não garante uma política segura ao longo de vários ciclos.

### Solução

Provar e testar invariantes sobre sequências de recuperação, incluindo monotonicidade da velocidade e preservação da separação mínima.

### Critério de saída

Recuperação repetida termina em `Stopped` sem violar o invariante para todos os estados inicialmente recuperáveis testados.

---

## Etapa 6: orçamento e deadlines reais

### Objetivo

Evitar que síntese ou verificação bloqueiem o ciclo de controle.

### Ações

- medir prazo por relógio monotônico;
- aplicar orçamento externo ao sintetizador;
- distinguir `Timeout`, `NoResult`, `Failure` e `Invalid` no relatório;
- reservar tempo suficiente para decisão, gateway e recuperação;
- registrar duração por fase.

### Desafio principal

Um campo `proof_budget_ns` não interrompe sozinho uma computação travada.

### Solução

Executar síntese em tarefa, thread ou processo cancelável. O runtime mantém autoridade do prazo e não depende da cooperação do sintetizador.

Definir:

```text
T_cycle >= T_observe + T_propose + T_synthesize_budget
         + T_verify + T_gateway + T_margin
```

### Critério de saída

Um sintetizador que nunca termina não impede o acionamento tempestivo da recuperação.

---

## Etapa 7: ledger verificável

### Objetivo

Permitir reconstrução e auditoria de cada decisão.

### Ações

- substituir ledger apenas em memória por JSON Lines append-only;
- encadear registros por hash;
- incluir hash do evento anterior;
- registrar política, modelo, estado, ação, obrigação, veredito, decisão e recibo;
- implementar verificação e reprodução da cadeia;
- gravar antes e depois do efeito, sem tornar o ledger fonte de autorização.

### Desafio principal

Falhas parciais podem produzir efeito sem recibo persistido, ou recibo sem efeito.

### Solução P0

Usar protocolo de intenção e conclusão:

```text
EffectPrepared
EffectApplied
EffectCommitted
```

Na inicialização, registros incompletos levam a `Fault` e auditoria, nunca à repetição automática da ação.

---

## Etapa 8: testes sistemáticos

### Testes unitários

- validação de unidades e políticas;
- aritmética intervalar;
- cálculo da distância segura;
- certificados válidos e inválidos;
- recuperação dentro dos limites.

### Testes de integração

- ação segura autorizada;
- ação insegura bloqueada;
- timeout convertido em recuperação;
- certificado expirado rejeitado;
- certificado de outro estado rejeitado;
- replay rejeitado;
- troca de modelo ou política rejeitada.

### Testes baseados em propriedades

Gerar milhares de estados dentro do conjunto recuperável e verificar:

```text
I(s) and protected_step(s, s') implies I(s')
```

Também testar monotonicidade:

```text
uncertainty_2 >= uncertainty_1
implies
authorized_actions_2 subset_of authorized_actions_1
```

### Testes adversariais

- `NaN`, infinito e payload excessivo;
- certificado adulterado;
- nonce repetido;
- relógio regressivo;
- mudança de estado após certificação;
- sintetizador travado;
- agente tentando acessar gateway;
- perturbação acima da hipótese declarada.

### Critério de saída

Todos os requisitos possuem pelo menos um teste positivo e um teste negativo rastreável.

---

## Etapa 9: formalização e conformidade

### Objetivo

Provar o teorema abstrato e reduzir a distância entre modelo e implementação.

### Ordem Lean recomendada

1. tipos abstratos de estado e ação;
2. `Invariant`;
3. transição real e transição conservadora;
4. soundness do verificador;
5. preservação pela recuperação;
6. falha fechada;
7. preservação em um passo;
8. preservação por alcançabilidade finita.

### Desafio principal

Provar um modelo Lean não prova automaticamente o binário Rust.

### Solução

Manter uma matriz de rastreabilidade e testes de conformidade. Cada definição formal aponta para:

- módulo Rust correspondente;
- teste correspondente;
- hipótese de engenharia correspondente.

Não declarar “implementação formalmente verificada” enquanto essa ponte não estiver mecanizada.

---

## 5. Principais desafios e soluções resumidas

### 5.1 Correção do modelo

**Risco:** a prova é correta, mas o modelo omite um comportamento real.

**Solução:** superaproximação conservadora, contratos de sensores e atuadores, testes de perturbação e declaração explícita das hipóteses.

### 5.2 Numérica de ponto flutuante

**Risco:** arredondamento invalida limites.

**Solução:** aritmética intervalar com arredondamento externo; futuramente ponto fixo ou biblioteca intervalar validada.

### 5.3 Falsificação de certificados

**Risco:** sintetizador malicioso inventa margens.

**Solução:** verificador independente recalcula a obrigação; `ProvenAction` é opaco e privado.

### 5.4 Replay e confusão de contexto

**Risco:** certificado correto é reaproveitado em outro estado.

**Solução:** vincular política, modelo, estado, ação, ciclo, nonce e prazo; persistir nonces consumidos.

### 5.5 TOCTOU

**Risco:** o estado muda entre validação e efeito.

**Solução:** revalidação atômica no gateway e bloqueio do estado durante consumo e aplicação.

### 5.6 Indisponibilidade do solver

**Risco:** solver trava ou excede orçamento.

**Solução:** cancelamento externo, deadline monotônico e fallback obrigatório.

### 5.7 Estado já não recuperável

**Risco:** a fronteira descobre o problema tarde demais.

**Solução:** o invariante deve incluir recuperabilidade, não somente ausência atual de colisão; monitorar margem de recuperação continuamente.

### 5.8 Crescimento da TCB

**Risco:** muitos módulos “confiáveis” tornam auditoria impraticável.

**Solução:** manter na TCB apenas tipos críticos, política, verificador, recuperação, capability e gateway. Agente, sintetizador e explicação permanecem não confiáveis.

### 5.9 Divergência Rust/Lean

**Risco:** a prova e o código usam semânticas diferentes.

**Solução:** especificação canônica, vetores compartilhados, testes de conformidade e matriz de rastreabilidade.

### 5.10 Segurança não implica disponibilidade ou utilidade

**Risco:** o sistema bloqueia quase tudo e ainda “passa” nos testes de segurança.

**Solução:** medir falsos bloqueios, taxa de recuperação, latência, margem mínima, energia e desempenho da tarefa. Segurança e permissividade devem ser avaliadas separadamente.

---

## 6. Backlog priorizado

### Prioridade P0-Critical

- compilar o workspace sem warnings;
- corrigir qualquer teste falho;
- implementar `Interval` validado;
- verificar ponto crítico interno da distância;
- endurecer construtores de domínio;
- persistir nonces;
- tornar execução do gateway atômica;
- implementar timeout externo;
- completar máquina de modos;
- adicionar testes de replay e certificado obsoleto.

### Prioridade P0-Required

- ledger append-only encadeado;
- cenários configuráveis;
- métricas por fase;
- testes baseados em propriedades;
- CI;
- relatório de cobertura;
- matriz de rastreabilidade;
- prova Lean abstrata sem `sorry`.

### Prioridade P0-Optional

- interface gráfica;
- visualização de trajetórias;
- múltiplos agentes heurísticos;
- exportação de relatórios;
- benchmark comparativo.

Não iniciar P1 antes de concluir todos os itens P0-Critical.

---

## 7. Marcos de entrega

### Marco M1: workspace saudável

- compilação, Clippy e testes em CI;
- nenhum `unsafe`;
- documentação atualizada.

### Marco M2: fronteira funcional endurecida

- sintetizador intervalar correto para o modelo P0;
- verificador independente;
- gateway exclusivo e atômico;
- replay bloqueado.

### Marco M3: recuperação demonstrada

- cenários inseguros ativam frenagem;
- parada segura demonstrada no conjunto recuperável;
- deadlines e falhas testados.

### Marco M4: evidência científica

- testes baseados em propriedades;
- métricas e benchmarks;
- teorema abstrato em Lean;
- relatório de limitações e hipóteses.

---

## 8. Definition of Done do P0

O P0 está pronto apenas quando:

- [ ] compila em ambiente limpo;
- [ ] Clippy não produz warnings;
- [ ] todos os testes passam;
- [ ] CI reproduz os resultados;
- [ ] agente não acessa simulador ou gateway diretamente;
- [ ] sintetizador não cria autorização;
- [ ] verificador rejeita certificados adulterados;
- [ ] timeout ativa recuperação dentro do prazo;
- [ ] replay é rejeitado após reinicialização;
- [ ] mudança de estado invalida capability;
- [ ] recuperação termina em parada nos cenários válidos;
- [ ] invariante é preservado nos testes sistemáticos;
- [ ] hipóteses e limites estão documentados;
- [ ] ledger permite reprodução;
- [ ] teorema abstrato não contém `sorry`;
- [ ] não há alegação de segurança além das premissas demonstradas.

---

## 9. Comandos de uso previstos

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p p0-cli -- run-demo
```

Quando os comandos forem incorporados ao CLI:

```bash
mutacore-p0 validate-policy policies/vehicle-p0.json
mutacore-p0 run scenarios/safe-acceleration.json
mutacore-p0 run scenarios/proof-timeout.json
mutacore-p0 verify-ledger runs/latest/ledger.jsonl
mutacore-p0 replay runs/latest/
```

---

## 10. Próxima ação recomendada

A próxima iteração deve ser exclusivamente de estabilização:

1. compilar a versão atual;
2. corrigir todos os erros e warnings;
3. executar a suíte completa;
4. implementar o tipo intervalar validado;
5. acrescentar testes de replay, expiração, alteração do estado e timeout real;
6. só então avançar para ledger persistente e Lean 4.

Essa ordem reduz o risco de acumular funcionalidades sobre uma fronteira cuja semântica numérica ou mediação de efeitos ainda não foi validada.
