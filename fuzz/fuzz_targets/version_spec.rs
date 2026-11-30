#![no_main]

use envsync_config::VersionSpec;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let (requirement, observed) = input.split_once('\n').unwrap_or((input, input));
    if let Ok(spec) = requirement.parse::<VersionSpec>() {
        let _ = spec.matches(observed);
    }
});
