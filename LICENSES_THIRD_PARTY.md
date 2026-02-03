# 第三者ライセンス

このドキュメントは、Voice Recorderプロジェクトが使用している全ての依存ライブラリのライセンス情報を記載しています。

最終更新日: 2026年2月

---

## 📊 ライセンス概要

このプロジェクトは合計 **580以上のクレート**（直接・間接依存）を使用しています。

### ライセンス分布

| ライセンス | 数 | 種類 | 互換性 |
|-----------|-----|------|--------|
| Apache-2.0 OR MIT | 328 | パーミッシブ | ✅ 問題なし |
| MIT | 158 | パーミッシブ | ✅ 問題なし |
| Apache-2.0 OR MIT OR Zlib | 30 | パーミッシブ | ✅ 問題なし |
| Unicode-3.0 | 18 | 特殊（Unicode仕様） | ✅ 問題なし |
| MIT OR Unlicense | 7 | パーミッシブ | ✅ 問題なし |
| BSD-3-Clause | 6 | パーミッシブ | ✅ 問題なし |
| MPL-2.0 | 5 | 弱いコピーレフト | ⚠️ 注意 |
| Apache-2.0 | 5 | パーミッシブ | ✅ 問題なし |
| BSD-2-Clause | 3 | パーミッシブ | ✅ 問題なし |
| **LGPL-3.0** | **2** | **強いコピーレフト** | ⚠️ **要注意** |
| その他 | 18 | 混合 | ✅ 問題なし |

---

## ⚠️ 特別な注意が必要なライセンス

### 1. LGPL-3.0（GNU Lesser General Public License v3.0）

以下の2つのクレートがLGPL-3.0でライセンスされています：

#### mp3lame-encoder
- **バージョン**: 0.2.2
- **ライセンス**: LGPL-3.0
- **用途**: MP3エンコーディング
- **リポジトリ**: https://github.com/DoumanAsh/mp3lame-encoder
- **説明**: LAME MP3エンコーダーのRustバインディング

#### mp3lame-sys
- **バージョン**: 0.1.11
- **ライセンス**: LGPL-3.0
- **用途**: mp3lame-encoderの低レベルバインディング
- **リポジトリ**: https://github.com/DoumanAsh/mp3lame-sys
- **説明**: LAME MP3エンコーダーライブラリへのFFIバインディング

#### LGPLの影響範囲

**本プロジェクトでの対応**:
- これらのライブラリは**動的リンク**として使用
- 本アプリケーションのコードは CC BY-NC 4.0 のまま
- ユーザーは自由にLGPLライブラリを置き換え可能

**LGPLの主な要件**:
1. ライセンステキストの配布（✅ このドキュメントで対応）
2. 著作権表示（✅ このドキュメントで対応）
3. 改変した場合のソースコード公開（該当しない - 改変なし）
4. ユーザーによる置き換えの許可（✅ 動的リンクで対応）

**参考**:
- LGPL-3.0 全文: https://www.gnu.org/licenses/lgpl-3.0.html
- LAME公式サイト: https://lame.sourceforge.io/

---

### 2. MPL-2.0（Mozilla Public License 2.0）

以下の5つのクレートがMPL-2.0でライセンスされています：

#### MPL-2.0ライブラリ一覧

1. **cssparser** v0.29.6
   - 用途: CSS構文解析（Tauri内部で使用）
   - リポジトリ: https://github.com/servo/rust-cssparser

2. **cssparser-macros** v0.6.1
   - 用途: cssparserのマクロ
   - リポジトリ: https://github.com/servo/rust-cssparser

3. **dtoa-short** v0.3.5
   - 用途: 浮動小数点数のシリアライズ
   - リポジトリ: https://github.com/upsuper/dtoa-short

4. **option-ext** v0.2.0
   - 用途: Option型の拡張
   - リポジトリ: https://github.com/soc/option-ext.git

5. **selectors** v0.24.0
   - 用途: CSSセレクタマッチング（Tauri内部で使用）
   - リポジトリ: https://github.com/servo/servo

#### MPL-2.0の特徴

MPL-2.0は「弱いコピーレフト」ライセンスで、以下の特徴があります：

- **ファイルレベルのコピーレフト**: MPL-2.0でライセンスされたファイルを修正した場合のみ、その修正部分がMPL-2.0になる
- **他のファイルへの影響なし**: プロジェクトの他のファイルは異なるライセンスを使用可能
- **商用利用可能**: MPL-2.0は商用利用を許可
- **ライブラリ使用**: ライブラリとして使用する分には、呼び出し元のコードには影響なし

**本プロジェクトでの対応**:
- これらのライブラリは**未改変**で使用
- ライブラリとしてのみ使用（ソースコードの修正なし）
- プロジェクト全体のライセンス（CC BY-NC 4.0）には影響なし

**参考**:
- MPL-2.0 全文: https://www.mozilla.org/en-US/MPL/2.0/
- MPL-2.0 FAQ: https://www.mozilla.org/en-US/MPL/2.0/FAQ/

