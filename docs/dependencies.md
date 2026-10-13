# Dependências
```mermaid
graph TD
agent-->runtime
observer-->runtime
runtime-->obligation
runtime-->synthesizer
synthesizer-->certificate
runtime-->verifier
verifier-->decision
recovery-->decision
decision-->capability
capability-->gateway
gateway-->simulator
runtime-->ledger
```
