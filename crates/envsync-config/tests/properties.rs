use envsync_config::{ConfigError, EnvSpec, VersionSpec};
use proptest::prelude::*;
use semver::VersionReq;

proptest! {
    #[test]
    fn exact_matches_precedence(
        major in 0u16..100, minor in 0u16..100, patch in 0u16..100,
        pre in prop::option::of(0u16..100), build in "[a-z][a-z0-9]{0,8}",
    ) {
        let mut expected = format!("{major}.{minor}.{patch}");
        if let Some(pre) = pre {
            expected.push_str(&format!("-rc.{pre}"));
        }
        let spec = expected.parse::<VersionSpec>().unwrap();
        let actual = format!(" v{expected}+{build} ");
        let different = format!("{major}.{minor}.{}", patch + 1);
        prop_assert!(spec.matches(&actual));
        prop_assert!(!spec.matches(&different));
        prop_assert!(VersionSpec::Latest.matches(&actual));
    }

    #[test]
    fn ranges_agree_with_semver(
        operator in prop::sample::select(vec![">=", "^", "~"]),
        bounds in (0u8..5, 0u8..5, 0u8..5),
        observed in (0u8..6, 0u8..6, 0u8..6),
        pre in prop::option::of(0u8..5),
    ) {
        let requirement = format!("{operator}{}.{}.{}", bounds.0, bounds.1, bounds.2);
        let spec = requirement.parse::<VersionSpec>().unwrap();
        let mut actual = format!("{}.{}.{}", observed.0, observed.1, observed.2);
        if let Some(pre) = pre {
            actual.push_str(&format!("-rc.{pre}"));
        }
        prop_assert_eq!(
            spec.matches(&actual),
            VersionReq::parse(&requirement).unwrap().matches(&actual.parse().unwrap())
        );
    }

    #[test]
    fn rejects_invalid_observed_versions(invalid in "[a-z]{1,16}[^0-9]{0,8}") {
        prop_assert!(!VersionSpec::Latest.matches(&invalid));
        prop_assert!(!VersionSpec::Exact("1.2.3".into()).matches(&invalid));
    }
}

#[test]
fn semver_edges_and_toml_round_trip() {
    let version: VersionSpec = " 1.2 ".parse().unwrap();
    assert!(version.matches("1.2.0+vendor"));
    assert!(!version.matches("1.2.0-rc.1"));
    assert_eq!(version.to_string(), "1.2");
    assert_eq!(VersionSpec::Latest.to_string(), "latest");
    assert!(!VersionSpec::Range("invalid".into()).matches("1.2.3"));
    assert!(!VersionSpec::Exact("invalid".into()).matches("1.2.3"));
    for invalid in ["", "1.02.3", "1.2.3-01", "1.2.3+", "1.2.3.4", ">=nah"] {
        assert!(!VersionSpec::Latest.matches(invalid));
        assert!(invalid.parse::<VersionSpec>().is_err());
    }
    let spec: EnvSpec =
        toml::from_str("[versions]\nnode = 'latest'\n[tools]\ndocker = '~27.1'").unwrap();
    assert_eq!(
        toml::from_str::<EnvSpec>(&toml::to_string(&spec).unwrap()).unwrap(),
        spec
    );
}

#[test]
fn file_loading_classifies_invalid_input() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("envsync.toml");
    assert!(matches!(
        EnvSpec::from_file(&path),
        Err(ConfigError::Read(_))
    ));
    for input in [
        "[versions",
        "[versions]\nnode = 'garbage'",
        "[unknown]\nfoo = true",
    ] {
        std::fs::write(&path, input).unwrap();
        assert!(matches!(
            EnvSpec::from_file(&path),
            Err(ConfigError::Parse(_))
        ));
    }
    for input in [
        "[services]\ncache = { image = 'redis', port = 0 }",
        "[services]\ncache = { image = '   ', port = 6379 }",
        "[env_vars]\nrequired = ['INVALID=NAME']",
        "[env_vars]\noptional = [' ']",
    ] {
        std::fs::write(&path, input).unwrap();
        let error = EnvSpec::from_file(&path).unwrap_err();
        assert!(matches!(error, ConfigError::Validation(_)));
        assert!(error.to_string().contains("invalid configuration"));
    }
    std::fs::write(
        &path,
        "[services]\ncache = { image = 'redis', port = 6379 }",
    )
    .unwrap();
    assert_eq!(
        EnvSpec::from_file(&path).unwrap().services["cache"].port,
        6379
    );
}
