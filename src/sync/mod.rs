//! An event, channels and locks that threads can share.
//!
//! * [`Event`] is a notification that tasks can wait for.
//! * [`mpmc`] is a multi-producer, multi-consumer channel, bounded or unbounded, that gives each
//!   message to one receiver. It requires the `mpmc` feature.
//! * [`broadcast`] is a multi-producer, multi-consumer channel that gives each message to every
//!   receiver. It requires the `broadcast` feature.
//! * [`lock`] has an async mutex, readers-writer lock, semaphore and barrier, and a cell that is
//!   set once. It requires the `lock` feature.
//!
//! They need no runtime and work under any executor and from any thread, inside a task or outside
//! one.
//!
//! [`mpmc`]: https://docs.rs/zruntime/latest/zruntime/sync/mpmc/index.html
//! [`broadcast`]: https://docs.rs/zruntime/latest/zruntime/sync/broadcast/index.html
//! [`lock`]: https://docs.rs/zruntime/latest/zruntime/sync/lock/index.html

#[cfg(feature = "broadcast")]
pub mod broadcast;
mod event;
#[cfg(feature = "lock")]
pub mod lock;
#[cfg(feature = "mpmc")]
pub mod mpmc;

pub use event::{Event, EventListener};
