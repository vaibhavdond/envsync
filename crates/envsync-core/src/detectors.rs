mod node;

use std::path::Path;

use crate::{Detector, Source, VersionInfo};

pub use node::{NodeDetection, NodeDetector};

macro_rules! detector_stubs {
    ($($detector:ident => $name:literal),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, Default)]
            pub struct $detector;

            impl Detector for $detector {
                fn name(&self) -> &'static str {
                    $name
                }

                fn detect(&self, _root: &Path) -> Option<VersionInfo> {
                    None
                }

                fn priority(&self) -> &'static [Source] {
                    &[]
                }
            }
        )+
    };
}

detector_stubs!(
    PythonDetector => "python",
    GoDetector => "go",
    RustDetector => "rust",
    JavaDetector => "java",
    BunDetector => "bun",
    DenoDetector => "deno",
);
