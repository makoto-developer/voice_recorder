use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::mpsc::{self, Sender, Receiver};
use std::thread::{self, JoinHandle};
use chrono::Local;
use tauri::{AppHandle, Emitter};
use std::os::raw::{c_void, c_char};
use std::fs::File;
use std::io::Write;
use std::mem::MaybeUninit;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingConfig {
    pub output_dir: Option<String>,
    pub filename_pattern: String,
    pub silence_threshold: f32,
    pub silence_detection: bool,
    pub silence_duration: f32,
    pub remove_silence_immediately: bool,  // 無音を即座に除去
    pub output_format: String,  // "wav" or "mp3"
    pub start_delay: u64,
    pub stop_delay: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
enum RecordingState {
    Idle,
    Recording,
    #[allow(dead_code)]
    Paused,
}

#[derive(Debug)]
enum ControlMessage {
    Stop,
}

struct RecorderState {
    state: RecordingState,
    output_path: Option<PathBuf>,
    wav_path: Option<PathBuf>,
    output_format: Option<String>,
    channels: Option<u16>,
    sample_rate: Option<u32>,
    control_tx: Option<Sender<ControlMessage>>,
    encoder_thread: Option<JoinHandle<()>>,
    app_handle: Option<AppHandle>,
    capture_handle: Option<usize>,  // AudioCaptureHandleをusizeとして保存
    user_data: Option<usize>,        // *mut c_voidをusizeとして保存
}

lazy_static::lazy_static! {
    static ref RECORDER_STATE: Arc<StdMutex<RecorderState>> = Arc::new(StdMutex::new(RecorderState {
        state: RecordingState::Idle,
        output_path: None,
        wav_path: None,
        output_format: None,
        channels: None,
        sample_rate: None,
        control_tx: None,
        encoder_thread: None,
        app_handle: None,
        capture_handle: None,
        user_data: None,
    }));
}

#[derive(Debug, Clone, Serialize)]
struct AudioLevelEvent {
    level: f32,
    timestamp: u64,
    recorded_duration: f32,
}

// ネイティブオーディオキャプチャAPIの外部関数宣言
type AudioCaptureHandle = *mut c_void;
type AudioDataCallback = extern "C" fn(*const f32, u32, u32, u32, *mut c_void);  // sample_rateを追加

#[link(name = "audio_capture", kind = "static")]
unsafe extern "C" {
    fn audio_capture_start(callback: AudioDataCallback, user_data: *mut c_void) -> AudioCaptureHandle;
    fn audio_capture_stop(handle: AudioCaptureHandle);
    fn audio_capture_get_error() -> *const c_char;
}

// オーディオコールバック用のユーザーデータ
struct CallbackData {
    audio_tx: Sender<(Vec<f32>, u32, u32)>,  // (サンプルデータ, チャンネル数, サンプルレート)
}

// オーディオデータを受信するコールバック関数
// sample_count: 総サンプル数（全チャンネル分）
// channel_count: チャンネル数
// sample_rate: サンプルレート（Hz）
extern "C" fn audio_callback(samples: *const f32, sample_count: u32, channel_count: u32, sample_rate: u32, user_data: *mut c_void) {
    unsafe {
        let data = &*(user_data as *const CallbackData);

        // デバッグログ（初回のみ）
        static mut LOGGED: bool = false;
        if !LOGGED {
            log::info!("[Rust] audio_callback: sample_count={} (total samples), channel_count={}, sample_rate={}Hz",
                       sample_count, channel_count, sample_rate);
            if sample_count > 0 {
                let first_samples = std::slice::from_raw_parts(samples, std::cmp::min(8, sample_count as usize));
                log::info!("[Rust] First samples: {:?}", first_samples);
            }
            LOGGED = true;
        }

        // sample_countはすでに全チャンネル分の総サンプル数なので、そのまま使う
        let samples_slice = std::slice::from_raw_parts(samples, sample_count as usize);
        let samples_vec = samples_slice.to_vec();

        // チャンネルに送信（サンプルデータ、チャンネル数、サンプルレート）
        let _ = data.audio_tx.send((samples_vec, channel_count, sample_rate));
    }
}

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
    let output_format = config.output_format.clone();

    // 一旦WAVで録音（後でMP3に変換）
    let wav_path = output_dir.join(format!("{}.wav", filename));
    let final_output_path = if output_format == "mp3" {
        output_dir.join(format!("{}.mp3", filename))
    } else {
        wav_path.clone()
    };

    log::info!("システムオーディオ録音開始: {:?}", wav_path);

    // 録音スレッドの起動
    let (control_tx, control_rx) = mpsc::channel();
    let (audio_tx, audio_rx) = mpsc::channel();
    let wav_path_clone = wav_path.clone();
    let app_handle_clone = app_handle.clone();
    let silence_threshold = config.silence_threshold;
    let silence_detection = config.silence_detection;
    let silence_duration = config.silence_duration;

    let remove_silence_immediately = config.remove_silence_immediately;

    let encoder_thread = thread::spawn(move || {
        if let Err(e) = run_encoder(
            audio_rx,
            control_rx,
            wav_path_clone,
            app_handle_clone,
            silence_threshold,
            silence_detection,
            silence_duration,
            remove_silence_immediately,
        ) {
            log::error!("エンコーダーエラー: {:?}", e);
        }
    });

    // ネイティブオーディオキャプチャを開始
    let callback_data = Box::new(CallbackData { audio_tx });
    let user_data = Box::into_raw(callback_data) as *mut c_void;

    let capture_handle = unsafe {
        audio_capture_start(audio_callback, user_data)
    };

    if capture_handle.is_null() {
        unsafe {
            let error_ptr = audio_capture_get_error();
            let error_msg = if !error_ptr.is_null() {
                std::ffi::CStr::from_ptr(error_ptr).to_string_lossy().into_owned()
            } else {
                "Unknown error".to_string()
            };

            // メモリ解放
            let _ = Box::from_raw(user_data as *mut CallbackData);

            return Err(format!("オーディオキャプチャの開始に失敗: {}", error_msg).into());
        };
    }

    log::info!("システムオーディオキャプチャ開始成功");

    // 状態更新
    {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;
        state.state = RecordingState::Recording;
        state.output_path = Some(final_output_path);
        state.wav_path = Some(wav_path);
        state.output_format = Some(output_format);
        state.channels = None;  // run_encoderから取得するため後で更新
        state.sample_rate = None;  // run_encoderから取得するため後で更新
        state.control_tx = Some(control_tx);
        state.encoder_thread = Some(encoder_thread);
        state.app_handle = Some(app_handle);
        state.capture_handle = Some(capture_handle as usize);
        state.user_data = Some(user_data as usize);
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

fn run_encoder(
    audio_rx: Receiver<(Vec<f32>, u32, u32)>,  // (サンプルデータ, チャンネル数, サンプルレート)
    control_rx: Receiver<ControlMessage>,
    output_path: PathBuf,
    app_handle: AppHandle,
    silence_threshold: f32,
    silence_detection: bool,
    silence_duration: f32,
    remove_silence_immediately: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // 最初のオーディオデータを受信してチャンネル数とサンプルレートを取得
    let (first_samples, channels, sample_rate) = match audio_rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok((samples, ch, sr)) => {
            log::info!("最初のオーディオデータ受信: チャンネル数={}, サンプルレート={}Hz, サンプル数={}",
                       ch, sr, samples.len());
            (samples, ch as u16, sr)
        }
        Err(_) => {
            return Err("オーディオデータの受信タイムアウト".into());
        }
    };

    // RecorderStateにchannelsとsample_rateを保存（MP3変換用）
    {
        if let Ok(mut state) = RECORDER_STATE.lock() {
            state.channels = Some(channels);
            state.sample_rate = Some(sample_rate);
        }
    }

    let mut silence_sample_count = 0u64;
    // remove_silence_immediatelyがtrueの場合は、閾値を0にして即座にスキップ
    let silence_sample_threshold = if remove_silence_immediately {
        0u64
    } else {
        (sample_rate as f32 * silence_duration) as u64
    };

    // WAVファイルの設定（実際のチャンネル数を使用）
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(&output_path, spec)?;

    log::info!("WAVエンコーダー初期化完了: チャンネル数={}, サンプルレート={}Hz", channels, sample_rate);
    log::info!("無音検出設定: 有効={}, 閾値={}, 継続時間={}秒",
               silence_detection, silence_threshold, silence_duration);

    let start_time = std::time::Instant::now();
    let mut sample_count = first_samples.len() as u64;
    let mut recorded_sample_count = first_samples.len() as u64;

    // 最初のサンプルを処理
    let level = if !first_samples.is_empty() {
        let sum: f32 = first_samples.iter().map(|&s| s * s).sum();
        (sum / first_samples.len() as f32).sqrt()
    } else {
        0.0
    };

    for sample in &first_samples {
        writer.write_sample(*sample)?;
    }

    // 最初のレベルを送信
    let recorded_duration = recorded_sample_count as f32 / (sample_rate * channels as u32) as f32;
    let _ = app_handle.emit("audio-level", AudioLevelEvent {
        level,
        timestamp: 0,
        recorded_duration,
    });

    loop {
        // コントロールメッセージの確認
        if let Ok(msg) = control_rx.try_recv() {
            match msg {
                ControlMessage::Stop => {
                    log::info!("エンコーダー停止");
                    break;
                }
            }
        }

        // オーディオデータの処理
        match audio_rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok((samples, _channel_count, _sample_rate)) => {  // チャンネル数とサンプルレートは最初に取得済みなので無視
                // 音声レベルを計算（RMS）
                let level = if !samples.is_empty() {
                    let sum: f32 = samples.iter().map(|&s| s * s).sum();
                    (sum / samples.len() as f32).sqrt()
                } else {
                    0.0
                };

                let samples_len = samples.len() as u64;

                // 無音検出
                let should_write = if silence_detection {
                    if level < silence_threshold {
                        silence_sample_count += samples_len;

                        if silence_sample_count >= silence_sample_threshold {
                            if silence_sample_count < silence_sample_threshold + (sample_rate as u64) {
                                log::info!("無音検出: 書き込みスキップ開始（レベル={:.4}, 閾値={}）",
                                           level, silence_threshold);
                            }
                            false
                        } else {
                            true
                        }
                    } else {
                        if silence_sample_count > 0 {
                            log::info!("音声検出: 無音カウントリセット（レベル={:.4}）", level);
                        }
                        silence_sample_count = 0;
                        true
                    }
                } else {
                    true
                };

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
                    // recorded_sample_countは総サンプル数（チャンネル数込み）
                    // 録音時間 = 総サンプル数 / サンプルレート / チャンネル数
                    let recorded_duration = recorded_sample_count as f32 / (sample_rate * channels as u32) as f32;
                    let _ = app_handle.emit("audio-level", AudioLevelEvent {
                        level,
                        timestamp,
                        recorded_duration,
                    });
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                log::info!("オーディオチャンネル切断");
                break;
            }
        }
    }

    writer.finalize()?;

    log::info!("WAV録音完了: {:?}", output_path);

    Ok(())
}