---

## ✅ パーミッシブライセンス

以下のライセンスは、制約が少なく、商用利用や改変が自由に可能です。本プロジェクトとの互換性に問題はありません。

### Apache-2.0 OR MIT

大多数のクレート（328個）がこのデュアルライセンスを使用しています。これは、Apache License 2.0とMITライセンスのどちらかを選択できることを意味します。

**主要なクレート**:
- tauri（Tauriフレームワーク）
- tokio（非同期ランタイム）
- serde（シリアライゼーション）
- chrono（日時処理）
- その他多数のRust標準ライブラリ

### MIT

158個のクレートがMITライセンスを使用しています。

**特徴**:
- 最もシンプルなパーミッシブライセンス
- 著作権表示とライセンステキストの配布が必要
- 商用利用、改変、配布が自由

### Apache-2.0

5個のクレートがApache License 2.0のみを使用しています。

**主要なクレート**:
- cpal（オーディオI/O）
- hound（WAVエンコーダー）

**特徴**:
- 特許保護条項を含む
- 著作権表示とライセンステキストの配布が必要
- 商用利用、改変、配布が自由

### BSD系ライセンス

**BSD-3-Clause** (6個), **BSD-2-Clause** (3個) のクレートがあります。

**特徴**:
- MITと類似のパーミッシブライセンス
- 著作権表示の要件
- 商用利用、改変、配布が自由

---

## 🌐 その他のライセンス

### Unicode-3.0

18個のクレートがUnicode License Agreement - Data Files and Software v3.0を使用しています。

**用途**: Unicode文字処理、国際化関連
**特徴**: Unicode標準の仕様に基づくライセンス、制約は少ない

### Unlicense / 0BSD

パブリックドメイン相当のライセンス。完全に自由に使用可能。

---

## 📋 完全なライセンスリスト

全ての依存ライブラリの詳細なライセンス情報を確認するには、以下のコマンドを実行してください：

```bash
cd src-tauri
cargo license --all-features
```

または、JSON形式で出力：

```bash
cd src-tauri
cargo license --all-features --json
```

---

## 🔍 ライセンス互換性の評価

### CC BY-NC 4.0との互換性

本プロジェクトは CC BY-NC 4.0（Creative Commons Attribution-NonCommercial 4.0）でライセンスされています。

#### ✅ 互換性あり

- **MIT, Apache-2.0, BSD系**: パーミッシブライセンスのため、問題なし
- **MPL-2.0**: ファイルレベルのコピーレフトのため、ライブラリ使用は問題なし
- **Unicode-3.0, ISC, 0BSD**: 制約が少なく、問題なし

#### ⚠️ 特別な考慮が必要

- **LGPL-3.0**: コピーレフトライセンス
  - **対応**: 動的リンクとして使用し、ライセンステキストを配布
  - **影響**: プロジェクト全体のライセンスには影響なし（適切に分離）
  - **法的解釈**: 動的リンクの場合、呼び出し元のコードはLGPLの影響を受けない

---

## 📄 ライセンステキストの入手方法

### オンラインリソース

- **MIT**: https://opensource.org/licenses/MIT
- **Apache-2.0**: https://www.apache.org/licenses/LICENSE-2.0
- **LGPL-3.0**: https://www.gnu.org/licenses/lgpl-3.0.html
- **MPL-2.0**: https://www.mozilla.org/en-US/MPL/2.0/
- **BSD-3-Clause**: https://opensource.org/licenses/BSD-3-Clause

### ローカルでの確認

各クレートのライセンステキストは、以下の場所に保存されています：

```bash
# Cargoのキャッシュディレクトリ
~/.cargo/registry/src/*/クレート名-バージョン/LICENSE*
```

---

## 🤝 謝辞

このプロジェクトは、多くのオープンソースプロジェクトの上に成り立っています。以下のプロジェクトとその貢献者の皆様に深く感謝いたします：

- **Tauri**: クロスプラットフォームデスクトップアプリケーションフレームワーク
- **Tokio**: Rust非同期ランタイム
- **LAME MP3 Encoder**: 高品質なMP3エンコーダー
- **Servo Project**: WebレンダリングエンジンおよびCSS関連ライブラリ
- その他、580以上の依存クレートの開発者・メンテナーの皆様

---

## 📞 お問い合わせ

ライセンスに関する質問や懸念事項がございましたら、以下の方法でお問い合わせください：

- **GitHub Issues**: https://github.com/makoto-developer/voice_recorder/issues
- **リポジトリ**: https://github.com/makoto-developer/voice_recorder

---

## 🔄 更新履歴

- **2026年2月**: 初版作成（バージョン 0.1.0）

---

**注意**: このドキュメントは、プロジェクトのビルド時点での依存関係を反映しています。将来のバージョンでは、依存関係が変更される可能性があります。最新の情報は、`cargo license`コマンドで確認してください。
