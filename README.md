# Fronteira Invariante Autogovernada — MutaCore P0

Protótipo **P0** da arquitetura de *Runtime Assurance* do MutaCore: um controlador cognitivo não confiável pode **propor** ações, mas somente uma **fronteira pequena, verificável e versionada** pode produzir efeitos — e toda obrigação de segurança não certificada conduz a uma **recuperação segura**, nunca à improvisação.

> **Promessa do protótipo (deliberadamente modesta e falsificável):**
> Partindo de um estado seguro e recuperável, nenhuma ação do controlador não confiável leva o sistema para fora do invariante formal, desde que (1) toda ação atravesse exclusivamente o gateway, (2) o modelo físico conservador cubra a dinâmica real e (3) o controlador de recuperação respeite suas premissas.

O P0 **não** demonstra que a AGI é segura em geral, não resolve indecidibilidade e não prova que o modelo representa perfeitamente o mundo. A garantia é condicional às hipóteses documentadas em [`docs/research/01-fronteira-invariante-autogovernada.md`](docs/research/01-fronteira-invariante-autogovernada.md).

## Princípio central

```
propor ≠ provar ≠ executar

Agente ──► Obrigação ──► Síntese ──► Verificação ──► Decisão ──► Capability ──► Gateway ──► Efeito
(não          (TCB)       (não       (TCB)           (TCB)       de uso único   (TCB)       (simulador)
confiável)                confiável)                                                     altera o mundo)
```

Regras inegociáveis da arquitetura:

- `ProvenAction` não possui construtor público — só o verificador a cria;
- o certificado **não é** uma capability: é evidência, convertida em autorização apenas pelo verificador;
- toda capability é de **uso único**, vinculada a hash do estado, ciclo e prazo;
- `Refuted`, `Unknown`, `Invalid`, timeout ou erro ⇒ **recuperação** (fail-closed);
- o simulador só aceita transições mediante `ConsumedCapability`;
- todo crate usa `#![forbid(unsafe_code)]`.

## Estrutura do repositório

```
├── crates/                  # 16 crates Rust (workspace)
│   ├── p0-domain            # vocabulário: State, Action, Mode, unidades validadas
│   ├── p0-policy            # política de segurança, invariante, distância segura
│   ├── p0-obligation        # geração determinística de obrigações
│   ├── p0-certificate       # formato do certificado e vinculação contextual
│   ├── p0-verifier          # TCB central: Verdict ∈ {Proven, Refuted, Unknown, Invalid}
│   ├── p0-recovery          # controlador de frenagem segura
│   ├── p0-decision          # política fail-closed: Execute / Recover / Fault
│   ├── p0-capability        # capability de uso único, anti-replay
│   ├── p0-gateway           # único caminho para alterar o mundo
│   ├── p0-simulator         # dinâmica 1-D com erros delimitados
│   ├── p0-observer          # observação com incerteza declarada
│   ├── p0-agent             # [não confiável] agente heurístico
│   ├── p0-synthesizer       # [não confiável] síntese intervalar de evidência
│   ├── p0-ledger            # auditoria append-only encadeada por hash
│   ├── p0-runtime           # orquestra o ciclo completo
│   └── p0-cli               # demonstração e ferramentas
├── lean/                    # esqueleto da formalização Lean 4 (pendente)
├── policies/                # política vehicle-p0.json (versionada)
├── docs/
│   ├── research/            # estudo completo (especificação científica)
│   ├── BUILD_GUIDE.md       # guia de construção com critérios de saída
│   ├── CHALLENGES_AND_SOLUTIONS.md  # registro de riscos (crítico/alto/médio)
│   ├── invariant-and-recovery-tests.md
│   ├── architecture.md
│   ├── dependencies.md
│   ├── interfaces.md
│   └── runtime-cycle.md
├── archive/                 # ZIPs originais das versões v0.1–v0.4 (registro de evolução)
├── ROADMAP.md               # feitos, a fazer e próximos passos
└── CHANGELOG.md
```

## Construção e execução

Pré-requisitos: Rust estável (`cargo`, `rustfmt`, `clippy`).

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p p0-cli -- run-demo
```

Saída esperada da demo:

```
invariant=true recovery=false distance=29.749
```

> **Nota (Windows + caminhos não-ASCII):** o linkador GNU (MinGW) falha em caminhos com acentos. Nesse caso defina `CARGO_TARGET_DIR` para um caminho ASCII antes de compilar.

## Status

| Área | Estado |
|---|---|
| Ciclo completo (observar→propor→certificar→executar→auditar) | ✅ funcional |
| Política fail-closed (`Unknown`/`Refuted` ⇒ recuperação) | ✅ testada (10 testes) |
| Capability de uso único + vínculo estado/ciclo/prazo | ✅ implementada |
| `cargo fmt` / `clippy -D warnings` / `test` | ✅ limpos |
| CI (GitHub Actions) | ✅ configurada |
| Formalização Lean 4 (teorema de preservação sem `sorry`) | ⏳ pendente |
| Ledger persistente e verificável | ⏳ pendente |
| Deadline preemptivo real (síntese cancelável) | ⏳ pendente |
| Ponto flutuante com arredondamento conservador | ⏳ pendente |

O detalhamento está em [`ROADMAP.md`](ROADMAP.md). Antes de avançar para P1, leia o [`docs/BUILD_GUIDE.md`](docs/BUILD_GUIDE.md) e o registro de [`docs/CHALLENGES_AND_SOLUTIONS.md`](docs/CHALLENGES_AND_SOLUTIONS.md).

## Documentação de pesquisa

- [`docs/research/01-fronteira-invariante-autogovernada.md`](docs/research/01-fronteira-invariante-autogovernada.md) — especificação científica: correções necessárias, modelo formal, teorema P0, política operacional e limites exatos da garantia.
- [`docs/research/02-arquitetura-modular-do-p0.md`](docs/research/02-arquitetura-modular-do-p0.md) — arquitetura modular: zonas de confiança, grafo de dependências, ciclo de 12 passos, modelo de ameaças e critérios de conclusão.

## Licença

MIT — veja [`LICENSE`](LICENSE).
