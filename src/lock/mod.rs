//! What the locks of [`sync::lock`](crate::sync::lock) are made of that has nothing to do with the
//! threads that share them: how long a task waits before it holds newcomers back, and what the
//! tasks at a readers-writer lock and at a barrier decide on.

pub(crate) mod barrier;
pub(crate) mod patience;
pub(crate) mod rwlock;

pub use barrier::BarrierWaitResult;
