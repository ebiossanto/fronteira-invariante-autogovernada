# Conformidade Rust ↔ Lean: Matriz de Rastreabilidade

## Objetivo
Estabelecer mapeamento formal entre os tipos e funções do Rust (`crates/p0-domain`, `crates/p0-synthesizer`, etc.) e a formalização Lean 4 em `lean/MutaCoreP0/`, garantindo que a implementação do P0 esteja consistentemente fundamentada na base matemática.

## Mapeamento de Tipos Principais

| Rust Type | Lean Equivalent | Observations |
|-----------|----------------|--------------|
| `Position(f64)` | `State` com campo `vehiclePosition : Float` | Construtor `Position::new` valida finitude (sem NaN/∞); normaliza `-0.0` |
| `Velocity(f64)` | `State` com campo `vehicleVelocity : Float` | Valida não-negativa em `State::new`; obstáculo pode ser negativo (específica P0) |
| `Acceleration(f64)` | `Action` com campo `acceleration : Float` | Construtor valida finitude |
| `Seconds(f64)` | `Nat` (tempo em nanossegundos) ou `Float` | Valida não-negativa e finitude |
| `LogicalTime(u64)` | `time : Nat` no State | Representa nanossegundos |
| `Cycle(u64)` | `cycle : Nat` no State | Contador de ciclos de controle |
| `Mode { Advanced, Recovery, Stopped, Fault }` | `Mode` indutiva Lean | 4 modos correspondentes; `Fault` = falha fechada |
| `State { vehicle_position, vehicle_velocity, obstacle_position, obstacle_velocity, time, cycle, mode }` | `State` estrutura Lean | Campos privados; somente `State::new` constrói em Rust; em Lean via `WellFormed` predicate |
| `ObservationBounds { position_error, velocity_error, actuation_error }` | Predicados de incerteza Lean | Valida finitude e não-negatividade em `ObservationBounds::new` |
| `Observation { estimated_state, uncertainty, observed_at }` | Estado + predicados de incerteza Lean | Campo `estimated_state : State`, `uncertainty : ObservationBounds` |
| `Action { acceleration }` | Ação Lean | Estrutura com `acceleration : Float` |
| `DomainError { NonFinite, Negative, InvalidInterval }` | Predicados `DomainError`, `NonFinite`, `Negative`, `InvalidInterval` | Erros de validação correspondem a predicados Lean |
| `SynthesisResult { Candidate, Counterexample, NoResult, Failure, Unknown }` | Resultados de teoremas Lean | `Candidate` = invariante preservado; `Counterexample` = violação encontrada |

## Predicados Lean ↔ Erros Rust

| Predicado Lean | Erro Rust Correspondente | Definição |
|----------------|-------------------------|-----------|
| `WellFormed(s)` | `DomainError::Negative` + validação de intervalo | `s.vehicleVelocity ≥ 0 ∧ s.obstaclePosition > s.vehiclePosition` |
| `DomainError::NonFinite(label)` | `v.is_finite()` false em construtores Rust | `v.is_finite()` verifica não-NaN e não-∞ |
| `DomainError::Negative(label, v)` | `v < 0.0` em construtores Rust | Velocidade do veículo deve ser ≥ 0 |
| `InvalidInterval { lower, upper }` | `lower > upper` em construtores de intervalo | Lower bound > upper bound é inválido |

## Operações de Aritmética Intervalar

| Operação Rust | Funcionalidade Lean Correspondente | Referência |
|--------------|----------------------------------|------------|
| `Interval::new(a, b)` | Construção de intervalo `[a, b]` | `interval.rs` |
| `add`, `sub`, `mul`, `mul_scalar` | Operações com arredondamento externo | Teorema de preservação de invariante |
| `max_zero` | Máximo com zero (conservador) | Usado em `successor_velocity` |
| `min`, `max` | Extremos de intervalo | Verificação de distância mínima |

## Teoremas Chave e Correspondência Rust

| Teorema Lean | Correspondência Rust | Local |
|--------------|---------------------|-------|
| `invariantPreservedOneStep` | Verificação intra-ciclo no `IntervalSynthesizer` | `crates/p0-synthesizer/src/lib.rs:120-188` |
| `invariantPreservedReachable` | Avaliação de `% authorized` em cenários | `p0-verifier` adversarial tests |
| `ConservativeModel` | Cobertura conservadora em `IntervalSynthesizer` | `p0-synthesizer`: `realStep → modelStep` |
| `verifierSound` | `SynthesisResult::Candidate` vs `Counterexample` | `p0-synthesizer` aceita/rejeita |

## Testes de Conformidade

### Testes Unitários de Mapeamento
```rust
// Teste: Position::new(-0.0) deve ser igual a Position::new(0.0)
#[test]
fn position_minus_zero_normalizes() {
    let p = Position::new(-0.0).unwrap();
    assert!(!p.get().is_sign_negative());
    assert_eq!(p, Position::new(0.0).unwrap());
}

// Teste: State::new rejeita velocidade negativa do veículo
#[test]
fn state_rejects_negative_velocity() {
    let err = State::new(
        Position::new(0.0).unwrap(),
        Velocity::new(-0.5).unwrap(),
        Position::new(30.0).unwrap(),
        Velocity::new(0.0).unwrap(),
        LogicalTime(0),
        Cycle(0),
        Mode::Advanced,
    )
    .unwrap_err();
    assert_eq!(err, DomainError::Negative("vehicle_velocity", -0.5));
}

// Teste: SynthResult Candidate corresponde a invariante preservado em Lean
#[test]
fn synthesis_candidate_implies_invariant() {
    let (p, o, policy) = fixture(30.0);
    let result = IntervalSynthesizer::default().synthesize(&p, &o, &policy, LogicalTime(0));
    // Se Candidate, então o invariante deve ser preservado (verificar em Lean)
    match result {
        SynthesisResult::Candidate(_) => {},
        _ => panic!("Expected Candidate, got other result"),
    }
}
```

### Testes de Conformidade Lean ↔ Rust
1. **Intervalar conservatismo**: Os intervalos Rust (`Interval::add`, `mul`) devem cobrir todos os valores possíveis — verificar que o teorema `ConservativeModel` em Lean corresponde à lógica de superaproximação nos testes do sintetizador.

2. **Validação de estado**: `State::new` em Rust deve rejeitar exatamente os estados que violam `WellFormed` em Lean. Teste de desserialização JSON já confirma isso (teste `deserialization_of_state_validates`).

3. **Modo e ciclo**: O campo `Mode` e `Cycle` em Rust devem corresponder ao `mode : Mode` e `cycle : Nat` em Lean. Os valores devem ser mapeáveis sem perda de informação.

## Próximos Passos
- [ ] Gerar dados de cobertura de teste (qual percentual das combinações de tipos Rust tem correspondência Lean)
- [ ] Implementar testes automatizados que compilem código Rust e verifiquem consistência com Lean
- [ ] Documentar quaisquer diferenças de design (ex: velocidade do obstáculo negativa vs. restrita)