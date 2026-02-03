# Voice Recorder

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-blue.svg" alt="Version">
  <img src="https://img.shields.io/badge/license-CC--BY--NC--4.0-green.svg" alt="License">
  <img src="https://img.shields.io/badge/platform-macOS%2012.3%2B-lightgrey.svg" alt="Platform">
  <img src="https://img.shields.io/badge/rust-1.93%2B-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/tauri-2.9-blue.svg" alt="Tauri">
</p>

macOS/Windows/Linux(まずはUbuntu対応予定)のシステムオーディオ録音アプリケーション。

システムから再生されている音声を高品質で録音できます。

> **📢 現在のステータス**: v0.1.0 - macOS対応版をリリース | [CHANGELOG](./CHANGELOG.md)

## 特徴

### 録音機能
- 🎤 **システムオーディオ録音**: macOSのScreenCaptureKitを使用して、システムから再生される音声を録音
- 🔇 **無音検出**: 無音部分を自動検出してスキップ（即座除去モードあり）
- 🎵 **複数フォーマット対応**: WAV（無圧縮）とMP3（圧縮）での出力をサポート
- ⏱️ **タイマー機能**: 録音開始・停止の遅延設定が可能
- 📊 **リアルタイム波形表示**: 録音中の音声レベルを視覚的に確認
- ⏸️ **一時停止/再開**: 録音を一時停止して再開可能

### 履歴・再生機能
- 📚 **録音履歴管理**: 録音したファイルの履歴を自動保存
- 🎧 **オーディオ再生**: WAV/MP3ファイルを直接再生
- 📊 **波形表示**: 再生中のファイルの波形をリアルタイム表示（正規化済み）
- ⏯️ **再生コントロール**: 再生/一時停止/停止の完全対応
- 🎯 **シーク機能**: 波形クリックで好きな位置にジャンプ
- 🗑️ **ファイル削除**: ゴミ箱への安全な移動
- 🎨 **モダンなUI**: タブ切り替えとグラデーションデザイン

## プラットフォーム

**現在対応**: macOS 12.3 (Monterey) 以降

**将来の対応予定**:
- Windows（WASAPI loopback使用）
- Linux（PulseAudio/PipeWire使用）

## 使い方

### 基本的な録音手順

1. **録音ボタン**（丸いボタン）をクリックして録音を開始
2. **一時停止ボタン**で録音を一時停止/再開
3. **録音ボタン**（停止ボタンに変化）をもう一度クリックして録音を停止

### 録音履歴と再生

#### 履歴タブ
- **履歴タブ**をクリックすると、録音したファイルの一覧を表示
- 各録音アイテムには以下の情報が表示されます：
  - ファイル名
  - 録音日時
  - 録音時間
  - ファイル形式（WAV/MP3）

#### 再生機能
- **▶️ ボタン**: 再生開始 / 一時停止
  - 再生中は ⏸️ アイコンに変化
  - クリックで一時停止 → 再度クリックで再開
- **⏹️ ボタン**: 完全停止（最初に戻る）
- **🗑️ ボタン**: ファイルをゴミ箱に移動

#### 波形とシーク
- 再生中は波形エリアに音声波形を表示
- **波形の色**:
  - 紫〜ピンク: 再生済み部分
  - グレー: 未再生部分
  - 赤い縦線: 現在の再生位置
- **波形クリック**: 好きな位置にジャンプ（再生中・一時停止中どちらも可能）
- **時間表示**: 「現在時間 / 全体時間」を表示

#### 履歴管理
- **履歴をクリア**: すべての履歴を削除（ファイルは削除されません）
- 履歴データは `~/.config/voice-recorder/history.json` に保存されます

### 設定項目

#### 出力先
- **出力先**: 録音ファイルの保存先ディレクトリ（デフォルト: `~/Downloads`）
- **選択**: ダイアログから保存先を選択
- **開く**: 現在の保存先をFinderで開く

#### ファイル設定
- **ファイル名パターン**: 保存ファイル名の形式（strftimeフォーマット対応）
  - デフォルト: `voice_recorder_%Y-%m-%d-%H-%M-%S`
  - 例: `voice_recorder_2024-01-15-14-30-45.wav`
- **出力フォーマット**:
  - `WAV`: 無圧縮、高品質（ファイルサイズ大）
  - `MP3`: 圧縮、192kbps（ファイルサイズ小）

#### タイマー
- **開始タイマー**: 録音開始ボタンを押してから実際に録音が始まるまでの遅延（秒）
- **停止タイマー**: 録音開始後、自動的に停止するまでの時間（秒）

#### 無音検出
- **無音検出を有効化**: 無音部分を検出してスキップする機能を有効化
- **無音を即座に除去**: チェックすると無音を即座にスキップ（未チェックの場合は「無音継続時間」に従う）
- **無音レベル閾値**: 無音と判定する音量レベル（0.0〜1.0、推奨: 0.01）
- **無音継続時間**: 無音がこの秒数以上続いた場合にスキップ（秒、推奨: 0.5）

