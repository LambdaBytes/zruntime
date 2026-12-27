//! What the MPMC channel of [`crate::sync`] is made of that takes no part in how threads share it.

mod error;
pub(crate) mod state;

pub use error::{RecvError, SendError, TryRecvError, TrySendError};
