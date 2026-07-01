use maud::{Markup, html};
use serde::{Deserialize, Serialize};

use crate::framework::Page;

pub struct CounterPage;

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub count: i32,
}

#[derive(Deserialize)]
pub enum Event {
    Increment,
    Decrement,
}

impl Page for CounterPage {
    type Model = Model;
    type Event = Event;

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
            div id="app" {
                p { "count: " (model.count) }
                button data-event="Increment" { "+1" }
                " "
                button data-event="Decrement" { "-1" }
            }
        }
    }

    fn target() -> &'static str {
        "#app"
    }
}
