# maudliver

Rust + Maud で Phoenix LiveView 風の開発体験を実現する、ステートレス・サーバー駆動UIフレームワークのサンプル実装。

HTTPベースで Elm Architecture をサーバー側 Rust に寄せたもの。WebSocket不要、サーバーはステートレス、Lambda/Fargate でそのまま動く。

> **Status**: 実験的なサンプル実装です。ライブラリとしての公開は予定していません。  
> フォークして自分のプロジェクトに合わせて改変する使い方を想定しています。

[English](README.md)

## コンセプト

画面開発者は `Model`, `Event`, `update`, `view` を書くだけ。HTTPエンドポイントやDOM更新はフレームワークが処理する。

```
Event -> update(Model, Event) -> view(Model) -> HTML diff -> patches
```

`view()` は純粋関数なので、サーバー側で更新前後のMarkupを生成し、ID付き要素単位で差分を取って最小のパッチだけ返す。

## 使い方

### ページを定義する

```rust
use maud::{Markup, html};
use serde::{Deserialize, Serialize};

use crate::framework::Page;

pub struct CounterPage;

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub count: i32,
}

#[derive(Serialize, Deserialize)]
pub enum Event {
    Increment,
    Decrement,
}

crate::impl_event_display!(Event);

impl Page for CounterPage {
    type Model = Model;
    type Event = Event;

    fn path() -> &'static str {
        "/counter"
    }

    fn init() -> Model {
        Model { count: 0 }
    }

    fn update(mut model: Model, event: Event) -> Model {
        match event {
            Event::Increment => model.count += 1,
            Event::Decrement => model.count -= 1,
        }
        model
    }

    fn view(model: &Model) -> Markup {
        html! {
            div id="maudliver-root" {
                p id="count" { "count: " (model.count) }
                div id="buttons" {
                    button data-event=(Event::Increment) { "+1" }
                    " "
                    button data-event=(Event::Decrement) { "-1" }
                }
            }
        }
    }
}
```

### ルーティングに登録する

```rust
let app = Router::new()
    .merge(page_routes::<CounterPage>())
    .route("/static/runtime.js", axum::routing::get(runtime_js));
```

`page_routes` が同じURLに対して `GET`(初期HTML) と `POST`(イベント処理) を自動で登録する。

### 起動

```sh
cargo run
# http://localhost:3000/counter
```

## 仕組み

### 1 URL = 1 Page

```
GET  /counter  -> init() -> view() -> フルHTML
POST /counter  -> update(model, event) -> view() -> JSON patches
```

### サーバー側差分更新

`view()` が純粋関数であることを利用して、サーバー側で差分を計算する。

```
1. POST で model + event を受け取る
2. view(model)         -> 更新前の Markup
3. update(model, event) -> new_model
4. view(new_model)      -> 更新後の Markup
5. diff(old, new)       -> 変わったID付き要素だけ patches に
```

レスポンス例（カウンターで +1 したとき）:

```json
{
  "patches": [
    { "id": "count", "html": "<p id=\"count\">count: 6</p>" }
  ],
  "model": { "count": 6 }
}
```

`#buttons` は変わらないので送らない。

### diffの粒度

ID付き要素が差分の境界になる。開発者がIDを振ることで更新粒度をコントロールする。

- IDがある要素 -> 個別にdiff対象
- IDがない要素 -> 親のID付き要素ごと差し替え
- IDを振らなければ `#maudliver-root` 丸ごと差し替え（フォールバック）

### 型安全なイベント

`data-event` 属性に Event enum の値を直接書ける。存在しないバリアントはコンパイルエラーになる。

```rust
button data-event=(Event::Increment) { "+1" }  // 型安全
button data-event="Typo" { "+1" }               // これは文字列なので危険
```

### Modelの扱い

Modelはブラウザ側のメモリに保持されるUI状態。ページリロードで `init()` にリセットされる。

Modelに入れてよいもの: 検索条件、ページング位置、モーダル状態、フォーム入力

Modelに入れてはいけないもの: 権限、価格、承認状態、セキュリティ判断に使う値

業務的な真実は必ずサーバー側で検証する。

## プロジェクト構成

```
maudliver/
  src/
    main.rs                    # axumサーバー、ルーティング
    framework/
      mod.rs                   # Page trait、impl_event_display! マクロ
      handler.rs               # GET/POST ハンドラ生成 (page_routes)
      diff.rs                  # Markup差分アルゴリズム
      request.rs               # リクエスト型
      response.rs              # レスポンス型 (patches + model)
    pages/
      counter.rs               # カウンターページのサンプル実装
  static/
    runtime.js                 # クライアント側ランタイム
```

## 技術スタック

- Rust / axum / Maud / serde / scraper
- Vanilla JavaScript (ランタイム)
- Lambda/Fargate 対応可（サーバーはステートレス）

## HTMX との違い

HTMXはURL中心。開発者がエンドポイント設計、DOM差し替え対象、状態管理を毎回考える必要がある。

maudliverはEvent中心。`update(Model, Event) -> view(Model)` を書けば、URLもDOM更新もフレームワークが処理する。

## Phoenix LiveView との違い

LiveViewはサーバープロセスが画面状態を保持し、WebSocketで通信する。

maudliverはステートレス。Modelはブラウザ側に持ち、HTTPで通信する。Lambda/Fargateなどステートレスな実行環境と相性がよい。
