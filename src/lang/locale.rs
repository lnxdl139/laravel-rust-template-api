use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Ja,
}

impl Locale {
    pub const SUPPORTED: [&'static str; 2] = ["en", "ja"];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }

    pub fn parse(tag: &str) -> Option<Self> {
        let primary = tag.trim().split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();

        match primary.as_str() {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            _ => None,
        }
    }

    pub fn from_accept_language(header: Option<&str>, fallback: Self) -> Self {
        let Some(header) = header.map(str::trim).filter(|s| !s.is_empty()) else {
            return fallback;
        };

        let mut candidates: Vec<(f32, usize, Self)> = Vec::new();
        for (idx, part) in header.split(',').enumerate() {
            let mut segments = part.split(';');
            let lang_tag = segments.next().unwrap_or("").trim();
            if lang_tag.is_empty() || lang_tag == "*" {
                continue;
            }
            let Some(locale) = Self::parse(lang_tag) else {
                continue;
            };
            let mut q = 1.0_f32;
            for param in segments {
                let param = param.trim();
                if let Some(raw_q) = param.strip_prefix("q=")
                    && let Ok(parsed) = raw_q.trim().parse::<f32>()
                {
                    q = parsed.clamp(0.0, 1.0);
                }
            }
            if q > 0.0 {
                candidates.push((q, idx, locale));
            }
        }

        candidates.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        candidates.first().map(|c| c.2).unwrap_or(fallback)
    }
}
