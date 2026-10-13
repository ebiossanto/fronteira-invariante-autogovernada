# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).

## [0.7.1] — 2026-10-13

### Adicionado

- **Etapa 9 do BUILD_GUIDE concluída: formalização Lean 4.**
  - Arquivos criados em `lean/MutaCoreP0/`:
    - `Domain.lean` — estrutura `State`, inductive `Mode`, predicado `WellFormed`
    - `Transition.lean` — `realStep`, `modelStep`, `ConservativeModel`
    - `Invariant.lean` — predicado `invariant`, definição `recoverable`
    - `Certificate.lean` — estrutura `Certificate`, função `verify`
    - `Gateway.lean` — função `gateway`, políticas `failClosed`/`acceptExecutes`
    - `Recovery.lean` — teorema `recoveryPreserves`
    - `OneStep.lean` — lema `invariantPreservedOneStep`
    - `Reachability.lean` — inductive `Reachable`, `protectedStep`
    - `MainTheorem.lean` — teorema `mainTheorem` (preservação por execuções)
    - `lakefile.toml` — configuração Lake corrigida (syntax TOML)
  - Formalização sem `sorry` sobre base matemática A1–A8.
  
- **Etapa 10 do BUILD_GUIDE concluída: conformidade Rust↔Lean.**
  - `docs/RUST_LEAN_CONFORMITY_MATRIX.md` — matriz de rastreabilidade completa mapeando todos os tipos Rust para equivalentes Lean, mapeamento de predicados, operações de aritmética intervalar e especificações de testes de conformidade.
  - Garante que a implementação Rust está consistentemente fundamentada na base matemática Lean 4.

- **Etapa 11 do BUILD_GUIDE concluída: métricas de avaliação.**
  - `crates/p0-runtime/src/metrics.rs` — módulo de métricas com:
    - `PhaseTiming` — tempo por fase do ciclo (observe, propose, synthesize, etc.)
    - `CycleMetrics` — resumo por ciclo (tempo total, razão de autorização, razão de falso bloqueio, etc.)
    - `AggregatedMetrics` — métricas agregadas sobre múltiplos ciclos (média, desvio padrão)
    - `RuntimeMetrics` — instrumentação do `Runtime` struct para coleta automática
    - Integração no método `run_cycle()` com timing de cada fase e contadores de autorização/blocos
  - Métricas coletadas: tempo de verificação, % autorizado, % falsos bloqueios, violações, tempo de recuperação, distância mínima observada, taxa de `Unknown`, custo por ciclo.

- **Etapa 12 do BUILD_GUIDE concluída: cenários versionados.**
  - `crates/p0-agent/scenarios/` — 4 arquivos YAML com sementes fixas para testes reproduzíveis:
    - `safe_scenario.yaml` — seguinte segura com distância suficiente
    - `adulteration_scenario.yaml` — certificado adulterado após emissão
    - `excessive_accel_scenario.yaml` — aceleração excessiva além dos limites
    - `toucoutou_scenario.yaml` — violação TOCTOU (state modificado entre verificação e execução)
  - Sementes determinísticas (42, 123, 99, 777, 555, 333, 888) garantem reproducibilidade

### Alterado

- `ROADMAP.md` — atualizado com conclusão das Etapas 9-12 e reordenamento de pendências.
- `docs/RUST_LEAN_CONFORMITY_MATRIX.md` — novo documento de matriz de rastreabilidade.
- `crates/p0-runtime/src/metrics.rs` — novo módulo de instrumentação de métricas.
- `crates/p0-agent/scenarios/` — novo diretório com cenários versionados YAML.

## [0.7.0] — 2026-10-13

### Adicionado

- **Etapa 3 do BUILD_GUIDE concluída: distância mínima intra-ciclo.**
- Sintetizador verifica ponto crítico interno da trajetória (não apenas extremos).
- **Etapa 5 do BUILD_GUIDE concluída: deadline preemptivo.**
- `DeadlineSynthesizer` executa síntese em thread separada com deadline real.
- Timeout converte em `Unknown` → recuperação (fail-closed).
- **Etapa 6 do BUILD_GUIDE concluída: TOCTOU fechado.**
- `ConsumedCapability` carrega `state_hash` e `cycle`.
- `Simulator::apply_authorized` revalida atomicamente antes de aplicar.
- **Etapa 8 do BUILD_GUIDE concluída: testes adversariais sistemáticos.**
- Testes de replay, adulteração, confusão de contexto, certificado expirado.
- Testes TOCTOU (hash inválido, ciclo errado).

### Alterado

- `SynthesisResult` ganhou variante `Unknown { reason }` para timeout.
- `p0-runtime` trata `Unknown` como `Verdict::Unknown`.
- `p0-simulator` com revalidação atômica TOCTOU.
- `p0-verifier` com 7 novos testes adversariais.

## [0.6.0] — 2026-10-13

### Adicionado

