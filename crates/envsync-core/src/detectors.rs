mod node;

use std::path::Path;

use crate::{scan::probe_runtime, Detector, Source, VersionInfo};

pub use node::{NodeDetection, NodeDetector};

macro_rules! system_detectors {
    ($($detector:ident => $name:literal),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, Default)]
            pub struct $detector;

            impl Detector for $detector {
                fn name(&self) -> &'static str {
                    $name
                }

                fn detect(&self, root: &Path) -> Option<VersionInfo> {
                    probe_runtime($name, root).ok().flatten()
                }

                fn priority(&self) -> &'static [Source] {
                    &[Source::System]
                }
            }
        )+
    };
}

system_detectors!(
    PythonDetector => "python",
    GoDetector => "go",
    RustDetector => "rust",
    JavaDetector => "java",
    BunDetector => "bun",
    DenoDetector => "deno",
);
