//! Cooperative scheduling of CPU work shared by the game and synchronous tools.

/// A scheduling point between bounded units of work. The caller owns the frame budget.
pub trait Checkpoint: Send {
    fn checkpoint(&mut self) -> impl Future<Output = ()> + Send;
}

/// Offline generation and synchronous queries run through the same algorithms without yielding.
impl Checkpoint for () {
    async fn checkpoint(&mut self) {}
}
