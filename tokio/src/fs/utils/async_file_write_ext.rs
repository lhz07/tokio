use std::future::Future;

use crate::fs::{
    utils::{write, write_all},
    AsyncFileWrite,
};

/// Extension trait for `AsyncFileWrite` to add utility methods.
pub trait AsyncFileWriteExt: AsyncFileWrite + Unpin {
    /// Writes a buffer into this writer, returning how many bytes were
    /// written.
    ///
    /// Equivalent to:
    ///
    /// ```ignore
    /// async fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    /// ```
    ///
    /// This function will attempt to write the entire contents of `buf`, but
    /// the entire write may not succeed, or the write may also generate an
    /// error.
    ///
    /// # Return
    ///
    /// If the return value is `Ok(n)` then it must be guaranteed that `n <=
    /// buf.len()`. A return value of `0` typically means that the
    /// underlying object is no longer able to accept bytes and will likely
    /// not be able to in the future as well, or that the buffer provided is
    /// empty.
    ///
    /// # Errors
    ///
    /// Each call to `write` may generate an I/O error indicating that the
    /// operation could not be completed. If an error is returned then no bytes
    /// in the buffer were written to this writer.
    ///
    /// It is **not** considered an error if the entire buffer could not be
    /// written to this writer.
    ///
    /// # Cancel safety
    ///
    /// This method is **not** cancellation safe in the sense that if it is used as
    /// the event in a [`tokio::select!`](crate::select) statement and some
    /// other branch completes first, then the future's drop method will panic.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # #[cfg(not(target_family = "wasm"))]
    /// # {
    /// use std::io;
    /// use tokio::fs::{File, AsyncFileWriteExt};
    ///
    /// #[tokio::main]
    /// async fn main() -> io::Result<()> {
    ///     let mut file = File::create("foo.txt").await?;
    ///
    ///     // Writes some prefix of the byte string, not necessarily all of it.
    ///     file.write(b"some bytes").await?;
    ///     Ok(())
    /// }
    /// # }
    /// ```
    fn write<'a>(
        &'a mut self,
        src: &'a [u8],
    ) -> impl Future<Output = Result<usize, std::io::Error>> {
        write(self, src)
    }

    /// Attempts to write an entire buffer into this writer.
    ///
    /// Equivalent to:
    ///
    /// ```ignore
    /// async fn write_all(&mut self, buf: &[u8]) -> io::Result<()>;
    /// ```
    ///
    /// This method will call [`std::io::Write::write_all`] in the background
    /// thread. This method will not return until the entire buffer
    /// has been successfully written or such an error occurs.
    ///
    /// # Cancel safety
    ///
    /// This method is not cancellation safe. If it is used as the event
    /// in a [`tokio::select!`](crate::select) statement and some other
    /// branch completes first, thus the provided buffer is still writing in
    /// the background thread, when the future is dropped, it will panic to
    /// avoid use after free.
    ///
    /// # Errors
    ///
    /// This function will return the same error as [`std::io::Write::write_all`]
    /// returns.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # #[cfg(not(target_family = "wasm"))]
    /// # {
    /// use std::io;
    /// use tokio::fs::{File, AsyncFileWriteExt};
    ///
    /// #[tokio::main]
    /// async fn main() -> io::Result<()> {
    ///     let mut file = File::create("foo.txt").await?;
    ///     file.write_all(b"some bytes").await?;
    ///     Ok(())
    /// }
    /// # }
    /// ```
    ///
    fn write_all<'a>(
        &'a mut self,
        src: &'a [u8],
    ) -> impl Future<Output = Result<(), std::io::Error>> {
        write_all(self, src)
    }
}

impl<T> AsyncFileWriteExt for T where T: AsyncFileWrite + Unpin {}
