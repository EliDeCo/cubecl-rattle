//! The parts of `async-channel`, `embassy-futures`, `futures-lite` and `futures-util` that `CubeCL` uses.
//!
//! Temporary, until the code that uses them is in Rattle too. [`wait`] is the one of the `by77er_async_kit` seed.
//! [`oneshot`] and [`unbounded_channel`] are those of the `rattle_async_sync` seed, and [`join_all`] is the seeds'
//! `join` for a whole list. [`poll_once`] needs only Rattle's standard library.
//!
//! As in the seeds, wakers are only called after the lock is released, since a waker may do anything.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::task::Wake;
use alloc::vec::Vec;
use core::fmt::{self, Debug, Formatter};
use core::future::{Future, poll_fn};
use core::pin::{Pin, pin};
use core::task::{Context, Poll, Waker};
use std::sync::{Condvar, Mutex};

// ---- Waiting

/// It has a place of its own for the wake. `thread::park` wouldn't do, since anything that parks inside of the future's
/// poll could take the wake for its own.
#[derive(Default)]
struct Sleeper {
    nudge: Mutex<bool>,
    bell: Condvar,
}

impl Wake for Sleeper {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        *self.nudge.lock().unwrap() = true;
        self.bell.notify_all();
    }
}

impl Sleeper {
    /// Returns at once if the wake came first.
    fn sleep(&self) {
        let nudge = self.nudge.lock().unwrap();
        *self.bell.wait_while(nudge, |nudge| !*nudge).unwrap() = false;
    }
}

/// Blocks this thread until the future is ready, and gives its output.
pub fn wait<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let sleeper = Arc::new(Sleeper::default());
    let waker = Waker::from(sleeper.clone());
    let mut context = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        sleeper.sleep();
    }
}

/// Polls the future just once.
pub fn poll_once<F: Future>(future: F) -> Poll<F::Output> {
    pin!(future).poll(&mut Context::from_waker(Waker::noop()))
}

// ---- Many futures at once

enum Stage<F: Future> {
    Runs(Pin<Box<F>>),
    /// Its output, until it is taken.
    Done(Option<F::Output>),
}

impl<F: Future> Stage<F> {
    /// Whether it is done now.
    fn advance(&mut self, context: &mut Context<'_>) -> bool {
        if let Self::Runs(future) = self {
            let Poll::Ready(output) = future.as_mut().poll(context) else {
                return false;
            };
            *self = Self::Done(Some(output));
        }
        true
    }

    fn take(&mut self) -> Option<F::Output> {
        match self {
            Self::Done(output) => output.take(),
            Self::Runs(_) => None,
        }
    }
}

/// Runs all of the futures at once, and gives their outputs in the same order. A poll after that panics.
pub fn join_all<F: Future>(
    futures: impl IntoIterator<Item = F>,
) -> impl Future<Output = Vec<F::Output>> {
    let mut stages: Vec<Stage<F>> = futures
        .into_iter()
        .map(|future| Stage::Runs(Box::pin(future)))
        .collect();
    poll_fn(move |context| {
        let mut all_done = true;
        for stage in &mut stages {
            // Each one has to be polled, even after one that isn't done.
            all_done &= stage.advance(context);
        }
        if !all_done {
            return Poll::Pending;
        }
        let outputs = stages.iter_mut().map(|stage| {
            stage
                .take()
                .expect("a join was polled after it had given its outputs")
        });
        Poll::Ready(outputs.collect::<Vec<_>>())
    })
}

// ---- A channel for one value

/// The sender is gone, and sent nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecvError;

struct OneshotInner<T> {
    value: Option<T>,
    /// One of the two sides is gone.
    closed: bool,
    waker: Option<Waker>,
}

/// Sends one value to its [`OneshotReceiver`].
pub struct OneshotSender<T> {
    shared: Arc<Mutex<OneshotInner<T>>>,
}

/// A future of the value that the [`OneshotSender`] sends.
pub struct OneshotReceiver<T> {
    shared: Arc<Mutex<OneshotInner<T>>>,
}

/// A channel for one value.
pub fn oneshot<T>() -> (OneshotSender<T>, OneshotReceiver<T>) {
    let shared = Arc::new(Mutex::new(OneshotInner {
        value: None,
        closed: false,
        waker: None,
    }));
    (
        OneshotSender {
            shared: shared.clone(),
        },
        OneshotReceiver { shared },
    )
}

