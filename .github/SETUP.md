# GitHubリポジトリ公開セットアップガイド

このドキュメントでは、Voice RecorderをGitHubで公開するための完全なセットアップ手順を説明します。

## 📋 作成済みファイル一覧

### ルートディレクトリ

- ✅ `README.md` - プロジェクトの概要とドキュメント
- ✅ `CONTRIBUTING.md` - 貢献ガイドライン
- ✅ `LICENSE` - CC BY-NC 4.0ライセンス
- ✅ `CODE_OF_CONDUCT.md` - 行動規範
- ✅ `SECURITY.md` - セキュリティポリシー

### .github ディレクトリ

- ✅ `.github/ISSUE_TEMPLATE/bug_report.yml` - バグレポートテンプレート
- ✅ `.github/ISSUE_TEMPLATE/feature_request.yml` - 機能リクエストテンプレート
- ✅ `.github/ISSUE_TEMPLATE/question.yml` - 質問・フィードバックテンプレート
- ✅ `.github/ISSUE_TEMPLATE/config.yml` - Issueテンプレート設定
- ✅ `.github/PULL_REQUEST_TEMPLATE.md` - プルリクエストテンプレート
- ✅ `.github/LABELS.md` - ラベル設定ガイド

## 🚀 セットアップ手順

### 1. GitHubリポジトリの作成

```bash
# 既存のリポジトリがない場合
# GitHubでリポジトリを作成: https://github.com/new

# リポジトリ名: voice_recorder
# 説明: システムオーディオ録音アプリケーション
# Public/Private: Public
# README, .gitignore, LICENSE: チェックしない（既にある）
```

### 2. リポジトリの初期化とプッシュ

```bash
cd /Users/user/work/repositories/github.com/makoto-developer/voice_recorder

# Gitの初期化（まだの場合）
git init

# すべてのファイルをステージング
git add .

# 初回コミット
git commit -m "feat: 初回コミット - システムオーディオ録音アプリケーション"

# リモートリポジトリを追加
git remote add origin https://github.com/makoto-developer/voice_recorder.git

# プッシュ
git branch -M main
git push -u origin main
```

### 3. GitHubラベルの設定

以下のいずれかの方法でラベルを設定してください：

#### 方法A: GitHub CLI（推奨）

```bash
# GitHub CLIをインストール（まだの場合）
brew install gh

# GitHubにログイン
gh auth login

# ラベルを一括設定
cd /Users/user/work/repositories/github.com/makoto-developer/voice_recorder

gh label create "bug" --color "d73a4a" --description "予期しない問題または意図しない行動を示します" --force
gh label create "documentation" --color "0075ca" --description "ドキュメンテーションに改善や追加が必要であることを示します" --force
gh label create "duplicate" --color "cfd3d7" --description "似た issue、pull request、ディスカッションを示します" --force
gh label create "enhancement" --color "a2eeef" --description "新しい機能のリクエスト" --force
gh label create "feedback" --color "1845cf" --description "アプリに対して、評価や改善点・感想など。現状と理想のギャップを埋めるための建設的な対話をすること。" --force
gh label create "good first issue" --color "7057ff" --description "初回のコントリビューターに適したissueを示します" --force
gh label create "help wanted" --color "008672" --description "メンテナーが Issue もしくはプルリクエストに助けを求めていることを示します" --force
gh label create "invalid" --color "e4e669" --description "issue、pull request、ディスカッションが関係なくなっていることを示します" --force
gh label create "question" --color "d876e3" --description "issue、pull request、ディスカッションにさらに情報が必要であることを示します" --force
gh label create "wontfix" --color "ffffff" --description "issue、pull request、ディスカッションに対する作業が続けられないことを示します" --force
```

#### 方法B: Web UI

詳細は `.github/LABELS.md` を参照してください。

### 4. リポジトリ設定の確認

#### 一般設定

- **Settings** > **General**
  - Description: プロジェクトの説明を入力
  - Website: （オプション）プロジェクトのウェブサイト
  - Topics: `macos`, `audio-recorder`, `tauri`, `rust`, `screencapturekit` などを追加

#### Features

