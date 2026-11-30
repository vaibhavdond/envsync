use std::{env, ffi::OsString, fs, os::unix::fs::PermissionsExt, path::Path};

use envsync_config::EnvSpec;

use crate::{scan, Category, Detector, Diff, Differ, NodeDetector, ServiceStatus, Source};

struct Environment(Vec<(&'static str, Option<OsString>)>);

impl Environment {
    fn isolate(path: &Path) -> Self {
        let names = [
            "PATH",
            "NVM_BIN",
            "ENVSYNC_TEST_SET",
            "ENVSYNC_TEST_EMPTY",
            "ENVSYNC_TEST_MISSING",
        ];
        let guard = Self(
            names
                .into_iter()
                .map(|name| (name, env::var_os(name)))
                .collect(),
        );
        env::set_var("PATH", path);
        env::remove_var("NVM_BIN");
        env::set_var("ENVSYNC_TEST_SET", "private fixture value");
        env::set_var("ENVSYNC_TEST_EMPTY", "");
        env::remove_var("ENVSYNC_TEST_MISSING");
        guard
    }
}

impl Drop for Environment {
    fn drop(&mut self) {
        for (name, value) in &self.0 {
            match value {
                Some(value) => env::set_var(name, value),
                None => env::remove_var(name),
            }
        }
    }
}

fn stub(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

// Keep PATH-dependent scenarios in one test so concurrent core tests do not
// contend over the process environment.
#[test]
fn scans_and_diffs_an_isolated_environment() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let bin = root.join("v22.12.0/bin");
    fs::create_dir_all(&bin).unwrap();
    let _environment = Environment::isolate(&bin);
    stub(&bin, "node", "echo v22.12.0");
    let detector = NodeDetector;
    assert_eq!(detector.name(), "node");
    assert_eq!(detector.priority().len(), 8);
    assert_eq!(detector.detect(root).unwrap().version, "22.12.0");

    for (filename, contents, source) in [
        (".nvmrc", "# comment\nlts/*", Source::Nvmrc),
        (".node-version", "22.12.0", Source::NodeVersion),
        (
            ".tool-versions",
            "python 3.13.0\nnodejs 22.12.0",
            Source::ToolVersions,
        ),
        ("mise.toml", "[tools]\nnode = '22.12.0'", Source::Mise),
        (
            "mise.toml",
            "[tools]\nnode = {version = '22.12.0'}",
            Source::Mise,
        ),
        (
            "package.json",
            r#"{"volta":{"node":"22.12.0"}}"#,
            Source::Volta,
        ),
    ] {
        let path = root.join(filename);
        fs::write(&path, contents).unwrap();
        let node = detector.inspect(root);
        assert_eq!(node.selection.unwrap().source, source);
        assert!(node.diagnostics.is_empty());
        fs::remove_file(path).unwrap();
    }

    let nvmrc = root.join(".nvmrc");
    fs::create_dir(&nvmrc).unwrap();
    assert_eq!(detector.inspect(root).diagnostics.len(), 1);
    fs::remove_dir(&nvmrc).unwrap();
    fs::write(&nvmrc, "invalid pin").unwrap();
    fs::write(root.join("mise.toml"), "[tools").unwrap();
    fs::write(root.join("package.json"), "{").unwrap();
    for (manager, output, source) in [
        ("fnm", "v22.12.0", Source::Fnm),
        ("nvm", "v22.12.0", Source::Nvm),
        ("asdf", "nodejs 22.12.0 .tool-versions", Source::Asdf),
    ] {
        stub(&bin, manager, &format!("echo '{output}'"));
        let node = detector.inspect(root);
        assert_eq!(node.selection.unwrap().source, source);
        assert_eq!(node.diagnostics.len(), 3);
        fs::remove_file(bin.join(manager)).unwrap();
    }
    env::set_var("NVM_BIN", &bin);
    assert_eq!(
        detector.inspect(root).selection.unwrap().source,
        Source::Nvm
    );

    stub(&bin, "python3", "echo 'Python 3.13.0'");
    for (detector, name) in [
        (&crate::PythonDetector as &dyn Detector, "python"),
        (&crate::GoDetector, "go"),
        (&crate::RustDetector, "rust"),
        (&crate::JavaDetector, "java"),
        (&crate::BunDetector, "bun"),
        (&crate::DenoDetector, "deno"),
    ] {
        assert_eq!(detector.name(), name);
        assert_eq!(detector.priority(), &[Source::System]);
        assert_eq!(detector.detect(root).is_some(), name == "python");
    }
    stub(
        &bin,
        "kubectl",
        r#"echo '{"clientVersion":{"gitVersion":"v1.30.1"}}'"#,
    );
    stub(
        &bin,
        "go",
        "test \"$GOTOOLCHAIN\" = local && echo 'go version go1.23.1'",
    );
    stub(&bin, "java", "echo 'openjdk version \"21.0.3\"' >&2");
    stub(
        &bin,
        "docker",
        r#"
case "$2" in
  ls) printf 'cache\nbroken\n';;
  inspect)
    case "$4" in
      cache) echo '[{"State":{"Running":true},"Config":{"Image":"redis"},"HostConfig":{"PortBindings":{"6379/tcp":[{"HostPort":"6000"},{"HostPort":"6379"}]}}}]';;
      broken) echo '[{"State":{"Running":false},"Config":{"Image":"old"},"HostConfig":{"PortBindings":null}}]';;
    esac;;
  *) exit 4;;
