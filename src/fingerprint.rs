//! Browser fingerprint generation
//! 
//! Generates realistic browser fingerprint profiles for anti-detection.

use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

/// Browser fingerprint profile
#[derive(Clone, Debug)]
pub struct Fingerprint {
    /// Canvas fingerprint seed (for generating canvas hash)
    pub canvas_seed: u64,
    /// WebGL renderer string
    pub webgl_renderer: String,
    /// WebGL vendor string
    pub webgl_vendor: String,
    /// Screen resolution
    pub screen_resolution: (u32, u32),
    /// Color depth
    pub color_depth: u8,
    /// Timezone
    pub timezone: String,
    /// Languages (Accept-Language header values)
    pub languages: Vec<String>,
    /// Platform
    pub platform: String,
    /// Hardware concurrency (CPU cores)
    pub hardware_concurrency: u8,
    /// Device memory (GB)
    pub device_memory: u8,
}

impl Default for Fingerprint {
    fn default() -> Self {
        Self::random()
    }
}

impl Fingerprint {
    /// Generate a random fingerprint
    pub fn random() -> Self {
        let mut rng = rand::thread_rng();
        
        let screen_resolutions = [
            (1920, 1080), (2560, 1440), (1366, 768), (1536, 864),
            (1440, 900), (1280, 720), (3840, 2160), (1600, 900),
        ];
        
        let webgl_vendors = [
            "Google Inc. (NVIDIA)",
            "Google Inc. (Intel)",
            "Google Inc. (AMD)",
            "Intel Inc.",
            "NVIDIA Corporation",
            "AMD",
        ];
        
        let webgl_renderers = [
            "ANGLE (NVIDIA GeForce GTX 1060 6GB Direct3D11 vs_5_0 ps_5_0)",
            "ANGLE (Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0)",
            "ANGLE (AMD Radeon Pro 5500M Direct3D11 vs_5_0 ps_5_0)",
            "ANGLE (Intel Iris OpenGL Engine)",
            "llvmpipe (LLVM 16.0.6, 256 bits)",
            "NVIDIA GeForce GTX 1060/PCIe/SSE2",
        ];
        
        let timezones = [
            "America/New_York", "America/Los_Angeles", "America/Chicago",
            "Europe/London", "Europe/Paris", "Europe/Berlin",
            "Asia/Tokyo", "Asia/Shanghai", "Asia/Singapore",
            "Australia/Sydney", "Pacific/Auckland",
        ];
        
        let languages = [
            vec!["en-US".into(), "en".into()],
            vec!["en-GB".into(), "en".into()],
            vec!["de-DE".into(), "de".into()],
            vec!["fr-FR".into(), "fr".into()],
            vec!["ja-JP".into(), "ja".into()],
            vec!["zh-CN".into(), "zh".into()],
            vec!["en-US".into(), "en".into(), "es".into()],
        ];
        
        let platforms = [
            "Win32", "MacIntel", "Linux x86_64",
            "iPhone", "iPad", "Android",
        ];
        
        Self {
            canvas_seed: rng.gen(),
            webgl_renderer: webgl_renderers[rng.gen_range(0..webgl_renderers.len())].into(),
            webgl_vendor: webgl_vendors[rng.gen_range(0..webgl_vendors.len())].into(),
            screen_resolution: screen_resolutions[rng.gen_range(0..screen_resolutions.len())],
            color_depth: [24, 30, 32][rng.gen_range(0..3)],
            timezone: timezones[rng.gen_range(0..timezones.len())].into(),
            languages: languages[rng.gen_range(0..languages.len())].clone(),
            platform: platforms[rng.gen_range(0..platforms.len())].into(),
            hardware_concurrency: [2, 4, 8, 12, 16][rng.gen_range(0..5)],
            device_memory: [2, 4, 8, 16][rng.gen_range(0..4)],
        }
    }
}

/// Generate canvas fingerprint hash from seed
/// Simplified version - real implementation uses actual canvas API
pub fn generate_canvas_hash(seed: u64) -> String {
    let mut rng: StdRng = SeedableRng::seed_from_u64(seed);
    let r: u8 = rng.gen();
    let g: u8 = rng.gen();
    let b: u8 = rng.gen();
    format!("canvas:{},{},{}", r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fingerprint_generation() {
        let fp = Fingerprint::random();
        assert!(!fp.webgl_renderer.is_empty());
        assert!(!fp.languages.is_empty());
    }

    #[test]
    fn test_canvas_hash() {
        let hash = generate_canvas_hash(12345);
        assert!(hash.starts_with("canvas:"));
    }
}