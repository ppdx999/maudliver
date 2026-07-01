use maud::{Markup, html};
use serde::{Deserialize, Serialize};

use crate::framework::{Page, Update};

pub struct TodoPage;

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub items: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub enum Event {
    Add,
    Remove,
}

crate::impl_event_display!(Event);

impl Page for TodoPage {
    type Model = Model;
    type Event = Event;

    fn path() -> &'static str {
        "/todo"
    }

    fn init() -> Model {
        Model { items: vec![] }
    }

    fn update(mut model: Model, event: Event, params: serde_json::Value) -> Update<Model> {
        match event {
            Event::Add => {
                if let Some(text) = params.get("text").and_then(|v| v.as_str()) {
                    let text = text.trim();
                    if !text.is_empty() {
                        model.items.push(text.to_string());
                    }
                }
                // PRG: form submit後はリダイレクトで再描画
                Update::Redirect("/todo".to_string())
            }
            Event::Remove => {
                if let Some(index) = params.get("index").and_then(|v| v.as_str()) {
                    if let Ok(i) = index.parse::<usize>() {
                        if i < model.items.len() {
                            model.items.remove(i);
                        }
                    }
                }
                // ボタンクリックはその場で差分更新
                Update::Render(model)
            }
        }
    }

    fn view(model: &Model) -> Markup {
        html! {
            div id="maudliver-root" {
                nav id="nav" { a href="/counter" { "Counter" } }
                h1 id="title" { "TODO" }
                form data-event=(Event::Add) {
                    input type="text" name="text" placeholder="What needs to be done?";
                    " "
                    button type="submit" { "Add" }
                }
                ul id="items" {
                    @for (i, item) in model.items.iter().enumerate() {
                        li {
                            (item)
                            " "
                            button data-event=(Event::Remove) data-param-index=(i) { "x" }
                        }
                    }
                }
                p id="status" { (model.items.len()) " item(s)" }
            }
        }
    }
}
