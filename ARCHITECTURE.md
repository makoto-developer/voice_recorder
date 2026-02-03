# Architecture

Voice Recorderのアーキテクチャドキュメント

## 目次

- [システム概要](#システム概要)
- [アーキテクチャ図](#アーキテクチャ図)
- [レイヤー構成](#レイヤー構成)
- [コンポーネント詳細](#コンポーネント詳細)
- [データフロー](#データフロー)
- [ディレクトリ構造](#ディレクトリ構造)
- [技術スタック](#技術スタック)
- [設計判断（ADR）](#設計判断adr)

---

## システム概要

Voice Recorderは、macOSのシステムオーディオをキャプチャして録音するTauriベースのデスクトップアプリケーションです。

### 主要機能

- **システムオーディオ録音**: ScreenCaptureKit APIを使用した高品質な録音
- **無音検出**: 無音部分の自動スキップ（即座除去/遅延除去）
- **複数フォーマット対応**: WAV（無圧縮）、MP3（圧縮）
- **リアルタイム波形表示**: 録音中の音声レベル可視化
- **タイマー機能**: 録音開始・停止の遅延設定
- **設定永続化**: ユーザー設定の保存・復元

---

## アーキテクチャ図

```
┌─────────────────────────────────────────────────────────────┐
│                     Frontend (Web View)                      │
│  ┌─────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │  index.html │  │   main.js    │  │   styles.css     │   │
│  │             │  │              │  │                  │   │
│  │  - UI構造   │  │  - UIロジック │  │  - スタイル      │   │
│  │  - レイアウト│  │  - Tauri IPC │  │  - アニメーション │   │
│  └─────────────┘  └──────────────┘  └──────────────────┘   │
└──────────────────────────┬──────────────────────────────────┘
                           │ Tauri IPC (invoke/emit)
┌──────────────────────────▼──────────────────────────────────┐
│                   Backend (Rust + Tauri)                     │
│  ┌───────────────────────────────────────────────────────┐  │
│  │                      lib.rs                            │  │
│  │  - Tauriコマンド定義                                   │  │
│  │  - start_recording, stop_recording, etc.              │  │
│  └───────────────────────┬───────────────────────────────┘  │
│                          │                                   │
│  ┌───────────────────────▼───────────────────────────────┐  │
│  │          system_audio_recorder.rs                      │  │
│  │  - 録音状態管理 (RECORDER_STATE)                       │  │
│  │  - ネイティブAPIとの連携                               │  │
│  │  - WAV/MP3エンコーディング                             │  │
│  │  - 無音検出ロジック                                    │  │
│  └───────────────────────┬───────────────────────────────┘  │
│                          │                                   │
│  ┌───────────────────────▼───────────────────────────────┐  │
│  │                    config.rs                           │  │
│  │  - 設定の読み込み/保存                                 │  │
│  │  - デフォルト値管理                                    │  │
│  └────────────────────────────────────────────────────────┘  │
└──────────────────────────┬──────────────────────────────────┘
                           │ FFI (Foreign Function Interface)
┌──────────────────────────▼──────────────────────────────────┐
│               Native Layer (Objective-C++)                   │
│  ┌────────────────────────────────────────────────────────┐ │
│  │              audio_capture.mm/h                         │ │
│  │  - ScreenCaptureKit APIラッパー                         │ │
│  │  - オーディオストリーム取得                             │ │
│  │  - サンプルバッファ処理                                 │ │
│  │  - プレーナー/インターリーブ変換                        │ │
│  └───────────────────────┬────────────────────────────────┘ │
└──────────────────────────┼──────────────────────────────────┘
                           │
┌──────────────────────────▼──────────────────────────────────┐
│                    macOS System APIs                         │
│  ┌────────────────────────────────────────────────────────┐ │
│  │               ScreenCaptureKit                          │ │
│  │  - SCStreamConfiguration                                │ │
│  │  - SCStreamOutput                                       │ │
│  │  - SCContentSharingPicker                               │ │
│  └────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## レイヤー構成

### 1. Frontend Layer (プレゼンテーション層)

**責務**: ユーザーインターフェース、ユーザー入力の処理

- **技術**: HTML5, Vanilla JavaScript, CSS3
- **主要ファイル**:
  - `index.html`: UI構造定義
  - `src/main.js`: UIロジック、Tauri IPC呼び出し
  - `src/styles.css`: スタイル定義
- **機能**:
  - 録音ボタン（開始/停止/一時停止）
  - 設定パネル（出力先、フォーマット、無音検出など）
  - リアルタイム波形表示
  - 録音時間表示

### 2. Backend Layer (ビジネスロジック層)

**責務**: ビジネスロジック、状態管理、データ永続化

- **技術**: Rust, Tauri
- **主要モジュール**:

#### `lib.rs`
- Tauriコマンドの登録
- フロントエンドとバックエンドの橋渡し
- プラグインの設定（ログ、ダイアログ）

#### `system_audio_recorder.rs`
- 録音状態管理（`RECORDER_STATE`）
- ネイティブAPIとの連携
- オーディオデータの受信・処理
- WAV/MP3エンコーディング
- 無音検出アルゴリズム
- イベント送信（音声レベル、録音完了など）

#### `config.rs`
- アプリケーション設定の管理
- JSON形式での永続化
- デフォルト値の提供

### 3. Native Layer (システムインターフェース層)

**責務**: macOS固有APIへのアクセス

- **技術**: Objective-C++, C FFI
- **主要ファイル**:

#### `audio_capture.mm`
- ScreenCaptureKit APIのラッパー
- オーディオストリームの設定
- サンプルバッファの処理
- プレーナー形式からインターリーブ形式への変換
- エラーハンドリング

#### `audio_capture.h`
- C FFIインターフェース定義
- コールバック関数の型定義

---

## コンポーネント詳細

### Frontend Components

#### UIコントローラー (`src/main.js`)

```javascript
// 主要な機能
- recordingManager: 録音状態の管理
- configManager: 設定の読み込み/保存
- waveformRenderer: 波形描画
- eventListeners: ユーザーイベント処理
```

**主要な責務**:
- Tauriコマンドの呼び出し
- UIの更新（ボタン状態、タイマー表示など）
- リアルタイムイベントのリッスン（音声レベル、録音完了）
- 設定フォームの管理

### Backend Components

#### RecorderState (`system_audio_recorder.rs`)

```rust
struct RecorderState {
    state: RecordingState,          // Idle/Recording/Paused
    output_path: Option<PathBuf>,   // 最終出力パス
    wav_path: Option<PathBuf>,      // WAVファイルパス
    output_format: Option<String>,  // "wav" or "mp3"
    channels: Option<u16>,          // チャンネル数
    sample_rate: Option<u32>,       // サンプルレート
    control_tx: Option<Sender<ControlMessage>>,
    encoder_thread: Option<JoinHandle<()>>,
    app_handle: Option<AppHandle>,
    capture_handle: Option<usize>,  // ネイティブハンドル
    user_data: Option<usize>,       // コールバックデータ
}
```

**状態遷移**:
```
Idle → Recording → Idle
       ↓       ↑
       → Paused
```

#### 無音検出アルゴリズム

```rust
// 2つのモード
1. 即座除去モード (remove_silence_immediately = true)
   - 無音サンプルを即座にスキップ
   - バッファに追加しない

2. 遅延除去モード (remove_silence_immediately = false)
   - 無音が一定期間継続した場合のみスキップ
   - バッファリングして後から判定
```

### Native Components

#### AudioCapture (`audio_capture.mm`)

**主要な機能**:

1. **ストリーム初期化**
   ```objc
   - SCStreamConfiguration設定
   - 48kHz, 2ch, Float32フォーマット
   - excludeCurrentProcessDisplay設定
   ```

2. **サンプルバッファ処理**
   ```objc
   - CMSampleBufferからオーディオデータ取得
   - プレーナー/インターリーブ判定
   - 必要に応じてインターリーブ変換
   - Rustコールバックの呼び出し
   ```

3. **エラーハンドリング**
   - ストリーム開始エラー
   - 権限エラー（画面収録権限）
   - バッファ処理エラー

---

## データフロー

### 録音開始フロー

```
1. User clicks "Record" button
   │
   ▼
2. main.js: invoke('start_recording', config)
   │
   ▼
3. lib.rs: start_recording command
   │
   ▼
4. system_audio_recorder.rs:
   - RECORDER_STATE更新
   - ネイティブAPIコール準備
   │
   ▼
5. audio_capture.mm:
   - ScreenCaptureKit初期化
   - SCStream開始
   │
   ▼
6. macOS ScreenCaptureKit:
   - システムオーディオキャプチャ開始
   │
   ▼
7. Continuous audio data flow:
   ScreenCaptureKit → audio_callback → Rust → WAV/MP3エンコード
   │
   ▼
8. Real-time events:
   Rust → Tauri emit → main.js → UI update (waveform, timer)
```

### オーディオデータフロー

```
CMSampleBuffer (ScreenCaptureKit)
   │
   ▼ [audio_capture.mm]
AudioBufferList (Core Audio)
   │
   ▼ [format conversion]
Interleaved f32 samples
   │
   ▼ [FFI callback]
Rust Vec<f32>
   │
   ▼ [silence detection]
Filtered samples
   │
   ▼ [encoding]
WAV file / MP3 file
```

### 無音検出フロー

```
Audio samples
   │
   ▼ [RMS calculation]
Audio level (0.0 - 1.0)
   │
   ▼ [threshold comparison]
Is silent? (level < threshold)
   │
   ├─ Yes (silent)
   │  │
   │  ├─ [immediate mode]
   │  │  └─ Skip sample
   │  │
   │  └─ [duration mode]
   │     ├─ Increment silence counter
   │     └─ if (counter > duration) → Skip buffered samples
   │
   └─ No (not silent)
      ├─ Reset silence counter
      └─ Write to WAV buffer
```

---

## ディレクトリ構造

```
voice_recorder/
│
├── src/                          # フロントエンド
│   ├── main.js                   # UIロジック、Tauri IPC
│   └── styles.css                # スタイル定義
│
├── src-tauri/                    # バックエンド
│   ├── native/                   # ネイティブコード
│   │   ├── audio_capture.h       # C FFIヘッダー
│   │   └── audio_capture.mm      # ScreenCaptureKitラッパー
│   │
│   ├── src/                      # Rustコード
│   │   ├── main.rs               # エントリーポイント
│   │   ├── lib.rs                # Tauriコマンド定義
│   │   ├── system_audio_recorder.rs  # 録音ロジック
│   │   ├── recorder.rs           # (未使用: CPALベース)
│   │   └── config.rs             # 設定管理
│   │
│   ├── build.rs                  # ビルドスクリプト (Obj-C++コンパイル)
│   ├── Cargo.toml                # Rust依存関係
│   ├── tauri.conf.json           # Tauri設定
│   └── capabilities/             # Tauri権限設定
│
├── index.html                    # メインHTML
├── vite.config.js                # Viteビルド設定
├── package.json                  # npm依存関係
├── README.md                     # プロジェクト概要
└── ARCHITECTURE.md               # このドキュメント
```

---

## 技術スタック

### Frontend

| 技術 | バージョン | 用途 |
|------|-----------|------|
| HTML5 | - | UI構造 |
| Vanilla JavaScript | ES2020+ | UIロジック |
| CSS3 | - | スタイリング |
| Vite | ^7.3.1 | ビルドツール |

### Backend

| 技術 | バージョン | 用途 |
|------|-----------|------|
| Rust | 1.93+ (edition 2024) | バックエンドロジック |
| Tauri | 2.9.5 | アプリケーションフレームワーク |
| tokio | 1.49.0 | 非同期ランタイム |
| serde/serde_json | 1.0 | シリアライゼーション |
| hound | 3.5.1 | WAVエンコーダー |
| mp3lame-encoder | 0.2 | MP3エンコーダー |
| chrono | 0.4.43 | 日時処理 |
| lazy_static | 1.4 | グローバル状態管理 |

### Native

| 技術 | 用途 |
|------|------|
| Objective-C++ | macOS APIラッパー |
| ScreenCaptureKit | システムオーディオキャプチャ |
| Core Audio | オーディオデータ処理 |
| AVFoundation | メディアフレームワーク |

---

## 設計判断（ADR）

### ADR-001: Tauri採用

**背景**: デスクトップアプリケーションフレームワークの選定

**決定**: Tauri v2を採用

**理由**:
- 軽量（Electronと比較してバイナリサイズが小さい）
- Rustによる安全性・パフォーマンス
- ネイティブAPIへのアクセスが容易
- クロスプラットフォーム対応（将来のWindows/Linux対応）

**トレードオフ**:
- 学習コスト（Rust必須）
- エコシステムがElectronより小さい

---

### ADR-002: ScreenCaptureKit採用

**背景**: macOSでシステムオーディオをキャプチャする方法の選定

**決定**: ScreenCaptureKit APIを使用

**理由**:
- macOS 12.3以降の公式API
- 高品質なオーディオキャプチャ
- 権限管理が明確（画面収録権限）
- サンドボックス環境でも動作可能

**代替案と却下理由**:
- **Soundflower/BlackHole**: サードパーティ依存、ユーザーがインストール必要
- **Audio Hijack API**: 商用ライセンス必要
- **Core Audio HAL**: 複雑、権限管理が困難

**トレードオフ**:
- macOS 12.3以降が必須
- 画面収録権限が必要（ユーザーに説明が必要）

---

### ADR-003: プレーナー/インターリーブ変換

**背景**: ScreenCaptureKitから取得するオーディオデータがプレーナー形式の場合がある

**決定**: ネイティブレイヤーでインターリーブ形式に変換

**理由**:
- WAV/MP3エンコーダーがインターリーブ形式を期待
- 変換をObjective-C++で行うことで、Rust側のコードを簡潔化
- パフォーマンスの最適化（ネイティブコードで処理）

**実装**:
```objc
if (!isInterleaved) {
    // プレーナー → インターリーブ変換
    for (uint32_t frame = 0; frame < numFrames; frame++) {
        for (uint32_t ch = 0; ch < channelCount; ch++) {
            const float *channelData = (const float *)audioBufferList->mBuffers[ch].mData;
            interleavedBuffer[frame * channelCount + ch] = channelData[frame];
        }
    }
}
```

---

### ADR-004: 無音検出の2モード

**背景**: ユーザーによって無音の扱いが異なる

**決定**: 即座除去モードと遅延除去モードを提供

**理由**:
- **即座除去**: ライブストリーミング、リアルタイム録音に適する
- **遅延除去**: ポッドキャスト、音声コンテンツに適する（短い無音は保持）

**設定**:
```json
{
  "silenceDetection": true,
  "removeSilenceImmediately": false,  // false = 遅延除去
  "silenceThreshold": 0.01,
  "silenceDuration": 0.5              // 0.5秒以上の無音を除去
}
```

---

### ADR-005: WAV中間ファイル方式

**背景**: MP3出力時の処理方法

**決定**: 一度WAVファイルに書き込み、その後MP3に変換

**理由**:
- リアルタイムMP3エンコーディングは複雑
- WAVファイルをバッファとして使用することで、メモリ使用量を削減
- エンコーディングエラーが発生してもWAVファイルが残る（デバッグ容易）

**フロー**:
```
Audio samples → WAV file (temp) → MP3 encoder → MP3 file
                                                    ↓
                                            WAV削除 (optional)
```

**トレードオフ**:
- ディスク I/O が増加
- 一時的なディスク使用量が増加

---

### ADR-006: Rustのedition 2024採用

**背景**: Rustの最新エディションの採用判断

**決定**: edition 2024を使用（Rust 1.93以降）

**理由**:
- 最新の言語機能が使用可能
- パフォーマンス改善
- より安全なコード記述

**要件**:
- Rust 1.93 stable以降が必要

---

### ADR-007: lazy_staticによるグローバル状態管理

**背景**: 録音状態を複数のコマンド間で共有する必要がある

**決定**: `lazy_static` + `Arc<Mutex<RecorderState>>`を使用

**理由**:
- Tauriコマンドは独立した関数として定義される
- スレッドセーフな状態共有が必要
- `lazy_static`は初期化が簡潔

**実装**:
```rust
lazy_static::lazy_static! {
    static ref RECORDER_STATE: Arc<StdMutex<RecorderState>> =
        Arc::new(StdMutex::new(RecorderState { ... }));
}
```

**代替案と却下理由**:
- **Tauri State**: 複雑な状態管理には不向き
- **once_cell**: 当時未採用（現在はstd化）

---

### ADR-008: リアルタイムイベント送信

**背景**: UIへのリアルタイム情報提供

**決定**: Tauri's `emit` APIを使用してイベント送信

**理由**:
- Webソケットより簡潔
- Tauriのビルトイン機能
- 低レイテンシ

**イベント種類**:
```rust
- "audio-level": 音声レベル（波形表示用）
- "recording-complete": 録音完了
- "recording-error": エラー発生
```

---

## まとめ

このアーキテクチャにより、以下が実現されています：

1. **明確な責任分離**: Frontend/Backend/Nativeの3層構造
2. **高パフォーマンス**: ネイティブAPI活用とRustの効率性
3. **保守性**: モジュール化された設計
4. **拡張性**: 将来のWindows/Linux対応を考慮
5. **安全性**: Rustの型システムとエラーハンドリング

今後の改善点：
- Windows対応（WASAPI loopback）
- Linux対応（PulseAudio/PipeWire）
- テストカバレッジの向上
- パフォーマンスプロファイリング