esac
"#,
    );
    let spec: EnvSpec = toml::from_str(
        r#"
[versions]
node = "22.12.0"
go = "1.23.1"
python = "3.14.0"
java = "21.0.3"
[tools]
kubectl = ">=1.30"
unknown-tool = "latest"
[env_vars]
required = ["ENVSYNC_TEST_SET", "ENVSYNC_TEST_EMPTY", "ENVSYNC_TEST_MISSING"]
optional = ["OPTIONAL_FIXTURE_VAR"]
[services]
cache = { image = "redis", port = 6379 }
broken = { image = "redis", port = 6000 }
absent = { image = "redis", port = 6379 }
unknown = { image = "redis", port = 6379 }
"#,
    )
    .unwrap();
    let mut scanned = scan(&spec, root).unwrap();
    assert!(scanned
        .diagnostics
        .iter()
        .any(|message| message.contains("Node selection")));
    assert_eq!(scanned.actual.services["cache"].port, Some(6379));
    assert!(!scanned.actual.services["broken"].running);
    assert_eq!(scanned.actual.tools["kubectl"].version, "1.30.1");
    scanned.actual.services.insert(
        "unknown".into(),
        ServiceStatus {
            running: true,
            version: None,
            port: None,
        },
    );
    let diff = Differ::diff(&spec, &scanned.actual);
    assert!(diff.has_errors());
    assert!(!Diff::default().has_errors());
    assert_eq!(diff.entries.len(), 7);
    assert_eq!(diff.entries[0].category, Category::Runtime);
    assert_eq!(diff.entries[0].actual.as_deref(), Some("3.13.0"));
    assert_eq!(
        diff.entries.last().unwrap().actual.as_deref(),
        Some("running unknown image on port unknown")
    );
    let report = serde_json::to_string(&diff).unwrap();
    assert!(!report.contains("private fixture value"));
    assert_eq!(serde_json::from_str::<Diff>(&report).unwrap(), diff);

    let node: EnvSpec = toml::from_str("[versions]\nnode = 'latest'").unwrap();
    stub(&bin, "node", "echo bad");
    assert!(scan(&node, root)
        .unwrap_err()
        .to_string()
        .contains("node --version"));
    stub(&bin, "node", "exit 1");
    assert!(detector.inspect(root).active.is_none());
    fs::remove_file(bin.join("node")).unwrap();
    assert!(scan(&node, root).unwrap().actual.runtimes.is_empty());

    for (input, name, body, message) in [
        (
            "[tools]\n'no/path' = 'latest'",
            "other",
            "exit 0",
            "invalid executable name",
        ),
        (
            "[tools]\ntest-tool = 'latest'",
            "test-tool",
            "exit 9",
            "could not complete",
        ),
        (
            "[tools]\ntest-tool = 'latest'",
            "test-tool",
            "echo bad",
            "version response",
        ),
        (
            "[tools]\nkubectl = 'latest'",
            "kubectl",
            "echo bad",
            "kubectl client version response",
        ),
        (
            "[services]\ncache = { image = 'redis', port = 6379 }",
            "docker",
            "exit 2",
            "docker container ls",
        ),
    ] {
        stub(&bin, name, body);
        let spec = toml::from_str(input).unwrap();
        assert!(scan(&spec, root).unwrap_err().to_string().contains(message));
    }
    let service = toml::from_str("[services]\ncache = { image = 'redis', port = 6379 }").unwrap();
    for (inspect, message) in [
        ("[]", "Docker container inspection"),
        ("bad", "parse Docker container"),
    ] {
        stub(
            &bin,
            "docker",
            &format!("if [ \"$2\" = ls ]; then echo cache; else echo '{inspect}'; fi"),
        );
        assert!(scan(&service, root)
            .unwrap_err()
            .to_string()
            .contains(message));
    }
    fs::remove_file(bin.join("docker")).unwrap();
    assert!(scan(&service, root).unwrap().actual.services.is_empty());
}