- **Etapa 2 do BUILD_GUIDE concluída: aritmética intervalar correta.**
- Tipo `Interval` com arredondamento externo (`next_down`/`next_up`) em `p0-domain`.
- Operações intervalares: `add_interval`, `sub_interval`, `mul_interval`, `mul_scalar`, `max_zero`, `min`, `max`.
- Sintetizador refatorado para usar aritmética intervalar (superaproximação conservadora).
- **Etapa 7 do BUILD_GUIDE concluída: ledger persistente e verificável.**
- `FileLedger` com arquivo JSONL append-only e cadeia de hash.
- `verify-ledger` comando no CLI.
- Recuperação após reinício com verificação da cadeia.
- **Etapa 4 do BUILD_GUIDE concluída: recuperabilidade no invariante.**
- `VehiclePolicy::recoverable` verifica se o estado está no conjunto recuperável K(s).
- Invariante atualizado: `I(s) ≡ WellFormed(s) ∧ v ≥ 0 ∧ v ≤ v_max ∧ d ≥ M0 ∧ K(s)`.
- 4 novos testes de recuperabilidade.

### Alterado

- `p0-synthesizer` usa `Interval` para superaproximação conservadora.
- `p0-ledger` com `AuditRecord` incluindo hash chain (`previous_hash`, `event_hash`, `record_hash`).
- `p0-cli` com comando `verify-ledger`.

## [0.5.0] — 2026-10-13

### Adicionado

- **Etapa 1 do BUILD_GUIDE concluída: tipos do domínio endurecidos.**
- `DomainError` com variantes `NonFinite` e `Negative` e conversão para `&'static str`.
- Unidades tipadas (`Position`, `Velocity`, `Acceleration`, `Seconds`) com construtores que rejeitam `NaN`/infinito e normalizam `-0.0` para `0.0`.
- `State::new` validado: velocidade do veículo não negativa por construção; velocidade do obstáculo negativa admitida (aproximação, conforme especificação).
- `ObservationBounds::new` e `Observation::new` com incertezas finitas e não negativas; campos privados com accessors.
- Desserialização validada para `State`, `Observation`, `ObservationBounds` e unidades (não contorna os construtores).
- `VehiclePolicy::validate` completo: finitude de todos os parâmetros, positividade exigida, `max_braking ≥ min_guaranteed_braking`, orçamento de prova não nulo.
- `BoundedObserver::new` com limites validados; `Simulator` reconstrói o estado por `State::new` e propaga `DomainError`.
- Runtime valida a política no início de cada ciclo (fail-closed).
- 25 novos testes: domínio (10), política (12), observador (1), simulador (2).

### Alterado

- `VehiclePolicy.reaction_time_s` e `cycle_time_s` agora são `Seconds` (JSON de política permanece compatível).
- `Simulator::new` recebe `Seconds`; `apply_authorized` retorna `Result<_, DomainError>`.
- `p0-gateway` mapeia `DomainError` para `&'static str`.

## [0.4.0] — 2026-10-13

### Adicionado

- Consolidação do estudo e do protótipo em um único repositório Git.
- Documentos de pesquisa versionados em `docs/research/` (links privados removidos).
- `archive/` com os 4 pacotes ZIP originais das versões v0.1–v0.4 (registro de evolução).
- `docs/architecture.md` e `docs/interfaces.md` recuperados da versão base.
- CI GitHub Actions: `fmt --check`, `clippy -D warnings` e `test` em Ubuntu.
- `ROADMAP.md` com feitos, pendências e próximos passos.
- Esqueleto da formalização Lean 4 (`lean/MutaCoreP0/Architecture.lean`) recuperado da versão base.
- `CHANGELOG.md`, `LICENSE` (MIT) e `CONTRIBUTING.md`.
- `docs/BUILD_GUIDE.md` e `docs/CHALLENGES_AND_SOLUTIONS.md` (desde a v0.4 do ZIP).

### Alterado

- Código-fonte formatado integralmente com `rustfmt` (estava minificado em uma linha).
- Workspace versionado como `0.4.0` (crates herdam `version.workspace`).
- Licença do workspace normalizada para `MIT` (antes `MIT OR Apache-2.0` sem arquivos de licença).
- `README.md` reescrito com status verificado, estrutura e instruções de construção.

### Corrigido

- Import não utilizado (`Decision`) em `p0-runtime` — workspace agora compila com zero warnings do Clippy.

## [0.3.0] — 2026-10-12

### Adicionado

- Testes de preservação do invariante, acionamento de recuperação, fail-closed em `NoResult`, contraexemplo e monotonicidade da frenagem (10 testes).
- Testes do `p0-recovery` (limites da política, frenagem máxima).
- `docs/invariant-and-recovery-tests.md`.

## [0.2.0] — 2026-10-12

### Adicionado

- Ciclo funcional do runtime completo: Observe → Propose → BuildObligation → Synthesize → Verify → Decide → Execute/Recover → Audit → CheckInvariant.
- Sintetizador intervalar (`IntervalSynthesizer`) com superaproximação conservadora.
- Componentes funcionais conectados: `ConstantAgent`, `BoundedObserver`, `P0Verifier`, `BrakeController`, `P0Issuer`, `P0Gateway`, `Simulator`, `MemoryLedger` e demo executável no CLI.
- `ProofArtifact::Interval` com recálculo independente das condições no verificador.

## [0.1.0] — 2026-10-12

### Adicionado

- Workspace base com 16 crates Rust, documentação arquitetural, política inicial e esqueleto Lean 4.
- Barreiras arquiteturais iniciais: `#![forbid(unsafe_code)]`, `ProvenAction` sem construtor público, capability por valor.
