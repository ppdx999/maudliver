use maud::{Markup, html};
use serde::{Deserialize, Serialize};

use crate::framework::{Page, Update};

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

    fn update(mut model: Model, event: Event, _params: serde_json::Value) -> Update<Model> {
        match event {
            Event::Increment => model.count += 1,
            Event::Decrement => model.count -= 1,
        }
        Update::Render(model)
    }

    fn view(model: &Model) -> Markup {
        html! {
            div id="maudliver-root" {
                nav id="nav" { a href="/todo" { "TODO" } }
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
