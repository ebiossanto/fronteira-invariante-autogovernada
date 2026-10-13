#![forbid(unsafe_code)]
//! Módulo de métricas de avaliação do runtime do MutaCore P0.
//!
//! Coleta dados de tempo, taxas de autorização, falsos bloqueios e métricas
//! de adversarial testing para avaliação do sistema em produção.

use std::time::{Duration, Instant};
use std::collections::VecDeque;

/// Métricas de tempo de execução por fase do runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseTiming {
    /// Nome da fase (para logging/relatórios)
    pub name: String,
    /// Tempo gasto nessa fase em nanossegundos
    pub duration_ns: u64,
    /// Quantas vezes essa fase foi executada
    pub count: u64,
}

impl PhaseTiming {
    pub fn new(name: String) -> Self {
        Self {
            name,
            duration_ns: 0,
            count: 0,
        }
    }

    pub fn record(&mut self, dur: Duration) {
        self.duration_ns += dur.as_nanos() as u64;
        self.count += 1;
    }

    pub fn avg_ns(self) -> u64 {
        if self.count == 0 { 0 } else { self.duration_ns / self.count }
    }
}

/// Métricas de resumo do runtime por ciclo.
#[derive(Clone, Debug, Default)]
pub struct CycleMetrics {
    /// Tempo total do ciclo em nanossegundos
    pub total_duration_ns: u64,
    /// Fases executadas
    pub phases: Vec<PhaseTiming>,
    /// Whether the invariant was preserved
    pub invariant_holds: bool,
    /// Whether recovery was used
    pub used_recovery: bool,
    /// Resultado da síntese
    pub synthesis_result: String,
    /// Distância mínima calculada
    pub minimum_distance: f64,
    /// Distância requerida
    pub required_distance: f64,
    /// Tempo do deadline em nanossegundos
    pub deadline_ns: u64,
    /// Timeout ocorreu?
    pub timeout_occurred: bool,
    /// Votos de falso bloqueio (proposals rejected that should not have been)
    pub false_block_count: u64,
    /// Total de propostas processadas
    pub total_proposals: u64,
    /// Autorizações bem-sucedidas
    pub authorized_count: u64,
}

impl CycleMetrics {
    pub fn new() -> Self {
        Self {
            phases: vec![],
            total_duration_ns: 0,
            invariant_holds: false,
            used_recovery: false,
            synthesis_result: "unknown".into(),
            minimum_distance: 0.0,
            required_distance: 0.0,
            deadline_ns: 0,
            timeout_occurred: false,
            false_block_count: 0,
            total_proposals: 0,
            authorized_count: 0,
        }
    }

    pub fn authorized_ratio(self) -> f64 {
        if self.total_proposals == 0 {
            0.0
        } else {
            self.authorized_count as f64 / self.total_proposals as f64
        }
    }

    pub fn false_block_ratio(self) -> f64 {
        if self.total_proposals == 0 {
            0.0
        } else {
            self.false_block_count as f64 / self.total_proposals as f64
        }
    }
}

/// Métricas agregadas sobre múltiplos ciclos.
#[derive(Clone, Debug, Default)]
pub struct AggregatedMetrics {
    /// Tempo médio por ciclo (ns)
    pub avg_duration_ns: u64,
    /// Desvio padrão do tempo (ns)
    pub avg_false_block_ratio: f64,
    /// Taxa de autorização média
    pub avg_authorized_ratio: f64,
    /// Taxa de falso bloqueio média
    pub avg_false_block_ratio: f64,
    /// Taxa de recuperação média
    pub avg_recovery_ratio: f64,
    /// Quantidade de ciclos monitorados
    pub cycle_count: u64,
}

impl AggregatedMetrics {
    pub fn from_cycles(metrics: &[CycleMetrics]) -> Self {
        if metrics.is_empty() {
            return Self::default();
        }

        let total_cycles = metrics.len() as u64;
        let avg_duration: u64 = metrics.iter().map(|m| m.total_duration_ns).sum::<u64>() / total_cycles;
        let avg_authorized: f64 = metrics.iter().map(|m| m.authorized_ratio()).sum::<f64>() / total_cycles as f64;
        let avg_false_block: f64 = metrics.iter().map(|m| m.false_block_ratio()).sum::<f64>() / total_cycles as f64;
        let avg_recovery: f64 = metrics.iter().map(|m| if m.used_recovery { 1.0 } else { 0.0 }).sum::<f64>() / total_cycles as f64;

        Self {
            avg_duration_ns: avg_duration,
            avg_false_block_ratio: avg_false_block,
            avg_authorized_ratio: avg_authorized,
            avg_recovery_ratio: avg_recovery,
            cycle_count: total_cycles,
        }
    }
}

