//! A fake of the host's HTTP: it answers with replies given in order and keeps every request.

use std::cell::RefCell;
use std::collections::VecDeque;

use serde_json::Value;

use crate::http::{HttpReply, HttpRequest, HttpSend};
use crate::world::ActionError;

/// Answers each request with the next reply. With no reply left, the service is offline.
#[derive(Debug, Default)]
pub struct FakeHttp {
    replies: RefCell<VecDeque<HttpReply>>,
    sent: RefCell<Vec<HttpRequest>>,
}

impl FakeHttp {
    /// A fake that answers with `replies`, in order.
    ///
    /// # Parameters
    ///
    /// - `replies`: each reply as `(status, body)`. A JSON string is the raw text of the body
    ///   (such as a file's content); any other value is a JSON body.
    ///
    /// # Returns
    ///
    /// The fake.
    pub fn new(replies: Vec<(u16, Value)>) -> Self {
        Self {
            replies: RefCell::new(
                replies
                    .into_iter()
                    .map(|(status, body)| match body {
                        Value::String(text) => HttpReply {
                            status,
                            body: serde_json::from_str(&text).unwrap_or(Value::Null),
                            text,
                        },
                        Value::Null => HttpReply {
                            status,
                            body: Value::Null,
                            text: String::new(),
                        },
                        body => HttpReply {
                            status,
                            text: body.to_string(),
                            body,
                        },
                    })
                    .collect(),
            ),
            sent: RefCell::default(),
        }
    }

    /// The requests sent so far, in order.
    ///
    /// # Returns
    ///
    /// A copy of the requests.
    pub fn sent(&self) -> Vec<HttpRequest> {
        self.sent.borrow().clone()
    }
}

impl HttpSend for FakeHttp {
    fn send(&self, request: &HttpRequest) -> Result<HttpReply, ActionError> {
        self.sent.borrow_mut().push(request.clone());
        self.replies
            .borrow_mut()
            .pop_front()
            .ok_or(ActionError::Offline)
    }
}
