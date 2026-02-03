# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- Windows対応（WASAPI loopback使用）
- Linux対応（PulseAudio/PipeWire使用）
- 複数フォーマット追加（FLAC、AAC等）
- プレイリスト機能
- 波形編集機能
- タグ・メタデータ編集

## [0.1.0] - 2026-02-03

### Added
- 初回リリース
- システムオーディオ録音機能（macOS ScreenCaptureKit使用）
- WAV/MP3形式での録音
- 無音検出機能（即座除去/遅延除去の2モード）
- リアルタイム波形表示
- タイマー機能（開始遅延・停止遅延）
- 録音の一時停止/再開機能
- 録音履歴管理
- オーディオ再生機能（WAV/MP3）
- 再生時の波形表示とシーク機能
- 録音ファイルのゴミ箱移動機能
- 設定の永続化（JSON形式）
- macOS 12.3 (Monterey) 以降対応

### Technical
- Tauri v2.9.5 使用
- Rust edition 2024 使用
- ScreenCaptureKit APIによる高品質録音
- プレーナー/インターリーブ形式の自動変換
- mp3lame-encoder による MP3 エンコーディング
- hound による WAV エンコーディング

### Documentation
- 包括的な README.md
- アーキテクチャドキュメント（ARCHITECTURE.md）
- 開発ガイド（DEVELOPMENT.md）
- 貢献ガイドライン（CONTRIBUTING.md）
- セキュリティポリシー（SECURITY.md）
- プライバシーポリシー（PRIVACY.md）
- 行動規範（CODE_OF_CONDUCT.md）
- 第三者ライセンス（LICENSES_THIRD_PARTY.md）
- GitHub Issue/PRテンプレート

### Configuration
- EditorConfig設定（.editorconfig）
- Rustfmt設定（rustfmt.toml）
- Prettier設定（.prettierrc）
- コーディング規約の統一

[Unreleased]: https://github.com/makoto-developer/voice_recorder/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/makoto-developer/voice_recorder/releases/tag/v0.1.0
