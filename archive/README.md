# Arquivo histórico de versões

Esta pasta preserva os pacotes ZIP originais entregues durante a evolução do protótipo, antes da consolidação em Git (outubro de 2026). Eles são mantidos como **registro de evolução**; o código canônico e mantido é a raiz do repositório.

| Pacote | Data | Conteúdo |
|---|---|---|
| `mutacore-p0-base.zip` | 2026-10-12 | Workspace base: 16 crates como esqueleto, docs de arquitetura/dependências/interfaces, política inicial e esqueleto Lean 4. Nunca compilado no ambiente de origem. |
| `mutacore-p0-v0.2.zip` | 2026-10-12 | Ciclo funcional do runtime, sintetizador intervalar, componentes conectados (agente, observador, verificador, recovery, gateway, ledger) e demo no CLI. |
| `mutacore-p0-v0.3-tests.zip` | 2026-10-12 | Adição de 10 testes: preservação do invariante, acionamento de recuperação, fail-closed em `NoResult`/contraexemplo, monotonicidade da frenagem. |
| `mutacore-p0-v0.4-build-guide.zip` | 2026-10-13 | `docs/BUILD_GUIDE.md` (guia de construção com critérios de saída) e `docs/CHALLENGES_AND_SOLUTIONS.md` (registro de riscos). |

## Notas

- O código da **v0.4** é a base do repositório atual (v0.4.0), após formatação `rustfmt` e correção de warnings — ver `CHANGELOG.md`.
- O esqueleto **Lean 4** foi recuperado do pacote base (a v0.2–v0.4 não o incluíam).
- `docs/architecture.md` e `docs/interfaces.md` também vieram do pacote base.
- Diferenças entre versões: use `unzip` e compare; o histórico Git cobre apenas a consolidação em diante.
