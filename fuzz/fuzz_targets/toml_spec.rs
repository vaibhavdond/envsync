#![no_main]

use envsync_config::EnvSpec;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    if let Ok(spec) = toml::from_str::<EnvSpec>(input) {
        let _ = spec.validate();
    }
});
