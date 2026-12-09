//! 10-band graphic equalizer presets, ReplayGain loudness computation, and DSP settings.

use crate::i18n::{self, Language};

pub const EQ_BAND_COUNT: usize = 10;

pub const EQ_BAND_LABELS: [&str; EQ_BAND_COUNT] = [
    "30", "60", "120", "240", "470", "950", "1.9k", "3.8k", "7.5k", "15k",
];

pub const EQ_BAND_TOOLTIPS_HZ: [u32; EQ_BAND_COUNT] =
    [29, 59, 119, 237, 474, 947, 1889, 3770, 7523, 15011];

pub const EQ_UI_MIN_DB: f64 = -12.0;
pub const EQ_UI_MAX_DB: f64 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReplayGainMode {
    #[default]
    Off,
    Track,
    Album,
}

impl ReplayGainMode {
    pub const ALL: [ReplayGainMode; 3] = [
        ReplayGainMode::Off,
        ReplayGainMode::Track,
        ReplayGainMode::Album,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ReplayGainMode::Off => "off",
            ReplayGainMode::Track => "track",
            ReplayGainMode::Album => "album",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "track" => ReplayGainMode::Track,
            "album" => ReplayGainMode::Album,
            _ => ReplayGainMode::Off,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::En, ReplayGainMode::Off) => "Off",
            (Language::PtBr, ReplayGainMode::Off) => "Desligado",
            (Language::En, ReplayGainMode::Track) => "Track",
            (Language::PtBr, ReplayGainMode::Track) => "Faixa",
            (Language::En, ReplayGainMode::Album) => "Album",
            (Language::PtBr, ReplayGainMode::Album) => "Álbum",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EqPreset {
    #[default]
    Flat,
    VinylWarm,
    Rock,
    Jazz,
    Club,
    Vocal,
    Custom,
}

impl EqPreset {
    pub const BUILTINS: [EqPreset; 6] = [
        EqPreset::Flat,
        EqPreset::VinylWarm,
        EqPreset::Rock,
        EqPreset::Jazz,
        EqPreset::Club,
        EqPreset::Vocal,
    ];

