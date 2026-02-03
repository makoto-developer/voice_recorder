use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::mpsc::{self, Sender, Receiver};
use std::thread::{self, JoinHandle};
use chrono::Local;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::Sample;
use tauri::{AppHandle, Emitter};

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingConfig {
    pub output_dir: Option<String>,
    pub filename_pattern: String,
    pub silence_threshold: f32,
    pub silence_detection: bool,
    pub silence_duration: f32, // 無音と判定する継続時間（秒）
    pub start_delay: u64,
    pub stop_delay: Option<u64>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
enum RecordingState {
    Idle,
    Recording,
    Paused,
}

#[allow(dead_code)]
#[derive(Debug)]
enum ControlMessage {
    Pause,
    Resume,
    Stop,
}

#[allow(dead_code)]
struct RecorderState {
    state: RecordingState,
    output_path: Option<PathBuf>,
    control_tx: Option<Sender<ControlMessage>>,
    encoder_thread: Option<JoinHandle<()>>,
    app_handle: Option<AppHandle>,
}

lazy_static::lazy_static! {
    static ref RECORDER_STATE: Arc<StdMutex<RecorderState>> = Arc::new(StdMutex::new(RecorderState {
        state: RecordingState::Idle,
        output_path: None,
        control_tx: None,
        encoder_thread: None,
        app_handle: None,
    }));
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
struct AudioLevelEvent {
    level: f32,
    timestamp: u64,
    recorded_duration: f32, // 実際に録音された時間（秒）
}

#[allow(dead_code)]
pub async fn start_recording(config: RecordingConfig, app_handle: AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    // 状態チェック
    {
        let state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;
        if state.state != RecordingState::Idle {
            return Err("既に録音中です".into());
        }
    }

    // 遅延開始
    if config.start_delay > 0 {
        tokio::time::sleep(tokio::time::Duration::from_secs(config.start_delay)).await;
    }

    // 出力先ディレクトリの決定
    let output_dir = if let Some(dir) = &config.output_dir {
        PathBuf::from(dir)
    } else {
        crate::config::get_default_output_dir()
    };

    // ディレクトリが存在しない場合は作成
    if !output_dir.exists() {
        std::fs::create_dir_all(&output_dir)?;
    }

    // ファイル名の生成
    let filename = format_filename(&config.filename_pattern);
    let output_path = output_dir.join(format!("{}.wav", filename));

    log::info!("録音開始: {:?}", output_path);

    // 録音スレッドの起動
    let (control_tx, control_rx) = mpsc::channel();
    let (audio_tx, audio_rx) = mpsc::channel();
    let output_path_clone = output_path.clone();

    // オーディオキャプチャの設定
    let host = cpal::default_host();
    let device = host.default_input_device()
        .ok_or("入力デバイスが見つかりません")?;

    let config_audio = device.default_input_config()
        .map_err(|e| format!("デフォルト設定の取得に失敗: {}", e))?;

    let sample_rate = config_audio.sample_rate();
    let channels = config_audio.channels();

    log::info!("オーディオ設定: サンプルレート={}Hz, チャンネル数={}", sample_rate, channels);

    // エンコーダースレッドを起動
    let app_handle_clone = app_handle.clone();
    let silence_threshold = config.silence_threshold;
    let silence_detection = config.silence_detection;
    let silence_duration = config.silence_duration;

    log::info!("無音検出設定: 有効={}, 閾値={}, 継続時間={}秒",
               silence_detection, silence_threshold, silence_duration);

    let encoder_thread = thread::spawn(move || {
        if let Err(e) = run_encoder(
            audio_rx,
            control_rx,
            output_path_clone,
            sample_rate,
            channels,
            app_handle_clone,
            silence_threshold,
            silence_detection,
            silence_duration,
        ) {
            log::error!("エンコーダーエラー: {:?}", e);
        }
    });

    // オーディオストリームの作成
    let stream = match config_audio.sample_format() {
        cpal::SampleFormat::F32 => build_stream::<f32>(&device, &config_audio.into(), audio_tx)?,
        cpal::SampleFormat::I16 => build_stream::<i16>(&device, &config_audio.into(), audio_tx)?,
        cpal::SampleFormat::U16 => build_stream::<u16>(&device, &config_audio.into(), audio_tx)?,
        _ => return Err("サポートされていないサンプルフォーマット".into()),
    };

    stream.play()
        .map_err(|e| format!("ストリーム開始失敗: {}", e))?;

    // ストリームをリークさせて、プログラム終了までストリームを維持
    // （stopで適切にクリーンアップされる）
    std::mem::forget(stream);

    // 状態更新
    {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;
        state.state = RecordingState::Recording;
        state.output_path = Some(output_path);
        state.control_tx = Some(control_tx);
        state.encoder_thread = Some(encoder_thread);
        state.app_handle = Some(app_handle);
    }

    // 停止タイマーの設定
    if let Some(stop_delay) = config.stop_delay {
        if stop_delay > 0 {
            tokio::spawn(async move {
                tokio::time::sleep(tokio::time::Duration::from_secs(stop_delay)).await;
                log::info!("停止タイマー発火: {}秒経過", stop_delay);
                if let Err(e) = stop_recording().await {
                    log::error!("自動停止エラー: {:?}", e);
                }
            });
        }
    }

    Ok(())
}

#[allow(dead_code)]
fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    audio_tx: Sender<Vec<f32>>,
) -> Result<cpal::Stream, Box<dyn std::error::Error>>
where
    T: cpal::Sample + cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    let err_fn = |err| log::error!("ストリームエラー: {:?}", err);

    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let samples: Vec<f32> = data.iter().map(|&s| f32::from_sample(s)).collect();
            let _ = audio_tx.send(samples);
        },
        err_fn,
        None,
    )?;

    Ok(stream)
}

