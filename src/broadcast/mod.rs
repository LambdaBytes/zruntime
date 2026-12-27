// Moved from the async-broadcast crate; see `LICENSE` for its copyright notices.

//! What the broadcast channel of [`sync::broadcast`](crate::sync::broadcast) is made of that has
//! nothing to do with the threads that share it: its state and its errors.

mod error;
pub(crate) mod state;

pub use error::{RecvError, SendError, TryRecvError, TrySendError};
