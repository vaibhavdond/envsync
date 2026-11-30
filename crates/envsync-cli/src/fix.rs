use std::{
    env,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use envsync_config::{EnvSpec, ServiceSpec};
use envsync_core::{Category, DetectedEnvironment, Diff, ServiceStatus};

use crate::{printable, Result};

enum Step {
    Docker(Vec<String>),
    Manual(String),
}

pub struct Plan(Vec<Step>);

impl Plan {
    pub fn new(spec: &EnvSpec, actual: &DetectedEnvironment, diff: &Diff) -> Self {
        let docker_available = !spec.services.is_empty() && which::which("docker").is_ok();
        let steps = diff
            .entries
            .iter()
            .map(|entry| {
                if entry.category != Category::Service {
                    return Step::Manual(entry.fix_hint.clone());
                }
                if !docker_available {
                    return Step::Manual(format!("Install Docker before starting {}.", entry.key));
                }
                service_step(
                    &entry.key,
                    &spec.services[&entry.key],
                    actual.services.get(&entry.key),
                )
            })
            .collect();
        Self(steps)
    }

    pub fn has_commands(&self) -> bool {
        self.0.iter().any(|step| matches!(step, Step::Docker(_)))
    }

    pub fn sh(&self) -> String {
        self.render("#!/bin/sh\nset -eu\n", sh_quote, "docker", "")
    }

    pub fn powershell(&self) -> String {
        self.render(
            "# PowerShell\n$ErrorActionPreference = 'Stop'\n",
            ps_quote,
            "& 'docker'",
            "if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }\n",
        )
    }

    fn render(&self, header: &str, quote: fn(&str) -> String, docker: &str, guard: &str) -> String {
        let mut output = String::from(header);
        if self.0.is_empty() {
            output.push_str("# No fixes needed.\n");
        }
        for step in &self.0 {
            match step {
                Step::Manual(message) => {
                    output.push_str(&format!("# Manual: {}\n", printable(message)))
                }
                Step::Docker(args) => {
                    let args = args
                        .iter()
                        .map(|arg| quote(arg))
                        .collect::<Vec<_>>()
                        .join(" ");
                    output.push_str(&format!("{docker} {args}\n{guard}"));
                }
            }
        }
        output
    }

    pub fn execute_sh(&self, root: &Path) -> Result<()> {
        let shell = find_sh().ok_or("could not find sh in PATH or Git for Windows")?;
        let mut child = Command::new(shell)
            .arg("-s")
            .current_dir(root)
            .stdin(Stdio::piped())
            .spawn()?;
        let written = child
            .stdin
            .take()
            .expect("sh stdin is piped")
            .write_all(self.sh().as_bytes());
        let status = child.wait()?;
        written?;
        if !status.success() {
            return Err(io::Error::other(format!("fix script failed ({status})")).into());
        }
        Ok(())
    }
}

fn service_step(name: &str, spec: &ServiceSpec, observed: Option<&ServiceStatus>) -> Step {
    if let Some(observed) = observed {
        if !observed.running
            && observed.version.as_deref() == Some(spec.image.as_str())
            && observed.port == Some(spec.port)
        {
            return Step::Docker(vec!["start".into(), "--".into(), name.into()]);
        }
        return Step::Manual(format!(
            "Reconfigure {name} with the declared image and port."
        ));
    }
    if !spec.env.is_empty() || !spec.volumes.is_empty() || spec.health_check.is_some() {
        return Step::Manual(format!("Create {name} with the declared service settings."));
    }
    let image = spec.image.rsplit('/').next().unwrap_or_default();
    let repository = image.split([':', '@']).next().unwrap_or_default();
    let mut args = vec!["run".into(), "--detach".into(), format!("--name={name}")];
    let container_port = match repository {
        "postgres" => {
            if !env::var_os("POSTGRES_PASSWORD").is_some_and(|password| !password.is_empty()) {
                return Step::Manual(format!("Set POSTGRES_PASSWORD before creating {name}."));
            }
            args.push("--env=POSTGRES_PASSWORD".into());
            5432
        }
        "redis" => 6379,
        _ => {
            return Step::Manual(format!(
                "Create {name} with an explicit container port mapping."
            ))
        }
    };
    args.extend([
        format!("--publish=127.0.0.1:{}:{container_port}", spec.port),
        "--".into(),
        spec.image.clone(),
    ]);
    Step::Docker(args)
}

fn sh_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\"'\"'"))
}

fn ps_quote(arg: &str) -> String {
    format!(
        "'{}'",
        arg.replace(['\u{2018}', '\u{2019}'], "'")
            .replace('\'', "''")
    )
}

fn find_sh() -> Option<PathBuf> {
    which::which("sh").ok().or_else(|| {
        if !cfg!(windows) {
            return None;
        }
        let system_git = env::var_os("ProgramFiles")
            .map(PathBuf::from)
            .map(|path| path.join("Git/bin/sh.exe"));
        let user_git = dirs::data_local_dir().map(|path| path.join("Programs/Git/bin/sh.exe"));
        system_git
            .into_iter()
            .chain(user_git)
            .find(|path| path.is_file())
    })
}
