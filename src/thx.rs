use serde::Deserialize;

#[derive(Clone, Debug, PartialEq)]
pub struct ThxMicSettings {
    pub noise_cancellation_enabled: bool,
    pub noise_cancellation_level: u8,
    pub voice_clarity_enabled: bool,
    pub voice_clarity_level: u8,
    pub volume_leveling_enabled: bool,
    pub volume_leveling_level: u8,
    pub voice_gate_enabled: bool,
    pub voice_gate_threshold_db: i16,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThxStatus {
    pub service_installed: bool,
    pub service_running: bool,
    pub mic: Option<ThxMicSettings>,
}

impl ThxStatus {
    pub fn active(&self) -> bool {
        self.service_installed && self.service_running
    }
}

#[derive(Deserialize)]
struct PropertyEntry {
    id: String,
    value: serde_json::Value,
}

fn scalar_percent(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// Parses the public mic enhancement properties from a THX endpoint JSON document.
pub fn parse_thx_mic_properties(json: &str) -> Option<ThxMicSettings> {
    let entries: Vec<PropertyEntry> = serde_json::from_str(json).ok()?;
    let bool_of = |key: &str| {
        entries
            .iter()
            .find(|e| e.id == key)
            .and_then(|e| e.value.as_bool())
    };
    let num_of = |key: &str| {
        entries
            .iter()
            .find(|e| e.id == key)
            .and_then(|e| e.value.as_f64())
    };
    Some(ThxMicSettings {
        noise_cancellation_enabled: bool_of("mic_noise_cancellation_enabled")?,
        noise_cancellation_level: scalar_percent(num_of("mic_noise_cancellation_level")?),
        voice_clarity_enabled: bool_of("mic_voice_clarity_enabled").unwrap_or(false),
        voice_clarity_level: num_of("mic_voice_clarity_level")
            .map(scalar_percent)
            .unwrap_or(0),
        volume_leveling_enabled: bool_of("mic_volume_leveling_enabled").unwrap_or(false),
        volume_leveling_level: num_of("mic_volume_leveling_level")
            .map(scalar_percent)
            .unwrap_or(0),
        voice_gate_enabled: bool_of("mic_voice_gate_enabled").unwrap_or(false),
        voice_gate_threshold_db: num_of("mic_voice_gate_threshold")
            .map(|db| db.clamp(-90.0, 0.0).round() as i16)
            .unwrap_or(-55),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synthetic_thx_mic_properties() {
        let sample = r#"[
            {"id":"mic_noise_cancellation_enabled","type":"bool","value":true},
            {"id":"mic_noise_cancellation_level","type":"float","value":0.42},
            {"id":"mic_voice_clarity_enabled","type":"bool","value":false},
            {"id":"mic_voice_clarity_level","type":"float","value":0.6},
            {"id":"mic_volume_leveling_enabled","type":"bool","value":true},
            {"id":"mic_volume_leveling_level","type":"float","value":0.55},
            {"id":"mic_voice_gate_enabled","type":"bool","value":false},
            {"id":"mic_voice_gate_threshold","type":"float","value":-52.4}
        ]"#;
        let parsed = parse_thx_mic_properties(sample).unwrap();
        assert_eq!(
            parsed,
            ThxMicSettings {
                noise_cancellation_enabled: true,
                noise_cancellation_level: 42,
                voice_clarity_enabled: false,
                voice_clarity_level: 60,
                volume_leveling_enabled: true,
                volume_leveling_level: 55,
                voice_gate_enabled: false,
                voice_gate_threshold_db: -52,
            }
        );
    }

    #[test]
    fn rejects_incomplete_or_invalid_thx_json() {
        assert_eq!(parse_thx_mic_properties("not json"), None);
        assert_eq!(parse_thx_mic_properties("[]"), None);
        assert_eq!(
            parse_thx_mic_properties(r#"[{"id":"mic_noise_cancellation_enabled","value":true}]"#),
            None
        );
    }
}
