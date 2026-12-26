use std::path::PathBuf;
use std::process::ExitCode;

use daimond_core::export_contract_schemas;
use daimond_replay::{load_fixture, run_full_suite};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--export-schemas") {
        let bundle = export_contract_schemas();
        println!("{}", serde_json::to_string_pretty(&bundle).unwrap());
        return ExitCode::SUCCESS;
    }

    let fixture_path = args
        .windows(2)
        .find(|w| w[0] == "--fixture")
        .map(|w| PathBuf::from(&w[1]))
        .unwrap_or_else(|| PathBuf::from("docs/evals/refund-pair.json"));

    let fixture = match load_fixture(&fixture_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("FAIL loading {}: {e}", fixture_path.display());
            return ExitCode::FAILURE;
        }
    };

    match run_full_suite(&fixture) {
        Ok(summary) => {
            println!("daimond-replay E01 (Paired offer isolation) v{} suite: ALL PASS", fixture.version);
            for (check, status) in summary {
                println!("  - {check}: {status}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("FAIL: {e}");
            ExitCode::FAILURE
        }
    }
}
