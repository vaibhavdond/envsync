use std::{
    env,
    path::PathBuf,
    process::{Command, ExitCode},
};

use clap::{Parser, ValueEnum};

#[derive(Parser)]
struct Inputs {
    #[arg(long, default_value = "envsync.toml")]
    config: PathBuf,
    #[arg(long, value_enum, default_value = "true")]
    fail_on_drift: FailOnDrift,
}

#[derive(Clone, Copy, ValueEnum)]
enum FailOnDrift {
    True,
    False,
}

fn main() -> ExitCode {
    let inputs = Inputs::parse();
    let status = env::current_exe().and_then(|path| {
        let envsync = path.with_file_name(format!("envsync{}", env::consts::EXE_SUFFIX));
        Command::new(envsync)
            .args(["check", "--format", "sarif", "--config"])
            .arg(inputs.config)
            .status()
    });
    match status {
        Ok(status) => match status.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(1) if matches!(inputs.fail_on_drift, FailOnDrift::False) => ExitCode::SUCCESS,
            Some(1) => ExitCode::FAILURE,
            _ => ExitCode::from(2),
        },
        Err(error) => {
            eprintln!("envsync-action could not run envsync: {error}");
            ExitCode::from(2)
        }
    }
}
