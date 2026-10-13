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
}
fn main() {
    match Cli::parse().command {
        Cmd::RunDemo => {
            let p = VehiclePolicy::default();
            let state = State {
                vehicle_position: Position::new(0.0).unwrap(),
                vehicle_velocity: Velocity::new(5.0).unwrap(),
                obstacle_position: Position::new(30.0).unwrap(),
                obstacle_velocity: Velocity::new(0.0).unwrap(),
                time: LogicalTime(0),
                cycle: Cycle(0),
                mode: Mode::Advanced,
            };
            let mut rt = Runtime {
                agent: ConstantAgent {
                    acceleration: Acceleration::new(1.0).unwrap(),
                },
                observer: BoundedObserver {
                    bounds: ObservationBounds {
                        position_error: 0.1,
                        velocity_error: 0.1,
                        actuation_error: 0.05,
                    },
                },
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
    }
}
