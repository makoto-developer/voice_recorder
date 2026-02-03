# 貢献ガイドライン

Voice Recorderへの貢献を歓迎します！このドキュメントでは、プロジェクトへの貢献方法について説明します。

## 目次

- [行動規範](#行動規範)
- [貢献の方法](#貢献の方法)
- [開発環境のセットアップ](#開発環境のセットアップ)
- [コーディング規約](#コーディング規約)
- [プルリクエストの手順](#プルリクエストの手順)
- [バグレポート](#バグレポート)
- [機能リクエスト](#機能リクエスト)
- [コミットメッセージ](#コミットメッセージ)

## 行動規範

このプロジェクトに参加する全ての人は、以下の行動規範を守ってください：

- 他の貢献者を尊重する
- 建設的なフィードバックを提供する
- 問題解決に焦点を当てる
- オープンで友好的な雰囲気を維持する

## 貢献の方法

以下のような貢献を歓迎します：

- 🐛 **バグ修正**: バグを発見したら、issueを開いてから修正してください
- ✨ **新機能**: 新機能の提案や実装
- 📝 **ドキュメント**: README、コメント、ドキュメントの改善
- 🎨 **UI/UX**: ユーザーインターフェースの改善
- 🧪 **テスト**: テストコードの追加や改善
- 🌍 **翻訳**: 多言語対応（将来的に）

## 開発環境のセットアップ

### 前提条件

以下のツールをインストールしてください：

- **Rust**: 1.70以降
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- **Node.js**: 24以降 & **pnpm**: 9以降
  ```bash
  # Homebrewを使用する場合
  brew install node pnpm
  ```

- **Xcode Command Line Tools**:
  ```bash
  xcode-select --install
  ```

### クローンとセットアップ

```bash
# リポジトリをフォーク後、クローン
git clone https://github.com/YOUR_USERNAME/voice_recorder.git
cd voice_recorder

# 依存関係のインストール
pnpm install

# 開発モードで起動
pnpm tauri dev
```

### ビルド確認

```bash
# リリースビルド
pnpm tauri build

# Rustコードのみビルド
cd src-tauri
cargo build
```

### テスト実行

```bash
# Rustのテスト
cd src-tauri
cargo test

# フォーマットチェック
cargo fmt -- --check

# Lint
cargo clippy -- -D warnings
```

## コーディング規約

### 共通設定

プロジェクトには以下の設定ファイルがあり、エディタ/IDEに関わらずコーディング規約が統一されます：

- **`.editorconfig`**: インデント、改行コード、文字コードなどの基本設定（全エディタ対応）
- **`rustfmt.toml`**: Rustのフォーマット設定
- **`.prettierrc`**: JavaScript/CSS/HTML/JSONのフォーマット設定

これらの設定は自動的に適用されるため、エディタは自由に選択できます。

### Rust

- **フォーマット**: `cargo fmt`を使用（`rustfmt.toml`の設定が自動適用）
- **Lint**: `cargo clippy`でワーニングゼロを維持
- **命名規則**:
  - 関数/変数: `snake_case`
  - 型/構造体: `PascalCase`
  - 定数: `SCREAMING_SNAKE_CASE`

```rust
// ✅ Good
fn calculate_audio_level(samples: &[f32]) -> f32 {
    // ...
}

struct AudioBuffer {
    data: Vec<f32>,
}

const MAX_SAMPLE_RATE: u32 = 48000;

// ❌ Bad
fn CalculateAudioLevel(Samples: &[f32]) -> f32 { }
```

- **エラーハンドリング**: `Result`型を使用し、適切なエラーメッセージを提供

```rust
// ✅ Good
fn read_config() -> Result<AppConfig, Box<dyn std::error::Error>> {
    let config = load_config()
        .map_err(|e| format!("設定の読み込みに失敗: {}", e))?;
    Ok(config)
}
```

- **ドキュメント**: 公開APIには必ずドキュメントコメントを記述

```rust
/// 録音を開始します。
///
/// # Arguments
///
/// * `config` - 録音設定
///
/// # Errors
///
/// 権限がない場合やオーディオデバイスが見つからない場合にエラーを返します。
pub fn start_recording(config: RecordingConfig) -> Result<(), String> {
    // ...
}
```

### Objective-C++

- **命名規則**: Appleのガイドラインに従う
- **メモリ管理**: ARCを使用、手動管理が必要な場合は明確にコメント
- **型**: `BOOL`は`YES`/`NO`を使用（`true`/`false`ではない）

```objc
// ✅ Good
BOOL isInterleaved = !(asbd->mFormatFlags & kAudioFormatFlagIsNonInterleaved);

// ❌ Bad
bool isInterleaved = !(asbd->mFormatFlags & kAudioFormatFlagIsNonInterleaved);
```

### JavaScript

- **フォーマット**: `prettier`を使用（`.prettierrc`の設定が自動適用）
- **スタイル**: セミコロンを使用
- **命名規則**: `camelCase`
- **モダンな構文**: ES6+の機能を積極的に使用

```bash
# フォーマット実行
npx prettier --write "src/**/*.{js,css,html}"
```

```javascript
// ✅ Good
const formatTime = (seconds) => {
  const hours = Math.floor(seconds / 3600);
  return `${hours}:${minutes}:${secs}`;
};

// ❌ Bad
function formatTime(seconds) {
  var hours = Math.floor(seconds / 3600);
  return hours + ":" + minutes + ":" + secs;
}
```

### CSS

- **構造**: BEM記法を推奨
- **命名**: `kebab-case`

```css
/* ✅ Good */
.controls-section {
  display: flex;
}

.controls-section__timer {
  font-size: 2rem;
}

/* ❌ Bad */
.controlsSection {
  display: flex;
}
```

## プルリクエストの手順

1. **Issueの確認**: 大きな変更の場合は、まずissueを開いて議論

2. **ブランチの作成**:
   ```bash
   git checkout -b feature/your-feature-name
   # または
   git checkout -b fix/bug-description
   ```

3. **コードの変更**:
   - 小さく、焦点を絞った変更を心がける
   - コミットを論理的な単位に分割
   - テストを追加/更新

4. **テストとフォーマット**:
   ```bash
   # Rustコード
   cd src-tauri
   cargo fmt
   cargo clippy
   cargo test

   # 動作確認
   pnpm tauri dev
   ```

5. **コミット**:
   ```bash
   git add .
   git commit -m "feat: 新機能の説明"
   ```

6. **プッシュ**:
   ```bash
   git push origin feature/your-feature-name
   ```

7. **プルリクエストの作成**:
   - GitHubでプルリクエストを作成
   - テンプレートに従って記入
   - 変更内容を明確に説明
   - スクリーンショットや動画を添付（UI変更の場合）

8. **レビュー対応**:
   - レビューコメントに迅速に対応
   - 質問には丁寧に回答
   - 必要に応じて追加のコミットを行う

## バグレポート

バグを発見した場合は、以下の情報を含めてissueを作成してください：

### テンプレート

```markdown
## バグの説明
バグの内容を簡潔に説明してください。

## 再現手順
1. '...'をクリック
2. '...'を入力
3. エラーが発生

## 期待される動作
本来どうあるべきかを説明してください。

## 実際の動作
実際に何が起こったかを説明してください。

## 環境
- macOS バージョン: [例: 14.2 (Sonoma)]
- アプリバージョン: [例: v0.1.0]
- ハードウェア: [例: MacBook Pro M2]

## スクリーンショット
可能であれば、スクリーンショットを添付してください。

## 追加情報
その他、関連する情報があれば記載してください。
```

## 機能リクエスト

新機能の提案は大歓迎です！以下の情報を含めてissueを作成してください：

### テンプレート

```markdown
## 機能の説明
どのような機能を追加したいかを説明してください。

## 動機
なぜこの機能が必要なのかを説明してください。

## 提案する解決策
どのように実装すればよいかのアイデアがあれば記載してください。

## 代替案
検討した他の方法があれば記載してください。

## 追加コンテキスト
その他、関連する情報があれば記載してください。
```

## コミットメッセージ

[Conventional Commits](https://www.conventionalcommits.org/)に従ってください：

### フォーマット

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Type（必須）

- `feat`: 新機能
- `fix`: バグ修正
- `docs`: ドキュメントのみの変更
- `style`: コードの意味に影響しない変更（空白、フォーマットなど）
- `refactor`: バグ修正や機能追加ではないコード変更
- `perf`: パフォーマンス改善
- `test`: テストの追加や修正
- `chore`: ビルドプロセスやツールの変更

### Scope（任意）

変更の範囲を示します：

- `audio`: オーディオキャプチャ関連
- `ui`: ユーザーインターフェース
- `config`: 設定関連
- `recorder`: 録音機能
- `mp3`: MP3エンコーディング

### 例

```bash
# 新機能
git commit -m "feat(audio): プレーナー形式のオーディオデータに対応"

# バグ修正
git commit -m "fix(ui): 波形表示が正しく更新されない問題を修正"

# ドキュメント
git commit -m "docs: READMEにトラブルシューティングセクションを追加"

# リファクタリング
git commit -m "refactor(recorder): 無音検出ロジックを分離"

# 詳細な説明を含む場合
git commit -m "feat(mp3): MP3エンコーディング機能を追加

mp3lame-encoderを使用してWAVからMP3への変換を実装。
192kbpsのビットレートで高品質な圧縮を実現。

Closes #123"
```

## 質問やサポート

質問がある場合は、以下の方法でお問い合わせください：

- **GitHub Issues**: バグや機能リクエスト
- **GitHub Discussions**: 一般的な質問や議論（有効化されている場合）

## ライセンス

このプロジェクトに貢献することで、あなたの貢献が[CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/)ライセンスの下でライセンスされることに同意したものとみなされます。

---

ご協力ありがとうございます！🎉
