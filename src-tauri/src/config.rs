use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub output_dir: Option<String>,
    pub filename_pattern: String,
    pub silence_threshold: f32,
    pub silence_detection: bool,
    #[serde(default = "default_silence_duration")]
    pub silence_duration: f32,
    #[serde(default)]
    pub remove_silence_immediately: bool,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    #[serde(default = "default_history_display_count")]
    pub history_display_count: u32,
    #[serde(default = "default_delete_behavior")]
    pub delete_behavior: String,
}

fn default_silence_duration() -> f32 {
    0.5
}

fn default_output_format() -> String {
    "wav".to_string()
}

fn default_history_display_count() -> u32 {
    10
}

fn default_delete_behavior() -> String {
    "trash".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            output_dir: None,
            filename_pattern: "voice_recorder_%Y-%m-%d-%H-%M-%S".to_string(),
            silence_threshold: 0.01,
            silence_detection: false,
            silence_duration: 0.5,
            remove_silence_immediately: false,
            output_format: "wav".to_string(),
            history_display_count: 10,
            delete_behavior: "trash".to_string(),
        }
    }
}

fn get_config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let config_dir = dirs::config_dir()
        .ok_or("設定ディレクトリが見つかりません")?
        .join("voice-recorder");

    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)?;
    }

    Ok(config_dir.join("config.json"))
}

pub fn load_config() -> Result<AppConfig, Box<dyn std::error::Error>> {
    let config_path = get_config_path()?;

    if config_path.exists() {
        let content = fs::read_to_string(&config_path)?;
        let config: AppConfig = serde_json::from_str(&content)?;
        Ok(config)
    } else {
        // 設定ファイルが存在しない場合はデフォルト値を返す
        Ok(AppConfig::default())
    }
}

pub fn save_config(config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = get_config_path()?;
    let content = serde_json::to_string_pretty(config)?;
    fs::write(&config_path, content)?;
    log::info!("設定を保存: {:?}", config_path);
    Ok(())
}

pub fn get_default_output_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(|| dirs::home_dir())
        .unwrap_or_else(|| PathBuf::from("."))
}