impl<T> OneshotSender<T> {
    /// The value comes back if the receiver is gone. The drop of the sender, right after this, wakes the receiver.
    pub fn send(self, value: T) -> Result<(), T> {
        let mut inner = self.shared.lock().unwrap();
        if inner.closed {
            return Err(value);
        }
        inner.value = Some(value);
        Ok(())
    }
}

impl<T> Drop for OneshotSender<T> {
    fn drop(&mut self) {
        let mut inner = self.shared.lock().unwrap();
        inner.closed = true;
        let waker = inner.waker.take();
        drop(inner);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Drop for OneshotReceiver<T> {
    fn drop(&mut self) {
        let mut inner = self.shared.lock().unwrap();
        inner.closed = true;
        let waker = inner.waker.take();
        drop(inner);
        drop(waker);
    }
}

impl<T> Future for OneshotReceiver<T> {
    type Output = Result<T, RecvError>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let waker = context.waker().clone();
        let mut inner = self.shared.lock().unwrap();
        if let Some(value) = inner.value.take() {
            return Poll::Ready(Ok(value));
        }
        if inner.closed {
            return Poll::Ready(Err(RecvError));
        }
        let older = inner.waker.replace(waker);
        drop(inner);
        drop(older);
        Poll::Pending
    }
}

// ---- A channel without a limit

/// The receiver is gone, so the value comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendError<T>(pub T);

struct UnboundedInner<T> {
    queue: VecDeque<T>,
    sender_closed: bool,
    rx_closed: bool,
    recv_waker: Option<Waker>,
}

/// Sends any number of values to its [`UnboundedReceiver`]. The seed's can be cloned, which nothing here needs.
pub struct UnboundedSender<T> {
    shared: Arc<Mutex<UnboundedInner<T>>>,
}

/// Receives what the [`UnboundedSender`] sends, in order.
pub struct UnboundedReceiver<T> {
    shared: Arc<Mutex<UnboundedInner<T>>>,
}

/// A channel whose sender never waits.
pub fn unbounded_channel<T>() -> (UnboundedSender<T>, UnboundedReceiver<T>) {
    let shared = Arc::new(Mutex::new(UnboundedInner {
        queue: VecDeque::new(),
        sender_closed: false,
        rx_closed: false,
        recv_waker: None,
    }));
    (
        UnboundedSender {
            shared: shared.clone(),
        },
        UnboundedReceiver { shared },
    )
}

/// The seed has none, but `ServerLogger` needs it.
impl<T> Debug for UnboundedSender<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("UnboundedSender")
    }
}

impl<T> UnboundedSender<T> {
    /// The value comes back if the receiver is gone.
    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        let mut inner = self.shared.lock().unwrap();
        if inner.rx_closed {
            return Err(SendError(value));
        }
        inner.queue.push_back(value);
        let waker = inner.recv_waker.take();
        drop(inner);
        if let Some(waker) = waker {
            waker.wake();
        }
        Ok(())
    }
}

impl<T> Drop for UnboundedSender<T> {
    fn drop(&mut self) {
        let mut inner = self.shared.lock().unwrap();
        inner.sender_closed = true;
        let waker = inner.recv_waker.take();
        drop(inner);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Drop for UnboundedReceiver<T> {
    fn drop(&mut self) {
        let mut inner = self.shared.lock().unwrap();
        inner.rx_closed = true;
        let waker = inner.recv_waker.take();
        drop(inner);
        drop(waker);
    }
}

impl<T> UnboundedReceiver<T> {
    /// The next value, or `None` once the sender is gone and every value was received.
    pub async fn recv(&mut self) -> Option<T> {
        poll_fn(|context| {
            let waker = context.waker().clone();
            let mut inner = self.shared.lock().unwrap();
            if let Some(value) = inner.queue.pop_front() {
                return Poll::Ready(Some(value));
            }
            if inner.sender_closed {
                return Poll::Ready(None);
            }
            let older = inner.recv_waker.replace(waker);
            drop(inner);
            drop(older);
            Poll::Pending
        })
        .await
    }
}