- **Settings** > **General** > **Features**
  - ✅ Wikis（オプション）
  - ✅ Issues
  - ✅ Discussions（オプション - コミュニティ用）
  - ⬜ Projects（必要に応じて）

#### セキュリティ

- **Settings** > **Security** > **Code security and analysis**
  - ✅ Dependency graph: 有効化
  - ✅ Dependabot alerts: 有効化
  - ✅ Dependabot security updates: 有効化

### 5. ブランチ保護の設定（オプション）

mainブランチを保護する場合：

1. **Settings** > **Branches**
2. **Add branch protection rule**
3. Branch name pattern: `main`
4. 以下を有効化：
   - ✅ Require a pull request before merging
   - ✅ Require status checks to pass before merging
     - Required checks: `test`, `build`
   - ✅ Require conversation resolution before merging
5. **Create** をクリック

### 6. About セクションの設定

1. リポジトリトップページの右側にある ⚙️（歯車アイコン）をクリック
2. 以下を入力：
   - **Description**: システムオーディオ録音アプリケーション
   - **Website**: （あれば）
   - **Topics**: `macos`, `audio-recorder`, `tauri`, `rust`, `screencapturekit`, `mp3-encoder`
3. **Save changes** をクリック

### 7. Discussions の有効化（オプション）

コミュニティとの対話を促進する場合：

1. **Settings** > **General** > **Features**
2. ✅ **Discussions** にチェック
3. **Set up discussions** をクリック
4. Welcome post を編集して **Start discussion** をクリック

### 8. GitHub Pages の設定（オプション）

ドキュメントサイトを公開する場合：

1. `docs/` ディレクトリを作成
2. ドキュメントを作成
3. **Settings** > **Pages**
4. **Source**: `Deploy from a branch`
5. **Branch**: `main` / `docs`
6. **Save** をクリック

## ✅ セットアップ完了チェックリスト

公開前に以下の項目を確認してください：

### 必須項目

- [ ] README.mdが完成している
- [ ] LICENSEファイルが存在する
- [ ] CONTRIBUTING.mdがある
- [ ] CODE_OF_CONDUCT.mdがある
- [ ] SECURITY.mdがある
- [ ] .gitignoreが適切に設定されている
- [ ] 機密情報（APIキー、トークンなど）がリポジトリに含まれていない
- [ ] ビルドが正常に完了する
- [ ] テストが通る

### 推奨項目

- [ ] GitHubラベルが設定されている
- [ ] Issueテンプレートが機能する
- [ ] PRテンプレートが機能する
- [ ] GitHub Actionsが動作する
- [ ] About セクションが設定されている
- [ ] Topicsが追加されている

### オプション項目

- [ ] ブランチ保護が設定されている
- [ ] Discussionsが有効化されている
- [ ] GitHub Pagesが設定されている
- [ ] プロジェクトボードが作成されている

## 📚 次のステップ

### 初回リリース

```bash
# タグを作成
git tag -a v0.1.0 -m "Release v0.1.0"

# タグをプッシュ
git push origin v0.1.0

# GitHub Actionsが自動的にビルドしてリリースを作成します
```

### プロモーション

- [ ] README.mdにバッジを追加
- [ ] SNSで共有
- [ ] Redditやフォーラムで紹介
- [ ] Product Huntに投稿
- [ ] Hacker Newsで共有

## 🔧 トラブルシューティング

### GitHub Actionsが失敗する

- Xcode Command Line Toolsがインストールされているか確認
- Rust toolchainが正しくインストールされているか確認
- 依存関係が最新か確認

### Issueテンプレートが表示されない

- `.github/ISSUE_TEMPLATE/` ディレクトリの配置が正しいか確認
- YAMLの文法エラーがないか確認
- リポジトリにプッシュされているか確認

### ラベルが設定できない

- GitHub CLIが正しくインストールされているか確認
- `gh auth login` でログインしているか確認
- リポジトリへの書き込み権限があるか確認

## 📞 サポート

質問がある場合は、以下の方法でお問い合わせください：

- GitHub Issues: バグや機能リクエスト
- GitHub Discussions: 一般的な質問や議論
- Email: GitHubプロフィールに記載

---

セットアップお疲れさまでした！🎉
