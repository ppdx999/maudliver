pub mod diff;
pub mod handler;
pub mod request;
pub mod response;

use maud::Markup;
use serde::{de::DeserializeOwned, Serialize};

pub enum Update<M> {
    Render(M),
    Redirect(String),
}

pub trait Page {
    type Model: Serialize + DeserializeOwned;
    type Event: Serialize + DeserializeOwned + std::fmt::Display;

    fn path() -> &'static str;
    fn init() -> Self::Model;
    fn update(model: Self::Model, event: Self::Event, params: serde_json::Value) -> Update<Self::Model>;
    fn view(model: &Self::Model) -> Markup;
}

/// Implements `Display` for an Event enum using its serde serialization.
/// This allows using event variants directly in Maud templates:
/// ```ignore
/// button data-event=(Event::Increment) { "+1" }
/// ```
#[macro_export]
macro_rules! impl_event_display {
    ($t:ty) => {
        impl std::fmt::Display for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let v = serde_json::to_value(self).unwrap();
                f.write_str(v.as_str().unwrap())
            }
        }
    };
}
