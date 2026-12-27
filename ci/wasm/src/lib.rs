//! Runs zruntime's locks, its semaphore among them, on `wasm32-unknown-unknown`, where the
//! standard library has no clock and `Instant::now` panics, which traps the module: the locks for
//! the tasks of one thread, and those of `zruntime::sync`.
//!
//! Each check drives the futures of a lock by hand, with a waker that goes nowhere, through the
//! paths that start a wait, and returns 0 where every step went as expected, or the number of the
//! first step that did not. Each is exported once per flavour of the locks, as `local_<check>` and
//! `sync_<check>`. `run.mjs` runs them all in Node.

use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

/// Writes the check that follows once per flavour, with `lock` as the module of the flavour's
/// locks, and exports both.
macro_rules! in_both_flavours {
    ($(#[$attr:meta])* fn $name:ident() -> u32 $body:block) => {
        mod $name {
            use super::*;

            $(#[$attr])*
            #[unsafe(export_name = concat!("local_", stringify!($name)))]
            pub extern "C" fn local() -> u32 {
                use zruntime::lock;

                $body
            }

            $(#[$attr])*
            #[unsafe(export_name = concat!("sync_", stringify!($name)))]
            pub extern "C" fn sync() -> u32 {
                use zruntime::sync::lock;

                $body
            }
        }
    };
}

in_both_flavours! {
    /// A `lock` that has to wait for a mutex waits, and gets it once the holder lets go.
    fn contended_mutex() -> u32 {
        let mutex = lock::Mutex::new(());
        let holder = mutex.try_lock().expect("a new mutex is free");
        let mut waiter = pin!(mutex.lock());
        if !poll(waiter.as_mut()).is_pending() {
            return 1;
        }
        drop(holder);
        if !poll(waiter.as_mut()).is_ready() {
            return 2;
        }

        0
    }
}

in_both_flavours! {
    /// A `read` that has to wait for a writer waits, and enters once the writer lets go.
    fn contended_read() -> u32 {
        let rwlock = lock::RwLock::new(());
        let writer = rwlock.try_write().expect("a new lock is free");
        let mut reader = pin!(rwlock.read());
        if !poll(reader.as_mut()).is_pending() {
            return 1;
        }
        drop(writer);
        if !poll(reader.as_mut()).is_ready() {
            return 2;
        }

        0
    }
}

in_both_flavours! {
    /// A `write` that has to wait for a reader waits, and gets the lock once the reader lets go.
    fn contended_write() -> u32 {
        let rwlock = lock::RwLock::new(());
        let reader = rwlock.try_read().expect("a new lock is free");
        let mut writer = pin!(rwlock.write());
        if !poll(writer.as_mut()).is_pending() {
            return 1;
        }
        drop(reader);
        if !poll(writer.as_mut()).is_ready() {
            return 2;
        }

        0
    }
}

in_both_flavours! {
    /// An `acquire` that has to wait for a permit waits, and gets one once a holder lets go.
    fn contended_acquire() -> u32 {
        let semaphore = lock::Semaphore::new(1);
        let holder = semaphore
            .try_acquire()
            .expect("a new semaphore has its permit free");
        let mut waiter = pin!(semaphore.acquire());
        if !poll(waiter.as_mut()).is_pending() {
            return 1;
        }
        drop(holder);
        if !poll(waiter.as_mut()).is_ready() {
            return 2;
        }

        0
    }
}

in_both_flavours! {
    /// A `lock` that waited and then found the mutex taken holds newcomers back: with no clock to
    /// tell how long it waited, the first such wake is enough.
    fn starved_lock() -> u32 {
        let mutex = lock::Mutex::new(());
        let holder = mutex.try_lock().expect("a new mutex is free");
        let mut waiter = pin!(mutex.lock());
        if !poll(waiter.as_mut()).is_pending() {
            return 1;
        }
        drop(holder);
        let Some(barging) = mutex.try_lock() else {
            return 2;
        };
        if !poll(waiter.as_mut()).is_pending() {
            return 3;
        }
        drop(barging);
        if mutex.try_lock().is_some() {
            return 4;
        }
        let Poll::Ready(guard) = poll(waiter.as_mut()) else {
            return 5;
        };
        drop(guard);
        if mutex.try_lock().is_none() {
            return 6;
        }

        0
    }
}

in_both_flavours! {
    /// A `write` that waited and then found the lock taken holds newcomer writers back, as a `lock`
    /// does.
    fn starved_write() -> u32 {
        let rwlock = lock::RwLock::new(());
        let holder = rwlock.try_write().expect("a new lock is free");
        let mut waiter = pin!(rwlock.write());
        if !poll(waiter.as_mut()).is_pending() {
            return 1;
        }
        drop(holder);
        let Some(barging) = rwlock.try_write() else {
            return 2;
        };
        if !poll(waiter.as_mut()).is_pending() {
            return 3;
        }
        drop(barging);
        if rwlock.try_write().is_some() {
            return 4;
        }
        let Poll::Ready(guard) = poll(waiter.as_mut()) else {
            return 5;
        };
        drop(guard);
        if rwlock.try_write().is_none() {
            return 6;
        }

        0
    }
}

in_both_flavours! {
    /// An `acquire` that waited and then found no permit free holds newcomers back, `try_acquire`
    /// among them, as a `lock` does.
    fn starved_acquire() -> u32 {
        let semaphore = lock::Semaphore::new(1);
        let holder = semaphore
            .try_acquire()
            .expect("a new semaphore has its permit free");
        let mut waiter = pin!(semaphore.acquire());
        if !poll(waiter.as_mut()).is_pending() {
            return 1;
        }
        drop(holder);
        let Some(barging) = semaphore.try_acquire() else {
            return 2;
        };
        if !poll(waiter.as_mut()).is_pending() {
            return 3;
        }
        drop(barging);
        if semaphore.try_acquire().is_some() {
            return 4;
        }
        let Poll::Ready(guard) = poll(waiter.as_mut()) else {
            return 5;
        };
        drop(guard);
        if semaphore.try_acquire().is_none() {
            return 6;
        }

        0
    }
}

in_both_flavours! {
    /// A `read` that waited and then found a writer waiting enters ahead of that writer, as soon as
    /// no writer holds the lock, and the writer gets it once the reader lets go.
    fn starved_read() -> u32 {
        let rwlock = lock::RwLock::new(());
        let first = rwlock.try_write().expect("a new lock is free");
        let mut reader = pin!(rwlock.read());
        if !poll(reader.as_mut()).is_pending() {
            return 1;
        }
        let mut writer = pin!(rwlock.write());
        if !poll(writer.as_mut()).is_pending() {
            return 2;
        }
        drop(first);
        let Poll::Ready(guard) = poll(reader.as_mut()) else {
            return 3;
        };
        if !poll(writer.as_mut()).is_pending() {
            return 4;
        }
        if rwlock.try_read().is_some() {
            return 5;
        }
        drop(guard);
        if !poll(writer.as_mut()).is_ready() {
            return 6;
        }

        0
    }
}

/// Polls `future` once, with a waker that goes nowhere.
fn poll<F>(future: std::pin::Pin<&mut F>) -> Poll<F::Output>
where
    F: Future,
{
    future.poll(&mut Context::from_waker(Waker::noop()))
}
