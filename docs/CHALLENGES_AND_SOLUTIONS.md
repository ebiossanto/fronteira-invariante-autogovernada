# Desafios e soluções do MutaCore P0

Este documento funciona como registro de riscos de engenharia e pesquisa.

## Regra de classificação

- **Crítico:** pode invalidar a garantia central.
- **Alto:** pode causar violação ou indisponibilidade relevante.
- **Médio:** reduz auditabilidade, desempenho ou qualidade experimental.

## Riscos críticos

### Modelo não conservador

A dinâmica real pode sair da superaproximação usada na certificação.

**Tratamento:** contratos explícitos, margens conservadoras, testes de perturbação, telemetria de divergência e transição para `Fault` quando uma hipótese não for satisfeita.

### Bypass do gateway

Qualquer caminho alternativo para o atuador invalida o teorema arquitetural.

**Tratamento:** isolamento por crates e processos, capabilities, permissões mínimas e testes arquiteturais de dependência.

### Verificador não independente

Confiar nos resultados numéricos declarados pelo sintetizador torna a evidência falsificável.

**Tratamento:** o verificador reconstrói as inequações a partir da obrigação e do artefato canônico.

### Estado não recuperável

Se o sistema já ultrapassou a margem de frenagem, o fallback não garante segurança.

**Tratamento:** incluir recuperabilidade no invariante e trocar para recuperação antes de sair do conjunto recuperável.

## Riscos altos

### TOCTOU

**Tratamento:** seção crítica atômica no gateway, hash do estado e revalidação imediatamente antes da aplicação.

### Replay

**Tratamento:** nonces persistentes, ciclo monotônico e certificado de uso único.

### Timeout não preemptivo

**Tratamento:** executar síntese fora da TCB em unidade cancelável e reservar deadline independente para recuperação.

### Ponto flutuante

**Tratamento:** intervalos com arredondamento conservador; considerar ponto fixo para a versão endurecida.

### Ledger inconsistente

**Tratamento:** protocolo `Prepared/Applied/Committed`, hash encadeado e recuperação segura após reinício.

## Riscos médios

### Excesso de falsos bloqueios

**Tratamento:** medir permissividade separadamente de segurança, ajustar margens somente com dados e nunca reduzir margem para “fazer o teste passar”.

### TCB crescente

**Tratamento:** revisão periódica da fronteira de confiança e proibição de dependências reversas.

### Divergência entre prova e código

**Tratamento:** matriz de rastreabilidade, vetores compartilhados e testes de conformidade.

### Ausência de reprodutibilidade

**Tratamento:** cenários versionados, sementes fixas, recibos completos e ambiente de build registrado.
