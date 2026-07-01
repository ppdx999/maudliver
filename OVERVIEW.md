# プロジェクト概要

Rust + Lambda + Maudで、Phoenix LiveView風の開発体験を持つ「ステートレス・サーバー駆動UI」フレームワークを作る。

目的は、HTMXのようにHTTPでHTML fragmentを返すシンプルさを保ちながら、LiveViewのように `Model -> update(Event) -> view(Model)` という書き味で画面を構築できるようにすること。

## コンセプト

ブラウザ側にUI状態を保持し、イベント発生時に `Event + Model + Form Params` をサーバーへ送信する。

サーバー側ではRustで、

```rust
fn update(model: Model, event: Event) -> Model;
fn view(model: &Model) -> Markup;
```

のように処理し、更新後のHTML fragmentと新しいModelを返す。

ブラウザは返ってきたHTMLを指定箇所に反映し、新しいModelをLocalStorageなどに保存する。

## 基本アーキテクチャ

```text
Browser
  - LocalStorageにModelを保持
  - Form / Click / Changeイベントを拾う
  - Event + Model + Form ParamsをHTTPで送信

Lambda / Rust
  - Eventを受け取る
  - Modelを復元
  - update(model, event)を実行
  - view(model)でMaud HTMLを生成
  - HTML fragment + Model patchを返す

Browser
  - HTML fragmentをDOMに反映
  - Modelを更新してLocalStorageに保存
```

## 目指す開発体験

画面開発者は、基本的に以下だけを書けばよい。

```rust
#[derive(Serialize, Deserialize)]
struct Model {
    count: i32,
}

#[derive(Serialize, Deserialize)]
enum Event {
    Increment,
    Decrement,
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
        div id="app" {
            p { "count: " (model.count) }

            button data-event="Increment" { "+1" }
            button data-event="Decrement" { "-1" }
        }
    }
}
```

HTTPエンドポイントやDOM差し替え処理は、できるだけフレームワーク側に寄せる。

## HTMXとの差分

HTMXは便利だが、開発者が以下を毎回設計する必要がある。

* どのURLに投げるか
* どのDOMを差し替えるか
* どのHTML fragmentを返すか
* UI状態をどこに持つか
* イベントと状態更新をどう整理するか

このプロジェクトでは、URL中心ではなく、`Event` 中心で画面を作る。

```text
HTMX:
  HTML属性 -> HTTP endpoint -> HTML fragment

このプロジェクト:
  Event -> update(Model, Event) -> view(Model)
```

## Phoenix LiveViewとの差分

LiveViewはサーバー側プロセスが画面状態を保持する。

このプロジェクトでは、LambdaやFargateでも動かしやすいように、サーバー側に画面状態を常駐させない。

```text
LiveView:
  Model is on Server Process
  WebSocket
  Diff DOM

This Project:
  Model is on Browser
  HTTP
  HTML fragment replace
```

## Modelの扱い

ブラウザ側のModelは、あくまでUI状態として扱う。

LocalStorageに置いてよいもの:

* 検索条件
* 開いているタブ
* ページング位置
* モーダル状態
* 入力途中のフォーム状態
* 一覧の表示設定

置いてはいけないもの:

* 権限
* 本人性
* 価格
* 承認状態
* 業務上の正しいデータ
* セキュリティ判断に使う値

業務的な真実は必ずDBやサーバー側で確認する。

## サーバー側処理の考え方

サーバーは `client_model` を信用しない。

基本方針:

```text
1. Eventを受け取る
2. Form Paramsを検証する
3. 必要に応じてDBから業務状態を取得する
4. client_modelはUIヒントとして使う
5. update()を実行する
6. view()でHTMLを生成する
7. HTML + new_modelを返す
```

## レスポンス形式案

最初はシンプルにJSONで返す。

```json
{
  "target": "#app",
  "html": "<div id=\"app\">...</div>",
  "model": {
    "count": 1
  }
}
```

ブラウザ側ランタイムは、

```text
targetのDOMをhtmlで置換
modelをLocalStorageに保存
```

する。

将来的には `model_patch` や複数target更新にも対応できる。

```json
{
  "patches": [
    {
      "target": "#counter",
      "html": "<div id=\"counter\">1</div>"
    },
    {
      "target": "#toast",
      "html": "<div>保存しました</div>"
    }
  ],
  "model_patch": {
    "count": 1
  }
}
```

## クライアント側ランタイム

最小のJavaScriptランタイムを用意する。

責務:

* `data-event` 属性を持つ要素のイベントを拾う
* form submitを拾う
* LocalStorageからModelを読む
* Event名、Form Params、Modelをサーバーへ送る
* レスポンスHTMLをDOMに反映する
* 新しいModelをLocalStorageに保存する

例:

```html
<button data-event="Increment">+1</button>

<form data-event="SaveUser">
  <input name="name">
  <button type="submit">保存</button>
</form>
```

## Rust側の構成案

```text
src/
  main.rs
  framework/
    mod.rs
    request.rs
    response.rs
    runtime.rs
  pages/
    counter.rs
    users.rs
```

画面単位で `Model / Event / update / view` を定義する。

```rust
pub trait Page {
    type Model;
    type Event;

    fn init() -> Self::Model;
    fn update(model: Self::Model, event: Self::Event) -> Self::Model;
    fn view(model: &Self::Model) -> Markup;
}
```

## 最初に作るMVP

最初のMVPでは以下だけ作る。

* カウンター画面
* `data-event` click対応
* form submit対応
* LocalStorageへのModel保存
* Rust側で `update()` と `view()` を実行
* JSONレスポンスでHTMLとModelを返す
* DOMは `outerHTML` で置換

MVPではやらないこと:

* DOM差分計算
* WebSocket
* 複数タブ同期
* 複雑なModel patch
* 認証認可
* CSRF対策
* SSR初期表示の高度化

## 技術スタック案

* Rust
* axum または lambda_http
* Maud
* serde
* serde_json
* tower
* AWS Lambda
* API Gateway or Lambda Function URL
* Vanilla JavaScript runtime
* LocalStorage

ローカル開発ではまずaxumで動かし、あとからLambdaへ載せるのがよい。

## 設計上の注意

この方式は、サーバーサイドLiveViewそのものではない。

正確には、HTTPベースでElm Architectureをサーバー側Rustに寄せたもの。

強み:

* Lambdaと相性がよい
* サーバーはステートレス
* React/VueなしでリッチUIを作れる
* RustでModel/Event/Viewを一元管理できる
* HTML生成をMaudに寄せられる
* 社内システムに向いている

弱み:

* LocalStorage上のModelを信用できない
* XSS対策が重要
* リクエストごとにModelを送るため、巨大Modelには向かない
* フォーカス維持や入力途中のDOM更新は工夫が必要
* LiveViewほど高度な差分更新は最初から目指さない方がよい

## 方向性

まずは「LiveViewを完全再現する」のではなく、

```text
RustでEventを書く
RustでModelを更新する
RustでMaud HTMLを書く
ブラウザは薄いランタイムとして動く
HTTPでHTML fragmentを返す
```

という開発体験を成立させる。

その後、必要に応じて以下を足す。

* model_patch
* 複数target更新
* form validation helper
* component化
* routing
* CSRF対応
* morphdomによるDOM更新
* optimistic update
* server-side sessionとの連携
