use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingHistoryItem {
    pub id: String,
    pub filename: String,
    pub filepath: String,
    pub recorded_at: String,
    pub duration_seconds: f64,
    pub file_size_bytes: u64,
    pub format: String,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Debug, Serialize, Deserialize)]
struct History {
    version: u32,
    recordings: Vec<RecordingHistoryItem>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            version: 1,
            recordings: Vec::new(),
        }
    }
}

fn get_history_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let config_dir = dirs::config_dir()
        .ok_or("設定ディレクトリが見つかりません")?
        .join("voice-recorder");

    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)?;
    }

    Ok(config_dir.join("history.json"))
}

pub fn load_history() -> Result<Vec<RecordingHistoryItem>, Box<dyn std::error::Error>> {
    let history_path = get_history_path()?;

    if history_path.exists() {
        let content = fs::read_to_string(&history_path)?;
        let history: History = serde_json::from_str(&content)?;
        Ok(history.recordings)
    } else {
        Ok(Vec::new())
    }
}

fn save_history(recordings: &[RecordingHistoryItem]) -> Result<(), Box<dyn std::error::Error>> {
    let history_path = get_history_path()?;
    let history = History {
        version: 1,
        recordings: recordings.to_vec(),
    };
    let content = serde_json::to_string_pretty(&history)?;
    fs::write(&history_path, content)?;
    log::info!("履歴を保存: {:?}", history_path);
    Ok(())
}

pub fn add_recording(item: RecordingHistoryItem) -> Result<(), Box<dyn std::error::Error>> {
    let mut recordings = load_history()?;
    recordings.push(item);
    save_history(&recordings)?;
    Ok(())
}

pub fn remove_recording(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut recordings = load_history()?;
    recordings.retain(|r| r.id != id);
    save_history(&recordings)?;
    Ok(())
}

pub fn move_recording_to_trash(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 1. 履歴からアイテムを取得
    let recordings = load_history()?;
    let item = recordings
        .iter()
        .find(|r| r.id == id)
        .ok_or("Recording not found")?
        .clone();

    // 2. ファイルをゴミ箱へ移動
    trash::delete(&item.filepath)?;

    // 3. 履歴から削除
    remove_recording(id)?;

    log::info!("録音ファイルをゴミ箱へ移動: {:?}", item.filepath);

    Ok(())
}
