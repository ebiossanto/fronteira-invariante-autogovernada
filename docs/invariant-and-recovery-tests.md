# Testes de invariantes e recuperação

A suíte adicionada cobre:

- proposta segura executada sem recuperação;
- proposta insegura desviada para frenagem;
- preservação do invariante por vários ciclos;
- recuperação repetida sem aumento de velocidade;
- `NoResult` convertido em recuperação;
- contraexemplo convertido em recuperação;
- ação de recuperação igual à frenagem máxima da política;
- ação de recuperação dentro dos limites formais da política.

## Propriedades executáveis

```text
certificado válido + estado seguro -> próximo estado satisfaz o invariante
resultado desconhecido             -> recuperação
contraexemplo                       -> recuperação
recuperação                         -> velocidade não aumenta
recuperação                         -> ação permanece nos limites da política
```

Execute com:

```bash
cargo test --workspace
```
