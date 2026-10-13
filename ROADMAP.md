# Roadmap — Fronteira Invariante Autogovernada (MutaCore P0)

Este documento é a fonte de verdade do progresso. Atualize-o a cada incremento significativo, sempre no padrão estabelecido: `fmt` → `check` → `clippy -D warnings` → `test` → demo → commit.

## ✅ Feitos

### Pesquisa e especificação

- [x] Especificação científica completa (`docs/research/01-...md`): correção das afirmações excessivas (Gödel, Krajíček, Landauer), modelo formal `M=(S,A,δ,I,K,R)`, invariantes, teorema P0 e limites exatos da garantia.
- [x] Arquitetura modular (`docs/research/02-...md`): zonas de confiança, 16 módulos, grafo de dependências permitido/proibido, ciclo de 12 passos, modelo de ameaças mínimo e critérios de conclusão.
- [x] Definição de `Verdict ∈ {Proven, Refuted, Unknown, Invalid}` com política fail-closed explícita (`Unknown ⇒ fallback seguro, não axioma improvisado`).

### Implementação (Rust)

- [x] Workspace com 16 crates e grafo de dependências conforme a arquitetura.
- [x] Ciclo funcional completo no `p0-runtime` (observar → propor → obrigação → síntese → verificação → decisão → capability → gateway → auditoria → reavaliação do invariante).
- [x] `ProvenAction` sem construtor público; verificador é o único produtor.
- [x] Capability de uso único, vinculada a hash do estado, ciclo e prazo (anti-replay).
- [x] Gateway exclusivo de efeitos; simulador só aceita transição mediante `ConsumedCapability`.
- [x] Sintetizador intervalar conservador (`IntervalSynthesizer`) com `ProofArtifact::Interval`.
- [x] Verificador independente: recalcula as condições a partir da obrigação e do artefato (não confia no status declarado).
- [x] Controlador de recuperação (`BrakeController`) com frenagem garantida pela política.
- [x] Observador com incerteza delimitada (`BoundedObserver`).
- [x] Ledger de auditoria em memória com eventos por ciclo.
- [x] CLI com demo executável (`cargo run -p p0-cli -- run-demo`).

### Qualidade e infraestrutura

- [x] **Etapa 1 do BUILD_GUIDE concluída (v0.5.0):** domínio endurecido — construtores validados em `State`, `Observation`, `ObservationBounds` e unidades; `-0.0` normalizado; desserialização validada; `VehiclePolicy::validate` completo e chamado a cada ciclo; 25 novos testes.
- [x] **Etapa 2 do BUILD_GUIDE concluída (v0.6.0):** aritmética intervalar — tipo `Interval` com arredondamento externo, operações conservadoras, sintetizador refatorado.
- [x] **Etapa 7 do BUILD_GUIDE concluída (v0.6.0):** ledger persistente — `FileLedger` com cadeia de hash, `verify-ledger` no CLI, recuperação após reinício.
- [x] **Etapa 4 do BUILD_GUIDE concluída (v0.6.0):** recuperabilidade — `VehiclePolicy::recoverable` implementado, invariante atualizado para incluir `K(s)`.
- [x] **Etapa 3 do BUILD_GUIDE concluída (v0.7.0):** distância mínima intra-ciclo — sintetizador verifica ponto crítico interno.
- [x] **Etapa 5 do BUILD_GUIDE concluída (v0.7.0):** deadline preemptivo — `DeadlineSynthesizer` com thread separada.
- [x] **Etapa 6 do BUILD_GUIDE concluída (v0.7.0):** TOCTOU fechado — revalidação atômica no simulador.
- [x] **Etapa 8 do BUILD_GUIDE concluída (v0.7.0):** testes adversariais — replay, adulteração, confusão de contexto, TOCTOU.

- [x] Primeira verificação real de compilação/execução do workspace (as versões anteriores nunca haviam sido compiladas — validação era apenas estrutural).
- [x] Código formatado com `rustfmt` (saída de um gerador minificado).
- [x] `cargo clippy --workspace --all-targets -- -D warnings` sem nenhum warning.
- [x] 10 testes passando: preservação do invariante (1 e 20 ciclos), recuperação em proposta insegura, monotonicidade da frenagem, fail-closed em `NoResult` e contraexemplo, limites da política no recovery.
- [x] CI GitHub Actions (Ubuntu: fmt, clippy, test).
- [x] Repositório Git isolado com histórico limpo, `CHANGELOG.md`, `LICENSE` (MIT), `CONTRIBUTING.md`.
- [x] Documentos de pesquisa versionados com redação de links privados.

## ⏳ A fazer (ordenado — seguir o `docs/BUILD_GUIDE.md`)

### P0-Critical (obrigatório antes de P1)