pub async fn pause_recording() -> Result<(), Box<dyn std::error::Error>> {
    Err("一時停止機能は未実装です".into())
}

pub async fn resume_recording() -> Result<(), Box<dyn std::error::Error>> {
    Err("一時停止機能は未実装です".into())
}

pub async fn stop_recording() -> Result<(), Box<dyn std::error::Error>> {
    let (control_tx, encoder_thread, output_path, wav_path, output_format, channels, sample_rate, capture_handle, user_data) = {
        let mut state = RECORDER_STATE.lock().map_err(|_| "ロック取得失敗")?;

        if state.state == RecordingState::Idle {
            return Err("録音中ではありません".into());
        }

        let control_tx = state.control_tx.take();
        let encoder_thread = state.encoder_thread.take();
        let output_path = state.output_path.take();
        let wav_path = state.wav_path.take();
        let output_format = state.output_format.take();
        let channels = state.channels;
        let sample_rate = state.sample_rate;
        let capture_handle = state.capture_handle.take();
        let user_data = state.user_data.take();

        state.state = RecordingState::Idle;

        (control_tx, encoder_thread, output_path, wav_path, output_format, channels, sample_rate, capture_handle, user_data)
    };

    // オーディオキャプチャを停止
    if let (Some(handle_addr), Some(data_addr)) = (capture_handle, user_data) {
        unsafe {
            let handle = handle_addr as AudioCaptureHandle;
            let data = data_addr as *mut c_void;

            audio_capture_stop(handle);

            // ユーザーデータのメモリを解放
            let _ = Box::from_raw(data as *mut CallbackData);
        }
        log::info!("オーディオキャプチャ停止");
    }

    // 停止メッセージを送信
    if let Some(tx) = control_tx {
        let _ = tx.send(ControlMessage::Stop);
    }

    // エンコーダースレッドの終了を待つ
    if let Some(thread) = encoder_thread {
        let _ = thread.join();
    }

    // フォーマット文字列を先に取得
    let format_str = output_format.as_ref().map(|f| f.as_str()).unwrap_or("wav");

    // MP3変換
    if format_str == "mp3" {
        if let (Some(wav), Some(output), Some(ch), Some(sr)) = (wav_path.as_ref(), output_path.as_ref(), channels, sample_rate) {
            log::info!("MP3変換を開始します");
            if let Err(e) = convert_wav_to_mp3(&wav, &output, ch, sr) {
                log::error!("MP3変換エラー: {:?}", e);
                return Err(format!("MP3変換に失敗: {:?}", e).into());
            }
        } else {
            log::warn!("MP3変換に必要な情報が不足しています");
        }
    }

    if let (Some(path), Some(ch), Some(sr)) = (output_path.clone(), channels, sample_rate) {
        log::info!("録音停止: {:?}", path);
        
        // 録音時間を計算（ファイルサイズから推定）
        let file_size = std::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(0);
        
        // 録音時間の推定（WAV/MP3の平均ビットレートから）
        let duration_seconds = if format_str == "mp3" {
            // MP3: 192kbps = 24KB/s
            file_size as f64 / 24000.0
        } else {
            // WAV: sample_rate * channels * 4 bytes/sample
            let bytes_per_second = sr as u64 * ch as u64 * 4;
            if bytes_per_second > 0 {
                file_size as f64 / bytes_per_second as f64
            } else {
                0.0
            }
        };
        
        // 履歴に追加
        let history_item = crate::history::RecordingHistoryItem {
            id: uuid::Uuid::new_v4().to_string(),
            filename: path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string(),
            filepath: path.to_string_lossy().to_string(),
            recorded_at: chrono::Local::now().to_rfc3339(),
            duration_seconds,
            file_size_bytes: file_size,
            format: format_str.to_string(),
            sample_rate: sr,
            channels: ch,
        };
        
        if let Err(e) = crate::history::add_recording(history_item) {
            log::error!("履歴保存エラー: {:?}", e);
        }
    }

    Ok(())
}

