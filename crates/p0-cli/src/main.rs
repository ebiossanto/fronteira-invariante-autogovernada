#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
use p0_agent::*;
use p0_domain::*;
use p0_gateway::*;
use p0_ledger::*;
use p0_obligation::*;
use p0_observer::*;
use p0_policy::*;
use p0_recovery::*;
use p0_runtime::*;
use p0_simulator::*;
use p0_synthesizer::*;
use p0_verifier::*;
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}
#[derive(Subcommand)]
enum Cmd {
    RunDemo,
    VerifyLedger { path: String },
}
fn main() {
    match Cli::parse().command {
        Cmd::RunDemo => {
            let p = VehiclePolicy::default();
            p.validate().expect("política padrão válida");
            let state = State::new(
                Position::new(0.0).unwrap(),
                Velocity::new(5.0).unwrap(),
                Position::new(30.0).unwrap(),
                Velocity::new(0.0).unwrap(),
                LogicalTime(0),
                Cycle(0),
                Mode::Advanced,
            )
            .expect("estado inicial válido");
            let mut rt = Runtime {
                agent: ConstantAgent {
                    acceleration: Acceleration::new(1.0).unwrap(),
                },
                observer: BoundedObserver::new(
                    ObservationBounds::new(0.1, 0.1, 0.05).expect("incertezas válidas"),
                ),
                synthesizer: IntervalSynthesizer::default(),
                verifier: P0Verifier::default(),
                recovery: BrakeController,
                gateway: P0Gateway::new(Simulator::new(state, p.cycle_time_s)),
                ledger: MemoryLedger::default(),
                policy: p,
                generator: P0ObligationGenerator { model_id: [2; 32] },
                agent_id: [1; 32],
            };
            let x = rt.run_cycle().expect("ciclo");
            println!(
                "invariant={} recovery={} distance={:.3}",
                x.invariant_holds, x.used_recovery, x.receipt.minimum_distance
            );
        }
        Cmd::VerifyLedger { path } => match verify_ledger_file(&path) {
            Ok(count) => println!("ledger válido: {count} registros"),
            Err(e) => {
                eprintln!("erro: {e}");
                std::process::exit(1);
            }
        },
    }
}
