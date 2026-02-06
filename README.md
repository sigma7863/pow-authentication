# 🔐 PoW Authentication System

**Rust + WebAssemblyで実装された高性能Proof of Work認証システム**

---

## 📋 概要

このプロジェクトは、計算資源を消費することで認証を行うProof of Work (PoW) システムです。Rustでコアロジックを実装し、WebAssemblyにコンパイルすることでブラウザでネイティブに近い速度で動作します。

---

## ✨ 特徴

- 🚀 **高性能**: Rust + WebAssemblyで高速なPoW計算を実現
- 🔒 **安全**: SHA-256ハッシュベースの確実なPoWアルゴリズム
- ⚡ **リアルタイム**: リアルタイム進捗表示と統計情報
- 🎨 **モダンUI**: ダークテーマの美しいWebインターフェース
- ⚙️ **調整可能**: 難易度を動的に変更可能
- 🕐 **タイムスタンプ検証**: チャレンジの有効期限を設定

---

## 🏗️ アーキテクチャ

### PoWの仕組み

1. **チャレンジ生成**: サーバーがタイムスタンプ、難易度、ランダム文字列を含むチャレンジを生成
2. **PoW計算**: クライアントがnonceを試し、条件を満たすハッシュを探索
3. **検証**: サーバーが提出されたソリューションを検証

### 検証条件

```
hash(timestamp:difficulty:random:nonce).startsWith('0' * difficulty)
```

---

## 🛠️ セットアップ

### 前提条件

- **Rust** (最新版)
- **wasm-pack** 
- **Node.js** (開発サーバー用)

### インストール手順

```bash
# 1. wasm-packをインストール
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# 2. Rustコードをビルド
wasm-pack build --target web --out-dir pkg

# 3. 開発サーバーを起動
npm run dev
```

---

## 🚀 実行方法

```bash
# 開発サーバー起動
npm run dev

# ブラウザでアクセス
http://localhost:8080
```

---

## 📖 使用方法

### 1. チャレンジ生成

```javascript
const authenticator = new PoWAuthenticator();
const challenge = authenticator.generate_challenge(3); // 難易度3
```

### 2. PoW計算

```javascript
const solution = authenticator.solve_challenge(1000000); // 最大100万回試行
```

### 3. 検証

```javascript
const isValid = authenticator.verify_solution(solution);
```

---

## 📊 APIリファレンス

### PoWAuthenticatorクラス

#### コンストラクタ
```javascript
new PoWAuthenticator()
```

#### メソッド

| メソッド | 説明 | 引数 | 戻り値 |
|--------|------|------|--------|
| `generate_challenge()` | チャレンジ生成 | `difficulty: number` | `Challenge` |
| `solve_challenge()` | PoW計算 | `maxIterations: number` | `Solution` |
| `verify_solution()` | ソリューション検証 | `solution: Solution` | `boolean` |

### データ構造

#### Challenge
```typescript
interface Challenge {
  timestamp: number;      // タイムスタンプ
  difficulty: number;     // 難易度（先頭のゼロの数）
  random_string: string;   // ランダム文字列
}
```

#### Solution
```typescript
interface Solution {
  challenge: Challenge;   // 元のチャレンジ
  nonce: number;        // 見つかったnonce
}
```

---

## ⚡ パフォーマンス

| 難易度 | 目安時間 | 計算量 |
|--------|----------|----------|
| 3 | ~0.1-1秒 | 約1,000-10,000 |
| 4 | ~1-10秒 | 約10,000-100,000 |
| 5 | ~10-100秒 | 約100,000-1,000,000 |

※ブラウザとPCの性能によって変動します

---

## 🔒 セキュリティ考慮事項

- ✅ チャレンジには5分の有効期限を設定
- ✅ 難易度はサーバー側で適切に設定
- ✅ ランダム文字列で予測不可能性を確保
- ✅ DoS攻撃対策のため最大試行回数を制限
- ✅ SHA-256で衝突耐性を確保

---

## 📁 プロジェクト構成

```
pow-authentication/
├── src/
│   └── lib.rs              # Rust + WebAssembly実装
├── pkg/                    # WASMビルド出力
│   ├── pow_authentication.js
│   ├── pow_authentication_bg.wasm
│   └── *.d.ts
├── index.html              # Webデモページ
├── Cargo.toml             # Rustプロジェクト設定
├── package.json            # Node.jsプロジェクト設定
├── tsconfig.json          # TypeScript設定
└── README.md              # このファイル
```

---

## 🎯 デモ機能

- 📊 **リアルタイム統計**: ハッシュ速度、経過時間、予想残り時間
- 🎨 **美しいUI**: ダークテーマ、アニメーション効果
- 📈 **プログレスバー**: 視覚的な進捗表示
- 🔍 **詳細ログ**: 完全な操作ログ
- ⚙️ **設定可能**: 難易度、最大試行回数の調整

---

## 🤝 貢献

1. リポジトリをフォーク
2. 機能ブランチを作成 (`git checkout -b feature/amazing-feature`)
3. 変更をコミット (`git commit -m 'Add amazing feature'`)
4. ブランチにプッシュ (`git push origin feature/amazing-feature`)
5. プルリクエストを作成

---

## 📄 ライセンス

このプロジェクトはMITライセンスの下で公開されています。

---

## 🔗 関連リンク

- [Rust](https://www.rust-lang.org/)
- [WebAssembly](https://webassembly.org/)
- [wasm-pack](https://github.com/rustwasm/wasm-pack)
- [Proof of Work](https://en.wikipedia.org/wiki/Proof-of-work_system)

---

**Made with ❤️ using Rust + WebAssembly**