    pub fn id(self) -> &'static str {
        match self {
            EqPreset::Flat => "flat",
            EqPreset::VinylWarm => "vinyl_warm",
            EqPreset::Rock => "rock",
            EqPreset::Jazz => "jazz",
            EqPreset::Club => "club",
            EqPreset::Vocal => "vocal",
            EqPreset::Custom => "custom",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "vinyl_warm" | "vinyl" | "warm" => EqPreset::VinylWarm,
            "rock" => EqPreset::Rock,
            "jazz" => EqPreset::Jazz,
            "club" | "bass" => EqPreset::Club,
            "vocal" => EqPreset::Vocal,
            "custom" => EqPreset::Custom,
            _ => EqPreset::Flat,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::En, EqPreset::Flat) => "Flat",
            (Language::PtBr, EqPreset::Flat) => "Flat",
            (Language::En, EqPreset::VinylWarm) => "Vinyl Warm",
            (Language::PtBr, EqPreset::VinylWarm) => "Vinil Quente",
            (Language::En, EqPreset::Rock) => "Rock",
            (Language::PtBr, EqPreset::Rock) => "Rock",
            (Language::En, EqPreset::Jazz) => "Jazz",
            (Language::PtBr, EqPreset::Jazz) => "Jazz",
            (Language::En, EqPreset::Club) => "Club / Bass",
            (Language::PtBr, EqPreset::Club) => "Club / Grave",
            (Language::En, EqPreset::Vocal) => "Vocal",
            (Language::PtBr, EqPreset::Vocal) => "Vocal",
            (Language::En, EqPreset::Custom) => "Custom",
            (Language::PtBr, EqPreset::Custom) => "Manual",
        }
    }

    pub fn bands(self) -> [f64; EQ_BAND_COUNT] {
        match self {
            EqPreset::Flat => [0.0; EQ_BAND_COUNT],
            // Analog turntable phono curve: warm low-mid bloom with smooth top air attenuation
            EqPreset::VinylWarm => [2.5, 3.0, 2.0, 0.8, 0.0, -0.5, -0.8, -1.2, -1.8, -2.5],
            EqPreset::Rock => [4.0, 3.0, 1.5, -0.5, -1.5, -0.5, 1.5, 3.0, 3.5, 3.0],
            EqPreset::Jazz => [2.5, 1.5, 0.5, 1.5, 0.5, -0.5, 1.0, 2.0, 2.5, 2.0],
            EqPreset::Club => [5.0, 4.5, 3.0, 0.5, -1.0, 0.0, 1.5, 2.5, 3.5, 3.0],
            EqPreset::Vocal => [-2.5, -2.0, -1.0, 1.0, 3.0, 4.0, 3.5, 2.0, 0.5, -1.0],
            EqPreset::Custom => [0.0; EQ_BAND_COUNT],
        }
    }

    pub fn detect(bands: &[f64; EQ_BAND_COUNT]) -> Self {
        for preset in Self::BUILTINS {
            let ref_bands = preset.bands();
            if bands
                .iter()
                .zip(ref_bands.iter())
                .all(|(a, b)| (a - b).abs() < 0.05)
            {
                return preset;
            }
        }
        EqPreset::Custom
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DspConfig {
    pub eq_enabled: bool,
    pub eq_preset: EqPreset,
    pub eq_preamp_db: f64,
    pub eq_bands: [f64; EQ_BAND_COUNT],
    pub rg_mode: ReplayGainMode,
    pub rg_preamp_db: f64,
    pub rg_fallback_db: f64,
    pub limiter_enabled: bool,
}

impl Default for DspConfig {
    fn default() -> Self {
        Self {
            eq_enabled: true,
            eq_preset: EqPreset::Flat,
            eq_preamp_db: 0.0,
            eq_bands: [0.0; EQ_BAND_COUNT],
            rg_mode: ReplayGainMode::Off,
            rg_preamp_db: 0.0,
            rg_fallback_db: 0.0,
            limiter_enabled: true,
        }
    }
}

impl DspConfig {
    pub fn clamped(mut self) -> Self {
        self.eq_preamp_db = if self.eq_preamp_db.is_finite() {
            self.eq_preamp_db.clamp(EQ_UI_MIN_DB, EQ_UI_MAX_DB)
        } else {
            0.0
        };
        for b in &mut self.eq_bands {
            *b = if b.is_finite() {
                b.clamp(EQ_UI_MIN_DB, EQ_UI_MAX_DB)
            } else {
                0.0
            };
        }
        self.rg_preamp_db = if self.rg_preamp_db.is_finite() {
            self.rg_preamp_db.clamp(-12.0, 12.0)
        } else {
            0.0
        };
        self.rg_fallback_db = if self.rg_fallback_db.is_finite() {
            self.rg_fallback_db.clamp(-12.0, 6.0)
        } else {
            0.0
        };
        if self.eq_preset != EqPreset::Custom {
            self.eq_preset = EqPreset::detect(&self.eq_bands);
        }
        self
    }

    pub fn apply_preset(&mut self, preset: EqPreset) {
        self.eq_preset = preset;
        if preset != EqPreset::Custom {
            self.eq_bands = preset.bands();
        }
    }

    pub fn is_eq_active(&self) -> bool {
        self.eq_enabled
            && (self.eq_preamp_db.abs() > 0.05 || self.eq_bands.iter().any(|v| v.abs() > 0.05))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReplayGainTags {
    pub track_gain_db: Option<f64>,
    pub track_peak: Option<f64>,
    pub album_gain_db: Option<f64>,
    pub album_peak: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayGainSource {
    Off,
    TrackTag,
    AlbumTag,
    Fallback,
}

impl ReplayGainSource {
    pub fn format_status(self, applied_db: f64, lang: Language) -> String {
        match self {
            ReplayGainSource::Off => i18n::pick_for(lang, "RG Off", "RG Desligado").into(),
            ReplayGainSource::TrackTag => format!(
                "{} {:+.1} dB",
                i18n::pick_for(lang, "Track RG", "RG Faixa"),
                applied_db
            ),
            ReplayGainSource::AlbumTag => format!(
                "{} {:+.1} dB",
                i18n::pick_for(lang, "Album RG", "RG Álbum"),
                applied_db
            ),
            ReplayGainSource::Fallback => format!(
                "{} {:+.1} dB",
                i18n::pick_for(lang, "Fallback", "Sem tag"),
                applied_db
            ),
        }
    }
}

/// Computes target ReplayGain gain (in dB) with clipping guard from `peak` tags.
pub fn compute_replaygain_db(tags: &ReplayGainTags, cfg: &DspConfig) -> (f64, ReplayGainSource) {
    let (raw_gain, peak, source) = match cfg.rg_mode {
        ReplayGainMode::Off => return (0.0, ReplayGainSource::Off),
        ReplayGainMode::Track => {
            if let Some(g) = tags.track_gain_db.filter(|v| v.is_finite()) {
                (
                    g + cfg.rg_preamp_db,
                    tags.track_peak,
                    ReplayGainSource::TrackTag,
                )
            } else if let Some(g) = tags.album_gain_db.filter(|v| v.is_finite()) {
                (
                    g + cfg.rg_preamp_db,
                    tags.album_peak,
                    ReplayGainSource::AlbumTag,
                )
            } else {
                (cfg.rg_fallback_db, None, ReplayGainSource::Fallback)
            }
        }
        ReplayGainMode::Album => {
            if let Some(g) = tags.album_gain_db.filter(|v| v.is_finite()) {
                (
                    g + cfg.rg_preamp_db,
                    tags.album_peak,
                    ReplayGainSource::AlbumTag,
                )
            } else if let Some(g) = tags.track_gain_db.filter(|v| v.is_finite()) {
                (
                    g + cfg.rg_preamp_db,
                    tags.track_peak,
                    ReplayGainSource::TrackTag,
                )
            } else {
                (cfg.rg_fallback_db, None, ReplayGainSource::Fallback)
            }
        }
    };

    let mut gain_db = raw_gain;
    if let Some(p) = peak.filter(|v| v.is_finite() && *v > 0.0) {
        // Prevent sample peaks from exceeding 0 dBFS when positive gain is requested.
        let max_safe_db = -20.0 * p.log10();
        if gain_db > max_safe_db {
            gain_db = max_safe_db;
        }
    }
    (gain_db.clamp(-24.0, 12.0), source)
}

pub fn db_to_linear(db: f64) -> f64 {
    if !db.is_finite() {
        return 1.0;
    }
    10.0_f64.powf(db.clamp(-48.0, 24.0) / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_roundtrip_and_detect_custom() {
        for preset in EqPreset::BUILTINS {
            assert_eq!(EqPreset::from_id(preset.id()), preset);
            assert_eq!(EqPreset::detect(&preset.bands()), preset);
        }
        let mut custom = EqPreset::VinylWarm.bands();
        custom[0] = 7.5;
        assert_eq!(EqPreset::detect(&custom), EqPreset::Custom);
    }

    #[test]
    fn replaygain_track_album_fallback_and_peak_clip_guard() {
        let tags = ReplayGainTags {
            track_gain_db: Some(-7.2),
            track_peak: Some(0.95),
            album_gain_db: Some(-5.8),
            album_peak: Some(0.98),
        };
        let mut cfg = DspConfig {
            rg_mode: ReplayGainMode::Track,
            rg_preamp_db: 1.0,
            rg_fallback_db: -3.5,
            ..Default::default()
        };

        let (g_track, src_t) = compute_replaygain_db(&tags, &cfg);
        assert_eq!(src_t, ReplayGainSource::TrackTag);
        assert!((g_track - (-6.2)).abs() < 1e-6);

        cfg.rg_mode = ReplayGainMode::Album;
        let (g_album, src_a) = compute_replaygain_db(&tags, &cfg);
        assert_eq!(src_a, ReplayGainSource::AlbumTag);
        assert!((g_album - (-4.8)).abs() < 1e-6);

        // Positive gain with peak=0.80 (~+1.938 dB headroom) gets capped cleanly against clipping.
        let loud_peak_tags = ReplayGainTags {
            track_gain_db: Some(6.0),
            track_peak: Some(0.80),
            ..Default::default()
        };
        cfg.rg_mode = ReplayGainMode::Track;
        cfg.rg_preamp_db = 0.0;
        let (g_safe, _) = compute_replaygain_db(&loud_peak_tags, &cfg);
        assert!(g_safe <= -20.0 * 0.80_f64.log10() + 1e-6);

        // Missing tags use fallback_db directly.
        let (g_fb, src_fb) = compute_replaygain_db(&ReplayGainTags::default(), &cfg);
        assert_eq!(src_fb, ReplayGainSource::Fallback);
        assert!((g_fb - (-3.5)).abs() < 1e-6);

        // Off mode always returns 0 dB.
        cfg.rg_mode = ReplayGainMode::Off;
        let (g_off, src_off) = compute_replaygain_db(&tags, &cfg);
        assert_eq!(src_off, ReplayGainSource::Off);
        assert!(g_off.abs() < 1e-6);
    }

    #[test]
    fn dsp_config_clamps_out_of_range_values() {
        let cfg = DspConfig {
            eq_preamp_db: 99.0,
            eq_bands: [-50.0, 25.0, f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            rg_preamp_db: -80.0,
            rg_fallback_db: 40.0,
            ..Default::default()
        }
        .clamped();
        assert!((cfg.eq_preamp_db - 12.0).abs() < 1e-6);
        assert!((cfg.eq_bands[0] - (-12.0)).abs() < 1e-6);
        assert!((cfg.eq_bands[1] - 12.0).abs() < 1e-6);
        assert!(cfg.eq_bands[2].abs() < 1e-6);
        assert!((cfg.rg_preamp_db - (-12.0)).abs() < 1e-6);
        assert!((cfg.rg_fallback_db - 6.0).abs() < 1e-6);
        assert!((db_to_linear(0.0) - 1.0).abs() < 1e-6);
        assert!((db_to_linear(-6.0206) - 0.5).abs() < 1e-3);
    }
}
