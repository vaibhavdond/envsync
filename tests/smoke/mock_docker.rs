use std::{env, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let marker = PathBuf::from(env::var_os("ENVSYNC_SMOKE_MARKER").unwrap());
    match args.first().map(String::as_str) {
        Some("container") if args.get(1).is_some_and(|arg| arg == "ls") => {
            if marker.exists() {
                println!("redis");
            }
        }
        Some("container") if args.get(1).is_some_and(|arg| arg == "inspect") => {
            println!(
                "{}",
                r#"[{"State":{"Running":true},"Config":{"Image":"redis:7-alpine"},"HostConfig":{"PortBindings":{"6379/tcp":[{"HostPort":"6379"}]}}}]"#
            );
        }
        Some("run")
            if args.iter().any(|arg| arg == "--name=redis")
                && args.iter().any(|arg| arg == "--publish=127.0.0.1:6379:6379")
                && args.last().is_some_and(|arg| arg == "redis:7-alpine") =>
        {
            fs::write(marker, "started").unwrap();
        }
        _ => return ExitCode::from(4),
    }
    ExitCode::SUCCESS
}
