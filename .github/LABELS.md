# GitHubラベル設定ガイド

このドキュメントでは、リポジトリで使用するラベルの設定方法を説明します。

## ラベル一覧

以下のラベルをGitHubリポジトリに設定してください：

| ラベル名 | 色コード | 説明 |
|---------|---------|------|
| bug | `#d73a4a` | 予期しない問題または意図しない行動を示します |
| documentation | `#0075ca` | ドキュメンテーションに改善や追加が必要であることを示します |
| duplicate | `#cfd3d7` | 似た issue、pull request、ディスカッションを示します |
| enhancement | `#a2eeef` | 新しい機能のリクエスト |
| feature request | `#bfdadc` | ユーザーからの機能要望 |
| feedback | `#1845cf` | アプリに対して、評価や改善点・感想など。現状と理想のギャップを埋めるための建設的な対話をすること。 |
| good first issue | `#7057ff` | 初回のコントリビューターに適したissueを示します |
| help wanted | `#008672` | メンテナーが Issue もしくはプルリクエストに助けを求めていることを示します |
| improvement | `#0e8a16` | コードの改善・リファクタリング・パフォーマンス向上など |
| invalid | `#e4e669` | issue、pull request、ディスカッションが関係なくなっていることを示します |
| question | `#d876e3` | issue、pull request、ディスカッションにさらに情報が必要であることを示します |
| refactoring | `#fbca04` | コードのリファクタリング |
| showcase | `#cc317c` | アプリの公開報告や活用事例 |
| wontfix | `#ffffff` | issue、pull request、ディスカッションに対する作業が続けられないことを示します |
| 公開報告 | `#ff69b4` | プロジェクトでの活用報告 |

## 設定方法

### 方法1: GitHub Web UIで設定

1. GitHubリポジトリページを開く
2. **Issues** タブをクリック
3. **Labels** をクリック
4. 各ラベルについて：
   - 既存のラベルを編集する場合: 編集ボタンをクリック
   - 新しいラベルを作成する場合: **New label** をクリック
   - ラベル名、説明、色コードを入力
   - **Create label** または **Save changes** をクリック

### 方法2: GitHub CLIで設定

GitHub CLIをインストール後、以下のコマンドを実行してください：

```bash
# リポジトリのディレクトリに移動
cd voice_recorder

# 各ラベルを作成（既存のラベルは上書きされます）
gh label create "bug" --color "d73a4a" --description "予期しない問題または意図しない行動を示します" --force
gh label create "documentation" --color "0075ca" --description "ドキュメンテーションに改善や追加が必要であることを示します" --force
gh label create "duplicate" --color "cfd3d7" --description "似た issue、pull request、ディスカッションを示します" --force
gh label create "enhancement" --color "a2eeef" --description "新しい機能のリクエスト" --force
gh label create "feature request" --color "bfdadc" --description "ユーザーからの機能要望" --force
gh label create "feedback" --color "1845cf" --description "アプリに対して、評価や改善点・感想など。現状と理想のギャップを埋めるための建設的な対話をすること。" --force
gh label create "good first issue" --color "7057ff" --description "初回のコントリビューターに適したissueを示します" --force
gh label create "help wanted" --color "008672" --description "メンテナーが Issue もしくはプルリクエストに助けを求めていることを示します" --force
gh label create "improvement" --color "0e8a16" --description "コードの改善・リファクタリング・パフォーマンス向上など" --force
gh label create "invalid" --color "e4e669" --description "issue、pull request、ディスカッションが関係なくなっていることを示します" --force
gh label create "question" --color "d876e3" --description "issue、pull request、ディスカッションにさらに情報が必要であることを示します" --force
gh label create "refactoring" --color "fbca04" --description "コードのリファクタリング" --force
gh label create "showcase" --color "cc317c" --description "アプリの公開報告や活用事例" --force
gh label create "wontfix" --color "ffffff" --description "issue、pull request、ディスカッションに対する作業が続けられないことを示します" --force
gh label create "公開報告" --color "ff69b4" --description "プロジェクトでの活用報告" --force
```

### 方法3: スクリプトで一括設定

以下のスクリプトをコピーして実行することで、全てのラベルを一括設定できます：

```bash
#!/bin/bash

# GitHubリポジトリのラベルを設定するスクリプト
# 前提: GitHub CLI (gh) がインストールされていること

REPO="makoto-developer/voice_recorder"

# ラベルの配列（名前,色,説明）
labels=(
  "bug,d73a4a,予期しない問題または意図しない行動を示します"
  "documentation,0075ca,ドキュメンテーションに改善や追加が必要であることを示します"
  "duplicate,cfd3d7,似た issue、pull request、ディスカッションを示します"
  "enhancement,a2eeef,新しい機能のリクエスト"
  "feature request,bfdadc,ユーザーからの機能要望"
  "feedback,1845cf,アプリに対して、評価や改善点・感想など。現状と理想のギャップを埋めるための建設的な対話をすること。"
  "good first issue,7057ff,初回のコントリビューターに適したissueを示します"
  "help wanted,008672,メンテナーが Issue もしくはプルリクエストに助けを求めていることを示します"
  "improvement,0e8a16,コードの改善・リファクタリング・パフォーマンス向上など"
  "invalid,e4e669,issue、pull request、ディスカッションが関係なくなっていることを示します"
  "question,d876e3,issue、pull request、ディスカッションにさらに情報が必要であることを示します"
  "refactoring,fbca04,コードのリファクタリング"
  "showcase,cc317c,アプリの公開報告や活用事例"
  "wontfix,ffffff,issue、pull request、ディスカッションに対する作業が続けられないことを示します"
  "公開報告,ff69b4,プロジェクトでの活用報告"
)

echo "ラベルを設定中..."

for label_data in "${labels[@]}"; do
  IFS=',' read -r name color description <<< "$label_data"
  echo "Setting label: $name"
  gh label create "$name" \
    --repo "$REPO" \
    --color "$color" \
    --description "$description" \
    --force
done

echo "ラベルの設定が完了しました！"
```

このスクリプトを `setup_labels.sh` として保存し、以下のコマンドで実行してください：

```bash
chmod +x setup_labels.sh
./setup_labels.sh
```

## デフォルトラベルの削除

GitHubがデフォルトで作成するラベル（例: `good first issue`以外の英語ラベル）を削除したい場合：

```bash
# 不要なデフォルトラベルを削除
gh label delete "good first issue" --repo makoto-developer/voice_recorder --yes
gh label delete "help wanted" --repo makoto-developer/voice_recorder --yes
# ...（その他のデフォルトラベル）
```

## 参考

- [GitHub Docs - Managing labels](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/managing-labels)
- [GitHub CLI - gh label](https://cli.github.com/manual/gh_label)
