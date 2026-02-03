# mise タスク管理

## セットアップ

```bash
# miseをインストール（初回のみ）
curl https://mise.run | sh

# ツールをインストール
mise install

# 設定を信頼
mise trust
```

## 利用可能なタスク

### 開発

```bash
# 依存関係をインストール
mise run deps

# 開発サーバーを起動
mise run dev

# フロントエンドをビルド
mise run vite-build

# ビルド済みフロントエンドをプレビュー
mise run preview
```

### ビルド

```bash
# 本番用ビルド
mise run build
```

### コード品質

```bash
# Rustコードのチェック（型チェック・lint）
mise run check

# Rustコードをフォーマット（チェックのみ）
mise run fmt

# Rustコードをフォーマット（自動修正）
mise run fmt-fix

# テストを実行
mise run test
```

### メンテナンス

```bash
# ビルド成果物を削除
mise run clean

# 依存関係を更新
mise run update-deps
```

## ツールバージョン

`.mise.toml`で以下のバージョンが固定されています：

- **Rust**: nightly（edition2024サポートのため）
- **Node.js**: 24

## 現在のコード品質の問題

`mise run check`を実行すると、以下の問題が検出されます：

### Dead Code（未使用のコード）

- `RecordingConfig`構造体
- `RecordingState`列挙型
- `ControlMessage`列挙型
- `RecorderState`構造体
- `AudioLevelEvent`構造体
- 複数の未使用関数（`start_recording`, `pause_recording`, `resume_recording`, `stop_recording`等）

### Clippy警告

- `run_encoder`関数の引数が多すぎる（9個 > 7個）
- `src/config.rs:77`の冗長なクロージャ

### 推奨対応

1. 未使用のコードを削除するか、`#[allow(dead_code)]`アトリビュートを追加
2. `run_encoder`の引数を構造体にまとめる
3. 冗長なクロージャを関数参照に置き換える

## トラブルシューティング

### edition2024エラーが出る場合

依存関係（`coreaudio-sys`）がedition2024を必要とするため、Rust nightlyが必須です。

```bash
# nightlyバージョンを確認
mise current rust

# nightlyでない場合は再インストール
mise install rust@nightly
```