#[allow(dead_code)]
fn run_encoder(
    audio_rx: Receiver<Vec<f32>>,
    control_rx: Receiver<ControlMessage>,
    output_path: PathBuf,
    sample_rate: u32,
    channels: u16,
    app_handle: AppHandle,
    silence_threshold: f32,
    silence_detection: bool,
    silence_duration: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut is_paused = false;
    let mut silence_sample_count = 0u64; // 無音が続いたサンプル数
    let silence_sample_threshold = (sample_rate as f32 * silence_duration) as u64; // 無音と判定するサンプル数

    // WAVファイルの設定
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(&output_path, spec)?;

    log::info!("WAVエンコーダー初期化完了");

    let start_time = std::time::Instant::now();
    let mut sample_count = 0u64;
    let mut recorded_sample_count = 0u64; // 実際に録音されたサンプル数

    loop {
        // コントロールメッセージの確認
        if let Ok(msg) = control_rx.try_recv() {
            match msg {
                ControlMessage::Pause => {
                    is_paused = true;
                    log::info!("エンコーダー一時停止");
                }
                ControlMessage::Resume => {
                    is_paused = false;
                    log::info!("エンコーダー再開");
                }
                ControlMessage::Stop => {
                    log::info!("エンコーダー停止");
                    break;
                }
            }
        }

        // オーディオデータの処理
        match audio_rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(samples) => {
                if !is_paused {
                    // 音声レベルを計算（RMS）
                    let level = if !samples.is_empty() {
                        let sum: f32 = samples.iter().map(|&s| s * s).sum();
                        (sum / samples.len() as f32).sqrt()
                    } else {
                        0.0
                    };

                    // 無音検出
                    let should_write = if silence_detection {
                        if level < silence_threshold {
                            // 無音状態
                            silence_sample_count += samples.len() as u64;

                            // 無音が継続時間を超えた場合は書き込まない
                            if silence_sample_count >= silence_sample_threshold {
                                // 最初の1回だけログ出力
                                if silence_sample_count < silence_sample_threshold + (sample_rate as u64) {
                                    log::info!("無音検出: 書き込みスキップ開始（レベル={:.4}, 閾値={}）",
                                               level, silence_threshold);
                                }
                                false
                            } else {
                                true
                            }
                        } else {
                            // 音声検出 - 無音カウントをリセット
                            if silence_sample_count > 0 {
                                log::info!("音声検出: 無音カウントリセット（レベル={:.4}）", level);
                            }
                            silence_sample_count = 0;
                            true
                        }
                    } else {
                        // 無音検出が無効の場合は常に書き込む
                        true
                    };

                    // サンプル数を先に取得
                    let samples_len = samples.len() as u64;

                    // サンプルをWAVファイルに書き込み
                    if should_write {
                        for sample in samples {
                            writer.write_sample(sample)?;
                        }
                        recorded_sample_count += samples_len;
                    }

                    // 音声レベルをフロントエンドに送信（20FPS程度）
                    sample_count += samples_len;
                    if sample_count % (sample_rate as u64 / 20) < samples_len {
                        let timestamp = start_time.elapsed().as_millis() as u64;
                        let recorded_duration = recorded_sample_count as f32 / sample_rate as f32;
                        let _ = app_handle.emit("audio-level", AudioLevelEvent {
                            level,
                            timestamp,
                            recorded_duration,
                        });
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // タイムアウト - ループ継続
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                log::info!("オーディオチャンネル切断");
                break;
            }
        }
    }

    // ファイルを確実に閉じる
    writer.finalize()?;

    log::info!("WAV録音完了: {:?}", output_path);

    Ok(())
}

#[allow(dead_code)]
pub async fn pause_recording() -> Result<(), Box<dyn std::error::Error>> {
    let state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;

    if state.state != RecordingState::Recording {
        return Err("録音中ではありません".into());
    }

    if let Some(tx) = &state.control_tx {
        tx.send(ControlMessage::Pause)
            .map_err(|_| "コントロールメッセージ送信失敗")?;
    }

    drop(state);

    {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;
        state.state = RecordingState::Paused;
    }

    log::info!("録音を一時停止");

    Ok(())
}

#[allow(dead_code)]
pub async fn resume_recording() -> Result<(), Box<dyn std::error::Error>> {
    let state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;

    if state.state != RecordingState::Paused {
        return Err("一時停止中ではありません".into());
    }

    if let Some(tx) = &state.control_tx {
        tx.send(ControlMessage::Resume)
            .map_err(|_| "コントロールメッセージ送信失敗")?;
    }

    drop(state);

    {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;
        state.state = RecordingState::Recording;
    }

    log::info!("録音を再開");

    Ok(())
}

#[allow(dead_code)]
pub async fn stop_recording() -> Result<(), Box<dyn std::error::Error>> {
    let (control_tx, encoder_thread, output_path) = {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;

        if state.state == RecordingState::Idle {
            return Err("録音中ではありません".into());
        }

        let control_tx = state.control_tx.take();
        let encoder_thread = state.encoder_thread.take();
        let output_path = state.output_path.take();

        state.state = RecordingState::Idle;

        (control_tx, encoder_thread, output_path)
    };

    // 停止メッセージを送信
    if let Some(tx) = control_tx {
        let _ = tx.send(ControlMessage::Stop);
    }

    // エンコーダースレッドの終了を待つ
    if let Some(thread) = encoder_thread {
        let _ = thread.join();
    }

    if let Some(path) = output_path {
        log::info!("録音停止: {:?}", path);
    }

    Ok(())
}

#[allow(dead_code)]
fn format_filename(pattern: &str) -> String {
    let now = Local::now();
    now.format(pattern).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_filename() {
        let pattern = "voice_recorder_%Y-%m-%d-%H-%M-%S";
        let filename = format_filename(pattern);
        assert!(filename.starts_with("voice_recorder_"));
    }
}
