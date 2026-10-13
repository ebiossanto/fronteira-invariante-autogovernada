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
- [ ] **Etapa 2 — Aritmética intervalar correta:** tipo `Interval` com arredondamento externo (nunca para dentro), normalização de `-0.0` antes do hash.
- [ ] **Etapa 3 — Distância mínima intra-ciclo:** avaliar início, fim e ponto crítico interno da trajetória (não apenas extremos).
- [ ] **Etapa 4 — Recuperabilidade no invariante:** `I(s)` deve exigir que ainda existe trajetória de frenagem segura (`K(s)`), não apenas `d ≥ M0`.
- [ ] **Etapa 5 — Deadline preemptivo:** executar a síntese em unidade cancelável (thread/processo) com `deadline` real; `timeout ⇒ Recovery` dentro do prazo.
- [ ] **Etapa 6 — TOCTOU fechado:** revalidação atômica (hash do estado, ciclo, prazo, consumo de capability) imediatamente antes da aplicação.

### P0-High

- [ ] **Etapa 7 — Ledger persistente e verificável:** arquivo `append-only` JSONL, encadeamento por hash, comando `verify-ledger` e recuperação após reinício.
- [ ] **Etapa 8 — Testes adversariais sistemáticos:** certificado adulterado, replay após reinicialização, confusão de contexto (prova de outro estado/ação/política), agente que envia `NaN`/infinito, síntese travada, bypass do gateway.
- [ ] **Etapa 9 — Formalização Lean 4:** completar `lean/MutaCoreP0/` (Domain, Transition, Invariant, Certificate, Gateway, Recovery, OneStep, Reachability, MainTheorem) **sem `sorry`** na base confiável.

### P0-Medium

- [ ] **Etapa 10 — Conformidade Rust↔Lean:** matriz de rastreabilidade e testes de conformidade comparando modelo de referência com a implementação.
- [ ] **Etapa 11 — Métricas de avaliação:** tempo de verificação, % autorizado, % falsos bloqueios, violações, tempo de recuperação, distância mínima observada, taxa de `Unknown`, custo por ciclo.
- [ ] **Etapa 12 — Cenários versionados:** `scenarios/*.yaml` reproduzíveis com sementes fixas (safe-acceleration, unsafe-acceleration, proof-timeout, stale-certificate, sensor-uncertainty, recovery-braking).
- [ ] **Etapa 13 — Obstáculo móvel:** suportar `v_o ≠ 0` (especificação já prevê `v_o ≤ 0`).
- [ ] **Etapa 14 — Modo `Fault` completo:** frenagem máxima, congelamento após parada, diagnóstico, reinicialização explícita.

## 🎯 Próximos passos imediatos (próxima sessão)

1. **Etapa 2 (aritmética intervalar correta)** — tipo `Interval` com arredondamento externo; é a base da Etapa 3.
2. Em paralelo, **Etapa 7 (ledger persistente)** é de baixo risco e alto valor para auditoria.
3. Depois **Etapa 4 (recuperabilidade no invariante)** — é a correção científica mais importante pendente na implementação.

## Regras de continuação (padrão estabelecido)

1. Nenhum incremento sem `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` limpos.
2. Nenhuma funcionalidade nova antes de fechar os itens `P0-Critical`.
3. Toda alteração relevante atualiza `ROADMAP.md` e `CHANGELOG.md`.
4. Commits pequenos e temáticos, em português, no formato `tipo(escopo): descrição` (ex.: `feat(p0-domain): construtores validados`).
5. A promessa do P0 nunca é ampliada além das premissas demonstradas.
