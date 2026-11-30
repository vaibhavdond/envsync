use std::{
    env, fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
const NODE_SPEC: &str = include_str!("../fixtures/node-drift/envsync.toml");
const SERVICE_SPEC: &str = include_str!("../fixtures/service-drift/envsync.toml");

struct Project(PathBuf);

impl Project {
    fn new(config: &str) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!(
            "envsync-{}-{}-{sequence}",
            std::process::id(),
            now.as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        fs::write(fixture.0.join("envsync.toml"), config).unwrap();
        fixture
    }

    fn stub(&self, name: &str, posix: &str, windows: &str) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let _ = windows;
            let path = self.0.join(name);
            fs::write(&path, format!("#!/bin/sh\n{posix}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        #[cfg(windows)]
        {
            let _ = posix;
            let batch = windows.replace('\n', "\r\n");
            fs::write(
                self.0.join(format!("{name}.cmd")),
                format!("@echo off\r\n{batch}\r\n"),
            )
            .unwrap();
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_envsync"))
            .args(args)
            .current_dir(&self.0)
            .env("PATH", &self.0)
            .env_remove("ENVSYNC_FIXTURE_DATABASE")
            .env_remove("ENVSYNC_FIXTURE_CACHE")
            .output()
            .unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_status(output: &Output, expected: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn node_drift_uses_active_binary_even_when_nvmrc_matches() {
    let project = Project::new(NODE_SPEC);
    fs::write(
        project.0.join(".nvmrc"),
        include_str!("../fixtures/node-drift/.nvmrc"),
    )
    .unwrap();
    project.stub("node", "echo v20.11.1", "echo v20.11.1");

    let output = project.run(&["check", "--format", "json", "--verbose"]);
    assert_status(&output, 1);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let node = &report["entries"][0];
    assert_eq!(node["category"], "runtime");
    assert_eq!(node["key"], "node");
    assert_eq!(node["expected"], "22.12.0");
    assert_eq!(node["actual"], "20.11.1");
    assert!(String::from_utf8_lossy(&output.stderr).contains("22.12.0 from Nvmrc"));
}

#[test]
fn dry_run_prints_both_shells_without_creating_a_service() {
    let project = Project::new(SERVICE_SPEC);
    project.stub(
        "docker",
        "if [ \"$1\" = container ]; then exit 0; fi\necho changed > mutation.log",
        "if \"%1\"==\"container\" exit /b 0\necho changed > mutation.log",
    );
    let output = project.run(&["apply", "--dry-run"]);
    assert_status(&output, 0);
    let preview = String::from_utf8(output.stdout).unwrap();
    assert!(preview.contains("#!/bin/sh"));
    assert!(preview.contains("# PowerShell"));
    assert!(preview.contains("docker 'run' '--detach' '--name=redis'"));
    assert!(preview.contains("& 'docker' 'run'"));
    assert!(preview.contains("--publish=127.0.0.1:6379:6379"));
    assert!(!project.0.join("mutation.log").exists());
}

#[test]
fn sarif_reports_source_locations_including_inline_requirements() {
    let project = Project::new(NODE_SPEC);
    project.stub("node", "echo v20.11.1", "echo v20.11.1");

    let output = project.run(&["check", "--format", "sarif"]);
    assert_status(&output, 1);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["version"], "2.1.0");
    let results = report["runs"][0]["results"].as_array().unwrap();
    let regions: Vec<_> = results
        .iter()
        .map(|result| {
            let physical = &result["locations"][0]["physicalLocation"];
            assert_eq!(physical["artifactLocation"]["uri"], "envsync.toml");
            &physical["region"]
        })
        .collect();
    assert_eq!(regions[0]["startLine"], 2);
    assert_eq!(regions[1]["startLine"], 5);
    assert_eq!(regions[2]["startLine"], 5);
    assert_ne!(regions[1]["startColumn"], regions[2]["startColumn"]);
}

#[test]
fn detects_all_supported_runtime_binaries() {
    let project = Project::new(
        "[versions]\npython = \"3.13.0\"\ngo = \"1.23.1\"\nrust = \"1.82.0\"\njava = \"21.0.3\"\nbun = \"1.2.1\"\ndeno = \"2.1.3\"\n",
    );
    project.stub("python", "echo Python 3.13.0", "echo Python 3.13.0");
    project.stub("go", "echo go version go1.23.1", "echo go version go1.23.1");
    project.stub("rustc", "echo rustc 1.82.0", "echo rustc 1.82.0");
    project.stub(
        "java",
        "echo 'openjdk version \"21.0.3\"' >&2",
        "echo openjdk version \"21.0.3\" 1>&2",
    );
    project.stub("bun", "echo 1.2.1", "echo 1.2.1");
    project.stub("deno", "echo deno 2.1.3", "echo deno 2.1.3");
    assert_status(&project.run(&["check"]), 0);
}

#[test]
fn utility_commands_work_and_init_preserves_existing_files() {
    let project = Project::new("");
    let schema = project.run(&["schema"]);
    assert_status(&schema, 0);
    let schema: Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert!(schema["properties"]["versions"].is_object());

    let completions = project.run(&["completions", "bash"]);
    assert_status(&completions, 0);
    assert!(String::from_utf8_lossy(&completions.stdout).contains("_envsync"));
    assert_status(&project.run(&["doctor"]), 0);

    let init = project.run(&["init", "--config", "example.toml"]);
    assert_status(&init, 0);
    let path = project.0.join("example.toml");
    let config = fs::read_to_string(&path).unwrap();
    assert!(config.contains("node = \"22.12.0\""));
    assert_status(&project.run(&["init", "--config", "example.toml"]), 2);
    assert_eq!(fs::read_to_string(path).unwrap(), config);
    assert_status(&project.run(&["check"]), 0);
}