fn format_filename(pattern: &str) -> String {
    let now = Local::now();
    now.format(pattern).to_string()
}

// WAV→MP3変換関数
fn convert_wav_to_mp3(wav_path: &PathBuf, mp3_path: &PathBuf, channels: u16, sample_rate: u32) -> Result<(), Box<dyn std::error::Error>> {
    log::info!("MP3変換開始: {:?} → {:?}", wav_path, mp3_path);

    // WAVファイルを読み込み
    let mut reader = hound::WavReader::open(wav_path)?;

    // MP3エンコーダーを初期化
    let mut encoder = mp3lame_encoder::Builder::new().expect("MP3エンコーダーの初期化に失敗");
    encoder.set_num_channels(channels as u8).expect("チャンネル数設定失敗");
    encoder.set_sample_rate(sample_rate).expect("サンプルレート設定失敗");
    encoder.set_brate(mp3lame_encoder::Birtate::Kbps192).expect("ビットレート設定失敗");
    encoder.set_quality(mp3lame_encoder::Quality::Best).expect("品質設定失敗");

    let mut encoder = encoder.build().expect("エンコーダービルド失敗");

    // MP3ファイルを作成
    let mut mp3_file = File::create(mp3_path)?;

    // サンプルをチャンク単位で読み込んで変換
    const CHUNK_SIZE: usize = 8192;
    let mut left_channel = Vec::with_capacity(CHUNK_SIZE / channels as usize);
    let mut right_channel = Vec::with_capacity(CHUNK_SIZE / channels as usize);

    let samples: Vec<f32> = reader.samples::<f32>().map(|s| s.unwrap()).collect();

    // チャンネルを分離（インターリーブ → プレーナー）
    for (i, &sample) in samples.iter().enumerate() {
        if channels == 2 {
            if i % 2 == 0 {
                left_channel.push(sample);
            } else {
                right_channel.push(sample);
            }
        } else {
            left_channel.push(sample);
        }

        // チャンクサイズに達したらエンコード
        if left_channel.len() >= CHUNK_SIZE / channels as usize {
            let input = if channels == 2 {
                mp3lame_encoder::DualPcm {
                    left: &left_channel,
                    right: &right_channel,
                }
            } else {
                mp3lame_encoder::DualPcm {
                    left: &left_channel,
                    right: &[],
                }
            };

            let mut mp3_out_buffer = vec![MaybeUninit::uninit(); mp3lame_encoder::max_required_buffer_size(left_channel.len())];
            let encoded_size = encoder.encode(input, &mut mp3_out_buffer).expect("エンコード失敗");
            // MaybeUninitからu8スライスに変換
            let mp3_bytes = unsafe { std::slice::from_raw_parts(mp3_out_buffer.as_ptr() as *const u8, encoded_size) };
            mp3_file.write_all(mp3_bytes)?;

            left_channel.clear();
            right_channel.clear();
        }
    }

    // 残りのサンプルを処理
    if !left_channel.is_empty() {
        let input = if channels == 2 {
            mp3lame_encoder::DualPcm {
                left: &left_channel,
                right: &right_channel,
            }
        } else {
            mp3lame_encoder::DualPcm {
                left: &left_channel,
                right: &[],
            }
        };

        let mut mp3_out_buffer = vec![MaybeUninit::uninit(); mp3lame_encoder::max_required_buffer_size(left_channel.len())];
        let encoded_size = encoder.encode(input, &mut mp3_out_buffer).expect("エンコード失敗");
        let mp3_bytes = unsafe { std::slice::from_raw_parts(mp3_out_buffer.as_ptr() as *const u8, encoded_size) };
        mp3_file.write_all(mp3_bytes)?;
    }

    // エンコーダーをフラッシュ
    let mut mp3_out_buffer = vec![MaybeUninit::uninit(); mp3lame_encoder::max_required_buffer_size(0)];
    let encoded_size = encoder.flush::<mp3lame_encoder::FlushNoGap>(&mut mp3_out_buffer).expect("フラッシュ失敗");
    let mp3_bytes = unsafe { std::slice::from_raw_parts(mp3_out_buffer.as_ptr() as *const u8, encoded_size) };
    mp3_file.write_all(mp3_bytes)?;

    log::info!("MP3変換完了: {:?}", mp3_path);

    // 元のWAVファイルを削除
    std::fs::remove_file(wav_path)?;
    log::info!("WAVファイル削除: {:?}", wav_path);

    Ok(())
}
