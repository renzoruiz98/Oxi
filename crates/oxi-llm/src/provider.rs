use std::pin::Pin;

use futures_core::Stream;

use crate::error::Result;
use crate::event::Event;
use crate::request::ChatRequest;

/// Stream of normalized events for one assistant turn. Boxed so providers can
/// be chosen at runtime (`--provider`) behind `dyn Provider`.
pub type EventStream = Pin<Box<dyn Stream<Item = Result<Event>> + Send>>;

pub trait Provider: Send + Sync {
    /// Starts a response and returns its events as they arrive.
    ///
    /// The request is taken by value so the stream owns everything it needs
    /// and doesn't borrow the provider. Failures, including the ones before
    /// the first byte such as a bad API key, are delivered as an `Err` item
    /// and end the stream, so callers handle errors in a single place.
    fn stream(&self, request: ChatRequest) -> EventStream;
}

#[cfg(test)]
mod tests {
    use futures_util::StreamExt;
    use futures_util::stream;

    use super::*;
    use crate::error::Error;
    use crate::event::StopReason;
    use crate::message::Message;
    use crate::usage::Usage;

    // Replays a fixed script of results, standing in for a real provider
    struct Scripted(Vec<Result<Event>>);

    impl Provider for Scripted {
        fn stream(&self, _request: ChatRequest) -> EventStream {
            let items: Vec<_> = self
                .0
                .iter()
                .map(|item| match item {
                    Ok(event) => Ok(event.clone()),
                    Err(_) => Err(Error::Request("connection reset".into())),
                })
                .collect();
            Box::pin(stream::iter(items))
        }
    }

    fn request() -> ChatRequest {
        ChatRequest {
            model: "test".into(),
            system: None,
            messages: vec![Message::user("hi")],
            tools: vec![],
            max_tokens: 16,
        }
    }

    #[tokio::test]
    async fn provider_is_usable_as_a_trait_object() {
        let provider: Box<dyn Provider> = Box::new(Scripted(vec![
            Ok(Event::TextDelta { text: "hi".into() }),
            Ok(Event::Done {
                stop_reason: StopReason::EndTurn,
                usage: Usage::default(),
            }),
        ]));

        let events: Vec<_> = provider.stream(request()).collect().await;
        assert_eq!(events.len(), 2);
        assert!(matches!(
            events.last(),
            Some(Ok(Event::Done {
                stop_reason: StopReason::EndTurn,
                ..
            }))
        ));
    }

    #[tokio::test]
    async fn errors_arrive_as_stream_items() {
        let provider = Scripted(vec![Err(Error::Request(String::new()))]);
        let mut events = provider.stream(request());
        assert!(matches!(events.next().await, Some(Err(Error::Request(_)))));
        assert!(events.next().await.is_none());
    }
}
