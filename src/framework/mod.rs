pub mod handler;
pub mod request;
pub mod response;

use maud::Markup;
use serde::{de::DeserializeOwned, Serialize};

pub trait Page {
    type Model: Serialize + DeserializeOwned;
    type Event: DeserializeOwned;

    fn init() -> Self::Model;
    fn update(model: Self::Model, event: Self::Event) -> Self::Model;
    fn view(model: &Self::Model) -> Markup;
    fn target() -> &'static str;
}
