mod recorder;
mod system_audio_recorder;
mod config;
mod history;

use std::sync::{Arc, Mutex};

// 録音状態を管理
#[derive(Clone, Copy, Debug, PartialEq)]
enum AppRecordingState {
    Idle,
    Recording,
    Paused,
}

// グローバル状態
#[derive(Clone)]
struct AppState {
    recording_state: Arc<Mutex<AppRecordingState>>,
}

#[tauri::command]
async fn start_recording(
    config: system_audio_recorder::RecordingConfig,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let result = system_audio_recorder::start_recording(config, app.clone()).await
        .map_err(|e| e.to_string());

    if result.is_ok() {
        *state.recording_state.lock().unwrap() = AppRecordingState::Recording;
        let _ = update_tray_menu(&app, &state);
    }

    result
}

#[tauri::command]
async fn pause_recording(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let result = system_audio_recorder::pause_recording().await
        .map_err(|e| e.to_string());

    if result.is_ok() {
        *state.recording_state.lock().unwrap() = AppRecordingState::Paused;
        let _ = update_tray_menu(&app, &state);
    }

    result
}

#[tauri::command]
async fn resume_recording(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let result = system_audio_recorder::resume_recording().await
        .map_err(|e| e.to_string());

    if result.is_ok() {
        *state.recording_state.lock().unwrap() = AppRecordingState::Recording;
        let _ = update_tray_menu(&app, &state);
    }

    result
}

#[tauri::command]
async fn stop_recording(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let result = system_audio_recorder::stop_recording().await
        .map_err(|e| e.to_string());

    if result.is_ok() {
        *state.recording_state.lock().unwrap() = AppRecordingState::Idle;
        let _ = update_tray_menu(&app, &state);
    }

    result
}

#[tauri::command]
async fn select_output_directory() -> Result<Option<String>, String> {
    // TODO: implement directory selection
    Ok(None)
}

