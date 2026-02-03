# 開発ガイド

## セットアップ

### 必要な環境

- Rust (1.77.2+)
- Node.js (24+)
- pnpm (9+)

### インストール

```bash
# 依存関係のインストール
pnpm install

# Rustの依存関係（自動）
cargo build --manifest-path=src-tauri/Cargo.toml
```

## 開発モードでの起動

```bash
# 開発サーバー起動（ホットリロード有効）
pnpm tauri dev
```

または

```bash
# Viteを別ターミナルで起動
pnpm dev

# 別ターミナルでTauriを起動
cd src-tauri
cargo tauri dev
```

## ビルド

```bash
# 本番用ビルド
pnpm tauri build
```

## 現在の実装状況

### ✅ 完了

#### フロントエンド
- 基本UI（録音/一時停止/停止ボタン）
- 録音時間表示
- タイマー設定UI
- 出力設定UI（WAV/MP3対応）
- 無音検出設定UI（即座除去/遅延除去モード）
- ステータス表示
- リアルタイム波形表示

#### バックエンド
- プロジェクト構造
- Tauri統合
- 録音状態管理（Idle/Recording/Paused）
- ファイル名生成（日付フォーマット、strftime対応）
- 出力ディレクトリ管理
- Tauriコマンド（start_recording, pause_recording, resume_recording, stop_recording）
- **ScreenCaptureKit統合**（macOSシステムオーディオキャプチャ）
- **MP3エンコーディング**（mp3lame-encoder）
- **無音検出機能**（即座除去/遅延除去の2モード）
- **設定の永続化**（JSON形式）
- **タイマー機能**（開始遅延、停止遅延）
- **プレーナー/インターリーブ変換**（ネイティブレイヤー）

#### ネイティブレイヤー
- ScreenCaptureKit APIラッパー（Objective-C++）
- オーディオストリーム処理
- サンプルバッファ処理
- プレーナー形式からインターリーブ形式への変換

### 🚧 今後の予定

- Windows対応（WASAPI loopback）
- Linux対応（PulseAudio/PipeWire）
- 複数フォーマット追加（FLAC、AAC等）
- プレイリスト機能
- 録音履歴管理
- テストカバレッジの向上

## テスト方法

### UIの確認

1. アプリケーションを起動
2. 各ボタンの配置・デザインを確認
3. 設定フィールドの入力を確認

### 録音機能のテスト（現在はスタブ）

1. 「録音開始」ボタンをクリック
2. コンソールログで "録音開始" メッセージを確認
3. 「一時停止」ボタンをクリック
4. 「停止」ボタンをクリック
5. コンソールログで "録音停止" メッセージを確認

## 技術スタック

- **フロントエンド**: Vanilla JavaScript + Vite
- **バックエンド**: Rust (edition 2024) + Tauri v2
- **UI**: カスタムCSS
- **オーディオキャプチャ**: ScreenCaptureKit (macOS 12.3+)
- **エンコーディング**: hound (WAV), mp3lame-encoder (MP3)
- **ネイティブレイヤー**: Objective-C++ (ScreenCaptureKit API wrapper)

詳細は[ARCHITECTURE.md](./ARCHITECTURE.md)を参照してください。

## ディレクトリ構造

```
voice_recorder/
├── src/                          # フロントエンドソース
│   ├── main.js                   # メインロジック
│   └── styles.css                # スタイル
├── src-tauri/                    # Rustバックエンド
│   ├── native/                   # ネイティブコード（Objective-C++）
│   │   ├── audio_capture.h       # C FFIヘッダー
│   │   └── audio_capture.mm      # ScreenCaptureKitラッパー
│   ├── src/
│   │   ├── lib.rs                # Tauriコマンド定義
│   │   ├── main.rs               # エントリーポイント
│   │   ├── system_audio_recorder.rs  # システムオーディオ録音
│   │   ├── recorder.rs           # (未使用)
│   │   └── config.rs             # 設定管理
│   ├── build.rs                  # ビルドスクリプト
│   ├── Cargo.toml                # Rust依存関係
│   └── tauri.conf.json           # Tauri設定
├── dist/                         # ビルド出力
├── index.html                    # メインHTML
├── vite.config.js                # Vite設定
├── package.json                  # npm設定
├── README.md                     # プロジェクト概要
├── ARCHITECTURE.md               # アーキテクチャドキュメント
├── DEVELOPMENT.md                # 開発ガイド（このファイル）
└── CONTRIBUTING.md               # 貢献ガイドライン
```

詳細なアーキテクチャは[ARCHITECTURE.md](./ARCHITECTURE.md)を参照してください。

## デバッグ

### Rustのログ

開発モード（`cargo tauri dev`）では、Rustのログがターミナルに表示されます。

### JavaScriptのログ

ブラウザの開発者ツール（DevTools）を開いて、コンソールログを確認できます。

### ホットリロード

フロントエンド（HTML/CSS/JS）の変更は自動的にリロードされます。
Rustコードの変更は自動的に再コンパイルされ、アプリが再起動します。

## 次のステップ

1. リアルタイム波形表示の実装
2. タイマー機能の実装
3. 設定の永続化
4. 無音検出機能の実装
5. 実際のオーディオキャプチャとMP3エンコーディングの完全実装