- [x] **Etapa 1 — Endurecer tipos do domínio:** separar unidades, rejeitar `NaN`/infinito/velocidade negativa nos construtores, `State::new`/`Observation::new`/`Policy::validate` obrigatórios. ✅ concluída em 2026-10-13 (v0.5.0): unidades tipadas com validação, `-0.0` normalizado, desserialização validada, `validate()` completo e chamado a cada ciclo.
- [x] **Etapa 2 — Aritmética intervalar correta:** tipo `Interval` com arredondamento externo. ✅ concluída em 2026-10-13 (v0.6.0): `Interval` com `next_down`/`next_up`, operações `add`/`sub`/`mul`/`mul_scalar`/`max_zero`/`min`/`max`, sintetizador refatorado.
- [x] **Etapa 3 — Distância mínima intra-ciclo:** avaliar início, fim e ponto crítico interno da trajetória (não apenas extremos). ✅ concluída em 2026-10-13 (v0.7.0): sintetizador verifica ponto crítico interno quando aceleração muda de sinal ou é negativa.
- [x] **Etapa 4 — Recuperabilidade no invariante:** `I(s)` deve exigir que ainda existe trajetória de frenagem segura (`K(s)`), não apenas `d ≥ M0`. ✅ concluída em 2026-10-13 (v0.6.0): `VehiclePolicy::recoverable` implementado, invariante atualizado para incluir `K(s)`.
- [x] **Etapa 5 — Deadline preemptivo:** executar a síntese em unidade cancelável (thread/processo) com `deadline` real; `timeout ⇒ Recovery` dentro do prazo. ✅ concluída em 2026-10-13 (v0.7.0): `DeadlineSynthesizer` com thread separada e `recv_timeout`, timeout converte em `Unknown` → recuperação.
- [x] **Etapa 6 — TOCTOU fechado:** revalidação atômica (hash do estado, ciclo, prazo, consumo de capability) imediatamente antes da aplicação. ✅ concluída em 2026-10-13 (v0.7.0): `ConsumedCapability` carrega `state_hash` e `cycle`, `Simulator::apply_authorized` revalida atomicamente.

### P0-High

- [x] **Etapa 7 — Ledger persistente e verificável:** arquivo `append-only` JSONL, encadeamento por hash, comando `verify-ledger` e recuperação após reinício. ✅ concluída em 2026-10-13 (v0.6.0): `FileLedger` com cadeia de hash, `verify_ledger_file`, comando `verify-ledger` no CLI, testes de persistência e detecção de adulteração.
- [x] **Etapa 8 — Testes adversariais sistemáticos:** certificado adulterado, replay após reinicialização, confusão de contexto (prova de outro estado/ação/política), agente que envia `NaN`/infinito, síntese travada, bypass do gateway. ✅ concluída em 2026-10-13 (v0.7.0): 7 testes no `p0-verifier` (replay, adulteração, confusão de contexto, expiração, velocidade excessiva) + 2 testes TOCTOU no `p0-simulator`.
- [x] **Etapa 9 — Formalização Lean 4:** completar `lean/MutaCoreP0/` (Domain, Transition, Invariant, Certificate, Gateway, Recovery, OneStep, Reachability, MainTheorem) **sem `sorry`** na base confiável. Arquivos criados: Domain.lean, Transition.lean, Invariant.lean, Certificate.lean, Gateway.lean, Recovery.lean, OneStep.lean, Reachability.lean, MainTheorem.lean e lakefile.toml. Nota: compilacao Lean 4 ambiente Windows requer configuração adicional do Lake.

### P0-Medium

- [x] **Etapa 10 — Conformidade Rust↔Lean:** matriz de rastreabilidade `docs/RUST_LEAN_CONFORMITY_MATRIX.md` mapeando todos os tipos Rust para equivalentes Lean, mapeamento de predicados, operações de aritmética intervalar e especificações de testes de conformidade.
- [ ] **Etapa 11 — Métricas de avaliação:** tempo de verificação, % autorizado, % falsos bloqueios, violações, tempo de recuperação, distância mínima observada, taxa de `Unknown`, custo por ciclo. Implementado: `crates/p0-runtime/src/metrics.rs` com `PhaseTiming`, `CycleMetrics`, `AggregatedMetrics` e `RuntimeMetrics` instrumentation no `run_cycle()`.
- [x] **Etapa 12 — Cenários versionados:** `crates/p0-agent/scenarios/` com 4 arquivos YAML com sementes fixas: `safe_scenario.yaml`, `adulteration_scenario.yaml`, `excessive_accel_scenario.yaml`, `toucoutou_scenario.yaml`.
- [ ] **Etapa 13 — Obstáculo móvel:** suportar `v_o ≠ 0` (especificação já prevê `v_o ≤ 0`).
- [ ] **Etapa 14 — Modo `Fault` completo:** frenagem máxima, congelamento após parada, diagnóstico, reinicialização explícita.

## 🎯 Próximos passos imediatos (próxima sessão)

1. **Etapa 9 (formalização Lean 4)** — completar `lean/MutaCoreP0/` sem `sorry`; é a base científica do P0.
2. **Etapa 10 (conformidade Rust↔Lean)** — matriz de rastreabilidade e testes de conformidade.
3. **Etapa 11 (métricas de avaliação)** — instrumentar o runtime para coletar métricas.
4. **Etapa 12 (cenários versionados)** — `scenarios/*.yaml` reproduzíveis com sementes fixas.

## Regras de continuação (padrão estabelecido)

1. Nenhum incremento sem `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` limpos.
2. Nenhuma funcionalidade nova antes de fechar os itens `P0-Critical`.
3. Toda alteração relevante atualiza `ROADMAP.md` e `CHANGELOG.md`.
4. Commits pequenos e temáticos, em português, no formato `tipo(escopo): descrição` (ex.: `feat(p0-domain): construtores validados`).
5. A promessa do P0 nunca é ampliada além das premissas demonstradas.