#[tauri::command]
async fn get_config() -> Result<config::AppConfig, String> {
    config::load_config()
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_config(config: config::AppConfig) -> Result<(), String> {
    config::save_config(&config)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_recordings() -> Result<Vec<history::RecordingHistoryItem>, String> {
    history::load_history()
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_recording(id: String) -> Result<(), String> {
    history::move_recording_to_trash(&id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn read_audio_file(filepath: String) -> Result<Vec<u8>, String> {
    std::fs::read(&filepath)
        .map_err(|e| format!("ファイル読み込みエラー: {}", e))
}

#[tauri::command]
async fn open_output_directory(path: String) -> Result<(), String> {
    // パスを展開（~をホームディレクトリに置換）
    let expanded_path = if path.starts_with("~/") {
        let home = dirs::home_dir()
            .ok_or("ホームディレクトリが見つかりません")?;
        home.join(path.trim_start_matches("~/"))
    } else {
        std::path::PathBuf::from(&path)
    };

    // ディレクトリが存在しない場合は作成
    if !expanded_path.exists() {
        std::fs::create_dir_all(&expanded_path)
            .map_err(|e| format!("ディレクトリ作成エラー: {}", e))?;
    }

    // プラットフォームごとのコマンドでディレクトリを開く
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&expanded_path)
            .spawn()
            .map_err(|e| format!("ディレクトリを開くエラー: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&expanded_path)
            .spawn()
            .map_err(|e| format!("ディレクトリを開くエラー: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&expanded_path)
            .spawn()
            .map_err(|e| format!("ディレクトリを開くエラー: {}", e))?;
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  // アプリケーション状態を初期化
  let app_state = AppState {
    recording_state: Arc::new(Mutex::new(AppRecordingState::Idle)),
  };

  tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_shell::init())
    .manage(app_state)
    .setup(|app| {
      if cfg!(debug_assertions) {
        // ログ設定（簡略化）
        if let Err(e) = app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        ) {
          eprintln!("ログプラグイン初期化エラー: {}", e);
        }
      }

      // システムトレイメニューをセットアップ
      if let Err(e) = setup_tray_menu(app) {
        eprintln!("トレイメニューセットアップエラー: {}", e);
        return Err(e);
      }

      log::info!("アプリケーション起動完了");
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
        start_recording,
        pause_recording,
        resume_recording,
        stop_recording,
        select_output_directory,
        get_config,
        save_config,
        open_output_directory,
        get_recordings,
        delete_recording,
        read_audio_file,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

// トレイメニューを更新
fn update_tray_menu(
    app: &tauri::AppHandle,
    state: &AppState,
) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tauri::image::Image;
    use tauri::Manager;

    let recording_state = *state.recording_state.lock().unwrap();

    // メニュー項目を作成
    let menu_items: Vec<Box<dyn tauri::menu::IsMenuItem<tauri::Wry>>> = match recording_state {
        AppRecordingState::Idle => {
            vec![
                Box::new(MenuItem::with_id(app, "show_window", "🖥 アプリ画面を開く", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "start_recording", "⏺ レコードを開始", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "pause_recording", "⏸ レコードを一時停止", false, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "about", "このアプリについて", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "feedback", "フィードバックを提出", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "quit", "終了する", true, None::<&str>).unwrap()),
            ]
        }
        AppRecordingState::Recording => {
            vec![
                Box::new(MenuItem::with_id(app, "show_window", "🖥 アプリ画面を開く", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "stop_recording", "⏹ レコードを停止", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "pause_recording", "⏸ レコードを一時停止", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "about", "このアプリについて", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "feedback", "フィードバックを提出", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "quit", "終了する", true, None::<&str>).unwrap()),
            ]
        }
        AppRecordingState::Paused => {
            vec![
                Box::new(MenuItem::with_id(app, "show_window", "🖥 アプリ画面を開く", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "stop_recording", "⏹ レコードを停止", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "resume_recording", "▶️ レコードを再開", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "about", "このアプリについて", true, None::<&str>).unwrap()),
                Box::new(MenuItem::with_id(app, "feedback", "フィードバックを提出", true, None::<&str>).unwrap()),
                Box::new(PredefinedMenuItem::separator(app).unwrap()),
                Box::new(MenuItem::with_id(app, "quit", "終了する", true, None::<&str>).unwrap()),
            ]
        }
    };

    // メニューアイテムへの参照を集める
    let menu_item_refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = menu_items
        .iter()
        .map(|item| item.as_ref() as &dyn tauri::menu::IsMenuItem<tauri::Wry>)
        .collect();

    let menu = Menu::with_items(app, &menu_item_refs)
        .map_err(|e| format!("メニュー作成エラー: {}", e))?;

    // トレイアイコンのメニューとアイコン自体を更新
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu))
            .map_err(|e| format!("メニュー設定エラー: {}", e))?;

        // メインアイコンも状態に応じて変更
        let icon_filename = match recording_state {
            AppRecordingState::Idle => {
                if cfg!(debug_assertions) {
                    "recorder_idle_test.png"
                } else {
                    "recorder_idle.png"
                }
            }
            AppRecordingState::Recording => {
                if cfg!(debug_assertions) {
                    "recorder_recording_test.png"
                } else {
                    "recorder_recording.png"
                }
            }
            AppRecordingState::Paused => {
                if cfg!(debug_assertions) {
                    "recorder_paused_test.png"
                } else {
                    "recorder_paused.png"
                }
            }
        };

        // 開発モードとリリースモードで異なるパスを試す
        let full_path = if cfg!(debug_assertions) {
            std::env::current_dir()
                .unwrap()
                .join("icons")
                .join(icon_filename)
        } else {
            match app.path().resource_dir() {
                Ok(dir) => dir.join("icons").join(icon_filename),
                Err(_) => {
                    log::error!("リソースディレクトリ取得エラー");
                    return Ok(());
                }
            }
        };

        log::info!("アイコン更新: state={:?}, path={:?}", recording_state, full_path);

        if let Ok(img) = image::open(&full_path) {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            let icon = Image::new_owned(rgba.into_raw(), width, height);
            let _ = tray.set_icon(Some(icon));
            log::info!("アイコン更新成功");
        } else {
            log::warn!("アイコン読み込み失敗: {:?}", full_path);
        }
    }

    Ok(())
}

fn setup_tray_menu(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::{
        Manager,
        menu::{Menu, MenuItem},
        tray::TrayIconBuilder,
    };

    // メニュー項目を作成
    let show_window_item = MenuItem::with_id(app, "show_window", "🖥 アプリ画面を開く", true, None::<&str>)?;
    let start_item = MenuItem::with_id(app, "start_recording", "⏺ レコードを開始", true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pause_recording", "⏸ レコードを一時停止", false, None::<&str>)?;
    let about_item = MenuItem::with_id(app, "about", "このアプリについて", true, None::<&str>)?;
    let feedback_item = MenuItem::with_id(app, "feedback", "フィードバックを提出", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "終了する", true, None::<&str>)?;

    // メニューを構築
    use tauri::menu::PredefinedMenuItem;
    let separator = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_window_item,
            &separator,
            &start_item,
            &pause_item,
            &separator,
            &about_item,
            &feedback_item,
            &separator,
            &quit_item,
        ],
    )?;

    // トレイアイコンを作成
    // アイコンを読み込み
    let icon_filename = if cfg!(debug_assertions) {
        "recorder_idle_test.png"
    } else {
        "recorder_idle.png"
    };

    let icon_path = if cfg!(debug_assertions) {
        // デバッグモード: current_dir()はsrc-tauriディレクトリを返す
        std::env::current_dir()
            .unwrap()
            .join("icons")
            .join(icon_filename)
    } else {
        // リリースモード: バンドルリソースパス
        app.path()
            .resource_dir()
            .map_err(|e| format!("リソースディレクトリ取得エラー: {}", e))?
            .join("icons")
            .join(icon_filename)
    };

    log::info!("トレイアイコンパス: {:?}", icon_path);

    let icon = if icon_path.exists() {
        if let Ok(img) = image::open(&icon_path) {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            log::info!("トレイアイコン読み込み成功: {}x{}", width, height);
            tauri::image::Image::new_owned(rgba.into_raw(), width, height)
        } else {
            log::error!("トレイアイコンの画像読み込みエラー: {:?}", icon_path);
            return Err("トレイアイコンの画像読み込みに失敗しました".into());
        }
    } else {
        log::error!("トレイアイコンファイルが存在しません: {:?}", icon_path);
        return Err(format!("トレイアイコンファイルが見つかりません: {:?}", icon_path).into());
    };

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .on_menu_event(|app, event| {
            let state = app.state::<AppState>();
            match event.id().as_ref() {
                "start_recording" => {
                    // デフォルト設定で録音開始
                    let output_dir = dirs::home_dir()
                        .unwrap_or_default()
                        .join("Music/VoiceRecorder")
                        .to_string_lossy()
                        .to_string();

                    let default_config = system_audio_recorder::RecordingConfig {
                        output_dir: Some(output_dir),
                        filename_pattern: "recording_{timestamp}".to_string(),
                        silence_threshold: 0.01,
                        silence_detection: false,
                        silence_duration: 2.0,
                        remove_silence_immediately: false,
                        output_format: "wav".to_string(),
                        start_delay: 0,
                        stop_delay: None,
                    };

                    let app_clone = app.clone();
                    let state_clone = state.inner().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = system_audio_recorder::start_recording(default_config, app_clone.clone()).await {
                            log::error!("録音開始エラー: {}", e);
                        } else {
                            *state_clone.recording_state.lock().unwrap() = AppRecordingState::Recording;
                            let _ = update_tray_menu(&app_clone, &state_clone);
                        }
                    });
                }
                "stop_recording" => {
                    let app_clone = app.clone();
                    let state_clone = state.inner().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = system_audio_recorder::stop_recording().await {
                            log::error!("録音停止エラー: {}", e);
                        } else {
                            *state_clone.recording_state.lock().unwrap() = AppRecordingState::Idle;
                            let _ = update_tray_menu(&app_clone, &state_clone);
                        }
                    });
                }
                "pause_recording" => {
                    let app_clone = app.clone();
                    let state_clone = state.inner().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = system_audio_recorder::pause_recording().await {
                            log::error!("一時停止エラー: {}", e);
                        } else {
                            *state_clone.recording_state.lock().unwrap() = AppRecordingState::Paused;
                            let _ = update_tray_menu(&app_clone, &state_clone);
                        }
                    });
                }
                "resume_recording" => {
                    let app_clone = app.clone();
                    let state_clone = state.inner().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = system_audio_recorder::resume_recording().await {
                            log::error!("再開エラー: {}", e);
                        } else {
                            *state_clone.recording_state.lock().unwrap() = AppRecordingState::Recording;
                            let _ = update_tray_menu(&app_clone, &state_clone);
                        }
                    });
                }
                "about" => {
                    // Aboutウィンドウを表示
                    use tauri::Manager;
                    if let Some(window) = app.get_webview_window("about") {
                        let _: Result<(), _> = window.show();
                        let _: Result<(), _> = window.set_focus();
                    } else {
                        let _ = tauri::WebviewWindowBuilder::new(
                            app,
                            "about",
                            tauri::WebviewUrl::App("about.html".into()),
                        )
                        .title("Voice Recorderについて")
                        .inner_size(400.0, 500.0)
                        .resizable(false)
                        .build();
                    }
                }
                "feedback" => {
                    // フィードバックページを開く
                    let url = "https://github.com/makoto-developer/voice_recorder_for_macos/issues/new?labels=feedback&template=feedback.yml";
                    #[cfg(target_os = "macos")]
                    {
                        let _ = std::process::Command::new("open").arg(url).spawn();
                    }
                    #[cfg(target_os = "windows")]
                    {
                        let _ = std::process::Command::new("cmd").args(&["/C", "start", url]).spawn();
                    }
                    #[cfg(target_os = "linux")]
                    {
                        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                    }
                }
                "show_window" => {
                    // メインウィンドウを表示
                    use tauri::Manager;
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = window.unminimize();
                    }
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}
