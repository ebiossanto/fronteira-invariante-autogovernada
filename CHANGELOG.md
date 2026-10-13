# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).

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
