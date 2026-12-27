//! What a barrier counts, and what waiting at one gives.

pub(crate) mod state;

use std::fmt;

/// The result of waiting at a [`Barrier`]: whether the task led its round.
///
/// Created by [`Barrier::wait`].
///
/// [`Barrier`]: crate::sync::lock::Barrier
/// [`Barrier::wait`]: crate::sync::lock::Barrier::wait
pub struct BarrierWaitResult {
    leader: bool,
}

impl BarrierWaitResult {
    pub(crate) fn new(leader: bool) -> Self {
        Self { leader }
    }

    /// Whether this task is the leader of its round.
    ///
    /// The leader is the task whose arrival completed the round, which is the last task to arrive.
    /// Each round has exactly one leader.
    ///
    /// # Example
    ///
    /// ```
    /// use futures::executor::block_on;
    /// use zruntime::sync::lock::Barrier;
    ///
    /// // A barrier for one task completes every round with the task that arrives.
    /// let barrier = Barrier::new(1);
    ///
    /// assert!(block_on(barrier.wait()).is_leader());
    /// ```
    pub fn is_leader(&self) -> bool {
        self.leader
    }
}

impl fmt::Debug for BarrierWaitResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BarrierWaitResult")
            .field("is_leader", &self.leader)
            .finish()
    }
}
