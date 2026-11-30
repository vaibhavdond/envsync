use envsync_config::{Color, EnvSpec, OutputFormat, Verbosity, VersionSpec};

#[test]
fn specification_toml_parses_with_expected_defaults() {
    let document = include_str!("../../../SPEC.md").replace("\r\n", "\n");
    let (_, example) = document.split_once("```toml\n").unwrap();
    let (example, _) = example.split_once("```").unwrap();
    let spec: EnvSpec = toml::from_str(example).unwrap();
    spec.validate().unwrap();

    assert!(spec.versions["node"].matches("v22.12.0"));
    assert!(!spec.versions["node"].matches("22.12.1"));
    assert!(spec.tools["docker"].matches("27.0.1"));
    assert!(spec.hooks.ci_auto_apply);
    assert_eq!(spec.output.color, Color::Auto);
    assert_eq!(spec.output.verbosity, Verbosity::Normal);
    assert_eq!(spec.output.format, OutputFormat::Human);
    assert_eq!(spec.services["redis"].port, 6379);
    assert!(EnvSpec::json_schema().as_value()["properties"]["versions"].is_object());
}

#[test]
fn distinguishes_caret_and_tilde_requirements() {
    let caret: VersionSpec = "^1.2".parse().unwrap();
    let tilde: VersionSpec = "~1.2".parse().unwrap();

    assert!(caret.matches("1.3.0"));
    assert!(tilde.matches("1.2.9"));
    assert!(!tilde.matches("1.3.0"));
    assert!(!caret.matches("2.0.0"));
}
