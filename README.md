# maudliver

A sample implementation of a stateless, server-driven UI framework that brings a Phoenix LiveView-like developer experience to Rust + Maud.

Server-side Elm Architecture over HTTP. No WebSocket, stateless server, runs on Lambda/Fargate as-is.

> **Status**: Experimental sample implementation. Not planned for release as a library.  
> Fork and adapt it to your own project.

[Japanese / 日本語](README.ja.md)

## Concept

Page developers only write `Model`, `Event`, `update`, and `view`. HTTP endpoints and DOM updates are handled by the framework.

```
Event -> update(Model, Event) -> view(Model) -> HTML diff -> patches
```

Since `view()` is a pure function, the server generates Markup before and after the update, diffs them by ID-bearing elements, and returns only the minimal patches.

## Usage

### Define a page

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

### Register routes

```rust
let app = Router::new()
    .merge(page_routes::<CounterPage>())
    .route("/static/runtime.js", axum::routing::get(runtime_js));
```

`page_routes` automatically registers `GET` (initial HTML) and `POST` (event handling) on the same URL.

### Run

```sh
cargo run
# http://localhost:3000/counter
```

## How it works

### 1 URL = 1 Page

```
GET  /counter  -> init() -> view() -> full HTML
POST /counter  -> update(model, event) -> view() -> JSON patches
```

### Server-side diffing

Leveraging the purity of `view()`, the server computes diffs:

```
1. Receive model + event via POST
2. view(model)          -> old Markup
3. update(model, event) -> new_model
4. view(new_model)      -> new Markup
5. diff(old, new)       -> patches for changed ID-bearing elements only
```

Example response (counter after +1):

```json
{
  "patches": [
    { "id": "count", "html": "<p id=\"count\">count: 6</p>" }
  ],
  "model": { "count": 6 }
}
```

`#buttons` is unchanged, so it's not sent.

### Diff granularity

ID-bearing elements are diff boundaries. Developers control update granularity by placing IDs.

- Elements with ID -> diffed individually
- Elements without ID -> replaced along with nearest ID-bearing ancestor
- No IDs at all -> entire `#maudliver-root` is replaced (fallback)

### Type-safe events

Event enum values can be used directly in `data-event` attributes. Non-existent variants cause compile errors.

```rust
button data-event=(Event::Increment) { "+1" }  // type-safe
button data-event="Typo" { "+1" }               // string, no compile-time check
```

### Model

Model is UI state held in browser memory. It resets to `init()` on page reload.

OK to put in Model: search filters, pagination, modal state, form input

Not OK: permissions, prices, approval status, security-sensitive values

Business truth must always be verified server-side.

## Project structure

```
maudliver/
  src/
    main.rs                    # axum server, routing
    framework/
      mod.rs                   # Page trait, impl_event_display! macro
      handler.rs               # GET/POST handler generation (page_routes)
      diff.rs                  # Markup diff algorithm
      request.rs               # Request type
      response.rs              # Response type (patches + model)
    pages/
      counter.rs               # Counter page sample
  static/
    runtime.js                 # Client-side runtime
```

## Tech stack

- Rust / axum / Maud / serde / scraper
- Vanilla JavaScript (runtime)
- Lambda/Fargate compatible (stateless server)

## vs HTMX

HTMX is URL-centric. Developers design endpoints, pick DOM swap targets, and manage state manually.

maudliver is Event-centric. Write `update(Model, Event) -> view(Model)` and the framework handles URLs and DOM updates.

## vs Phoenix LiveView

LiveView holds page state in a server process and communicates over WebSocket.

maudliver is stateless. Model lives in the browser, communication is over HTTP. Fits stateless runtimes like Lambda/Fargate.