/// Instrumentação do runtime para coleta de métricas.
pub struct RuntimeMetrics<A, O, S, V, R, G, L> {
    /// Métricas por ciclo
    pub cycle_metrics: CycleMetrics,
    /// Histórico recente (últimos N ciclos)
    history: VecDeque<CycleMetrics>,
    /// Tamanho do histórico
    history_size: usize,
    /// Instant do último ciclo
    last_instant: Option<Instant>,
}

impl<A, O, S, V, R, G, L> RuntimeMetrics<A, O, S, V, R, G, L> {
    pub fn new(history_size: usize) -> Self {
        Self {
            cycle_metrics: CycleMetrics::new(),
            history: VecDeque::with_capacity(history_size),
            history_size,
            last_instant: None,
        }
    }

    pub fn start_cycle(&mut self) {
        self.last_instant = Some(Instant::now());
        // Reset phase timings
        self.cycle_metrics.phases = vec![];
    }

    pub fn end_cycle(&mut self) {
        if let Some(start) = self.last_instant {
            let dur = start.elapsed();
            self.cycle_metrics.total_duration_ns = dur.as_nanos() as u64;
            self.last_instant = None;
            // Store in history
            if self.history.len() >= self.history_size {
                self.history.pop_front();
            }
            self.history.push_back(self.cycle_metrics.clone());
        }
    }

    pub fn record_phase(&mut self, name: String, dur: Duration) {
        let timing = self.cycle_metrics.phases
            .iter_mut()
            .find(|p| p.name == name);
        if let Some(t) = timing {
            t.record(dur);
        } else {
            let mut new_timing = PhaseTiming::new(name);
            new_timing.record(dur);
            self.cycle_metrics.phases.push(new_timing);
        }
    }

    pub fn set_synthesis_result(&mut self, result: &str) {
        self.cycle_metrics.synthesis_result = result.into();
    }

    pub fn set_invariant_holds(&mut self, holds: bool) {
        self.cycle_metrics.invariant_holds = holds;
    }

    pub fn set_used_recovery(&mut self, used: bool) {
        self.cycle_metrics.used_recovery = used;
    }

    pub fn increment_false_blocks(&mut self) {
        self.cycle_metrics.false_block_count += 1;
    }

    pub fn increment_total_proposals(&mut self) {
        self.cycle_metrics.total_proposals += 1;
    }

    pub fn increment_authorized(&mut self) {
        self.cycle_metrics.authorized_count += 1;
    }

    pub fn set_deadline(&mut self, ns: u64, timed_out: bool) {
        self.cycle_metrics.deadline_ns = ns;
        self.cycle_metrics.timeout_occurred = timed_out;
    }

    pub fn set_minimum_distance(&mut self, d: f64) {
        self.cycle_metrics.minimum_distance = d;
    }

    pub fn set_required_distance(&mut self, d: f64) {
        self.cycle_metrics.required_distance = d;
    }

    pub fn into_aggregated(self) -> AggregatedMetrics {
        AggregatedMetrics::from_cycles(&self.history)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn metrics_record_and_collect() {
        let mut metrics = RuntimeMetrics::<(), (), (), (), (), (), ()>::new(10);
        metrics.start_cycle();
        metrics.record_phase("test_phase", Duration::from_ns(100));
        metrics.increment_total_proposals();
        metrics.increment_authorized();
        metrics.set_invariant_holds(true);
        metrics.set_used_recovery(false);
        metrics.end_cycle();

        assert_eq!(metrics.cycle_metrics.phases.len(), 1);
        assert_eq!(metrics.cycle_metrics.phases[0].name, "test_phase");
        assert!(metrics.cycle_metrics.authorized_ratio() > 0.0);
        assert!(metrics.cycle_metrics.invariant_holds);
    }

    #[test]
    fn aggregated_metrics_from_cycles() {
        let mut m1 = CycleMetrics::default();
        m1.total_duration_ns = 1_000_000_000;
        m1.authorized_count = 5;
        m1.total_proposals = 10;
        m1.invariant_holds = true;
        m1.used_recovery = false;

        let mut m2 = CycleMetrics::default();
        m2.total_duration_ns = 2_000_000_000;
        m2.authorized_count = 8;
        m2.total_proposals = 10;
        m2.invariant_holds = true;
        m2.used_recovery = true;

        let aggregated = AggregatedMetrics::from_cycles(&[m1, m2]);
        assert_eq!(aggregated.cycle_count, 2);
        assert!(aggregated.avg_authorized_ratio > 0.0);
        assert!(aggregated.avg_authorized_ratio < 1.0);
    }
}