### 権限設定

macOSの場合、初回起動時にシステム設定で以下の権限を付与する必要があります：

1. **システム設定** > **プライバシーとセキュリティ** > **画面収録**
2. Voice Recorderアプリを許可リストに追加

## インストール

### 前提条件

- Rust (1.70以降)
- Node.js (18以降)
- Xcode Command Line Tools

### セットアップ

```bash
# リポジトリのクローン
git clone https://github.com/makoto-developer/voice_recorder.git
cd voice_recorder

# 依存関係のインストール
pnpm install

# 開発モードで起動
pnpm tauri dev
```

### ビルド

```bash
# リリースビルド
pnpm tauri build
```

ビルドされたアプリは `src-tauri/target/release/bundle/` 内に生成されます。

## 技術スタック

### フレームワーク・言語
- **フレームワーク**: [Tauri](https://tauri.app/) v2
- **バックエンド**: Rust
- **フロントエンド**: HTML/CSS/JavaScript (Vanilla)

### オーディオ処理
- **オーディオキャプチャ**: ScreenCaptureKit (Objective-C++)
- **MP3エンコーディング**: [mp3lame-encoder](https://crates.io/crates/mp3lame-encoder)
- **WAV処理**: [hound](https://crates.io/crates/hound)
- **波形生成**: Web Audio API

### データ管理
- **履歴保存**: JSON形式（`~/.config/voice-recorder/history.json`）
- **設定管理**: JSON形式（`~/.config/voice-recorder/config.json`）
- **ファイル削除**: [trash](https://crates.io/crates/trash) クレート（クロスプラットフォーム対応）

### その他
- **UUID生成**: [uuid](https://crates.io/crates/uuid)
- **日時処理**: [chrono](https://crates.io/crates/chrono)

## ライセンス

このプロジェクトは [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) ライセンスの下で公開されています。

詳細は [LICENSE](./LICENSE) ファイルをご確認ください。

### 使用について

- ✅ 個人利用・学習目的での使用
- ✅ 改変・再配布（クレジット表示必須）
- ❌ 商用利用

### 依存ライブラリのライセンス

本プロジェクトは複数のオープンソースライブラリを使用しています：

#### 主要ライブラリ
- **Tauri**: MIT/Apache-2.0
- **Rust標準ライブラリ**: MIT/Apache-2.0
- **tokio**: MIT
- **serde/serde_json**: MIT/Apache-2.0

#### オーディオ処理
- **hound** (WAVエンコーダー): Apache-2.0
- **mp3lame-encoder** (MP3エンコーダー): **LGPL 2.0+** ⚠️
  - LAME MP3エンコーダーのRustバインディング
  - 動的リンクとして使用
  - オリジナル: https://lame.sourceforge.io/
  - ライセンス: https://www.gnu.org/licenses/old-licenses/lgpl-2.0.html

#### その他
- **chrono**: MIT/Apache-2.0
- **uuid**: Apache-2.0 / MIT
- **image**: MIT/Apache-2.0
- **trash**: MIT

**注意**: mp3lame-encoderはLGPL 2.0+でライセンスされています。本アプリケーションはこのライブラリを動的にリンクしており、ユーザーは自由にLGPLライブラリを置き換えることができます。LGPLの詳細については、上記のライセンスリンクをご確認ください。

### 改変・再配布時のお願い

このソフトウェアを改変して公開する場合、以下のご協力をお願いします：

- 公開時に [GitHub Issues](https://github.com/makoto-developer/voice_recorder/issues) で連絡
- 元のプロジェクトへのリンクを記載
- 変更内容の説明（任意ですが歓迎します）

これらは法的義務ではありませんが、コミュニティの発展のためご協力をお願いいたします。

## ドキュメント

### 📚 ユーザー向け
- **[FAQ.md](./FAQ.md)**: よくある質問（インストール、使い方、トラブルシューティング）
- **[CHANGELOG.md](./CHANGELOG.md)**: 変更履歴（バージョンごとの変更内容）

### 🔧 開発者向け
- **[ARCHITECTURE.md](./ARCHITECTURE.md)**: 詳細なアーキテクチャ設計（レイヤー構成、データフロー、設計判断）
- **[DEVELOPMENT.md](./DEVELOPMENT.md)**: 開発ガイド（セットアップ、ビルド、デバッグ）
- **[CONTRIBUTING.md](./CONTRIBUTING.md)**: 貢献ガイドライン（コーディング規約、PR手順）

### 📋 ポリシー・規約
- **[SECURITY.md](./SECURITY.md)**: セキュリティポリシー（脆弱性報告、セキュリティのベストプラクティス）
- **[PRIVACY.md](./PRIVACY.md)**: プライバシーポリシー（データの取り扱い、ユーザーの権利）
- **[CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)**: 行動規範
- **[LICENSE](./LICENSE)**: プロジェクトライセンス（CC BY-NC 4.0）
- **[LICENSES_THIRD_PARTY.md](./LICENSES_THIRD_PARTY.md)**: 第三者ライセンス（全依存ライブラリのライセンス情報）

## アーキテクチャ

> 📖 詳細な設計情報は [ARCHITECTURE.md](./ARCHITECTURE.md) を参照してください

### プロジェクト構造

```
voice_recorder/
├── src/                    # フロントエンド
│   ├── main.js            # メインロジック
│   ├── history.js         # 履歴管理
│   ├── player.js          # オーディオ再生
│   └── styles.css         # スタイル
├── src-tauri/             # バックエンド
│   ├── native/            # Objective-C++コード
│   │   ├── audio_capture.h
│   │   └── audio_capture.mm
│   └── src/               # Rustコード
│       ├── main.rs
│       ├── lib.rs
│       ├── system_audio_recorder.rs
│       ├── config.rs
│       └── history.rs     # 履歴データ管理
└── index.html             # メインHTML
```

### オーディオ処理フロー

#### 録音フロー
```
ScreenCaptureKit (macOS)
    ↓
CMSampleBuffer取得
    ↓
プレーナー/インターリーブ判定
    ↓
必要に応じてインターリーブに変換
    ↓
無音検出（オプション）
    ↓
WAVバッファに書き込み
    ↓
リアルタイム波形データをフロントエンドに送信
    ↓
録音停止時:
  - WAV出力
  - MP3変換（オプション）
  - 履歴データ生成（メタデータ収集）
  - history.jsonに保存
```

#### 再生フロー
```
履歴タブで▶️クリック
    ↓
Tauri経由でファイル読み込み
    ↓
Web Audio APIでデコード
    ↓
波形データ生成（200ポイント、正規化）
    ↓
HTML5 Audio Elementで再生
    ↓
リアルタイム波形表示（進捗バー）
    ↓
シーク/一時停止/停止のコントロール
```

### プレーナー形式の処理

ScreenCaptureKitから取得するオーディオデータは、プレーナー形式（チャンネルが分離）の場合があります。このアプリでは自動的にインターリーブ形式に変換して処理します。

```objc
// audio_capture.mm内の処理
BOOL isInterleaved = !(asbd->mFormatFlags & kAudioFormatFlagIsNonInterleaved);

if (!isInterleaved) {
    // プレーナー形式 → インターリーブに変換
    for (uint32_t frame = 0; frame < numFrames; frame++) {
        for (uint32_t ch = 0; ch < channelCount; ch++) {
            const float *channelData = (const float *)audioBufferList->mBuffers[ch].mData;
            interleavedBuffer[frame * channelCount + ch] = channelData[frame];
        }
    }
}
```

## トラブルシューティング

### 録音できない

1. **システム設定** > **プライバシーとセキュリティ** > **画面収録**で権限を確認
2. アプリを再起動
3. macOSを再起動

### 音質が悪い（機械のような声）

この問題はプレーナー形式のオーディオデータの処理不備が原因でしたが、現在のバージョンで修正済みです。最新版をご使用ください。

### MP3ファイルが生成されない

1. WAVファイルが正常に生成されているか確認
2. ログを確認（`pnpm tauri dev`で起動してターミナル出力を確認）
3. ディスク容量を確認

### 再生できない・波形が表示されない

1. ファイルが存在するか確認（削除されていないか）
2. ブラウザのコンソールでエラーを確認（開発者ツール → Console）
3. assetプロトコルの設定を確認（`tauri.conf.json`の`assetProtocol.scope`）
4. ファイル形式がWAVまたはMP3であることを確認

### 履歴が表示されない

1. `~/.config/voice-recorder/history.json`が存在するか確認
2. JSONファイルの形式が正しいか確認
3. 録音を一度実行して履歴が生成されるか確認

## 今後の予定

- [ ] Windows対応（WASAPI loopback使用）
- [ ] Linux対応（PulseAudio/PipeWire使用）
- [ ] 複数フォーマット追加（FLAC、AAC等）
- [ ] プレイリスト機能
- [x] 録音履歴管理 ✅
- [x] オーディオ再生機能 ✅
- [ ] 波形編集機能
- [ ] タグ・メタデータ編集

## コントリビュート

プルリクエストを歓迎します。大きな変更の場合は、まずissueを開いて変更内容を議論してください。

改変・再配布時のお願い：
- 公開時に [GitHub Issues](https://github.com/makoto-developer/voice_recorder/issues) で連絡
- 元のプロジェクトへのリンクを記載
- 変更内容の説明（任意ですが歓迎します）

これらは法的義務ではありませんが、コミュニティの発展のためご協力をお願いいたします。

## 参考資料

- [Tauri公式ドキュメント](https://tauri.app/)
- [ScreenCaptureKit - Apple Developer](https://developer.apple.com/documentation/screencapturekit)
- [mp3lame-encoder - crates.io](https://crates.io/crates/mp3lame-encoder)
