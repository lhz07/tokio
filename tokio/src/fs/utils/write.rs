use crate::fs::utils::{AsyncFileWrite, SliceWrap};

use pin_project_lite::pin_project;
use std::future::Future;
use std::io;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::task::{ready, Context, Poll};

#[cfg(test)]
use super::mocks::JoinHandle;
#[cfg(test)]
use super::mocks::{spawn_blocking, spawn_mandatory_blocking};
#[cfg(not(test))]
use crate::blocking::spawn_blocking;
#[cfg(not(test))]
use crate::blocking::JoinHandle;

pin_project! {
    #[derive(Debug)]
    #[must_use = "futures do nothing unless you `.await` or poll them"]
    pub struct Write<'a, W: ?Sized> {
        writer: &'a mut W,
        buf: &'a [u8],
        status: Status,
        // Make this future `!Unpin` for compatibility with async trait methods.
        #[pin]
        _pin: PhantomPinned,
    }
    impl<W> PinnedDrop for Write<'_, W>
    where
        W: ?Sized
    {
        fn drop(this: Pin<&mut Self>) {
            let this = this.project();
            if let Status::Busy(_) = this.status {
                panic!("Write future was dropped while write operation was in progress");
            }
        }
    }
}

#[derive(Debug)]
enum Status {
    Idle,
    Busy(JoinHandle<io::Result<usize>>),
}

pub(crate) fn write<'a, W>(writer: &'a mut W, buf: &'a [u8]) -> Write<'a, W>
where
    W: AsyncFileWrite + Unpin + ?Sized,
{
    Write {
        writer,
        buf,
        status: Status::Idle,
        _pin: PhantomPinned,
    }
}

impl<W> Future for Write<'_, W>
where
    W: AsyncFileWrite + Unpin + ?Sized,
{
    type Output = io::Result<usize>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        use std::io::Write;
        let me = self.project();
        match me.status {
            Status::Idle => {
                let mut std_write = me.writer.to_writer();
                let waker = cx.waker().clone();
                let slice_wrap = SliceWrap(me.buf.as_ptr());
                let slice_len = me.buf.len();
                let blocking_task_join_handle = spawn_blocking(move || {
                    let wrap = slice_wrap;
                    let buf_slice = unsafe { std::slice::from_raw_parts(wrap.0, slice_len) };
                    let res = loop {
                        match std_write.write(buf_slice) {
                            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                            res => break res,
                        }
                    };
                    waker.wake();
                    res
                });
                *me.status = Status::Busy(blocking_task_join_handle);
                Poll::Pending
            }
            Status::Busy(ref mut rx) => {
                let res = ready!(Pin::new(rx).poll(cx))?;
                *me.status = Status::Idle;
                Poll::Ready(res)
            }
        }
    }
}
