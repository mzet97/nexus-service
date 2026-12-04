use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

#[listener]
/// Handle example.
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
