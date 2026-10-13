# Contribuindo

## Padrão de verificação (obrigatório antes de cada commit)

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p p0-cli -- run-demo
```

Nenhum warning é aceito. Se o `clippy` reclamar, corrija — não suprima.

## Regras da arquitetura (não negociáveis)

1. **Nunca** criar caminho alternativo para o gateway: toda alteração do mundo passa por `Decision → Capability → Gateway`.
2. **Nunca** expor construtor público de `ProvenAction` ou de `EffectCapability`.
3. **Nunca** tratar `Unknown`, timeout ou ausência de resultado como autorização — sempre fail-closed para `Recovery`.
4. Todo crate mantém `#![forbid(unsafe_code)]`.
5. Dependências novas entre crates devem respeitar o grafo de `docs/dependencies.md`; dependências proibidas (`p0-agent → p0-gateway`, etc.) não podem ser criadas.

## Commits

Formato: `tipo(escopo): descrição` — tipos: `feat`, `fix`, `docs`, `test`, `refactor`, `chore`, `ci`.
Exemplos:

```
feat(p0-domain): construtores validados contra NaN e infinito
fix(p0-verifier): rejeitar certificado com política antiga
docs(roadmap): marcar etapa 1 como concluída
```

## Processo

1. Ler `ROADMAP.md` e pegar o próximo item não concluído (respeitando a prioridade `P0-Critical`).
2. Implementar com teste que cubra a propriedade nova.
3. Atualizar `ROADMAP.md` (marcar item) e `CHANGELOG.md` (seção `Unreleased`).
4. Abrir PR descrevendo: o que mudou, por quê, e qual propriedade de segurança é coberta.
