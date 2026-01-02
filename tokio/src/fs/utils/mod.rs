mod write_all;
use write_all::write_all;

mod write;
use write::write;

mod async_file_write_ext;
pub use async_file_write_ext::*;

use crate::fs::asyncify;
use std::future::Future;

struct SliceWrap(*const u8);

unsafe impl Send for SliceWrap {}
unsafe impl Sync for SliceWrap {}

/// Reads bytes from file asynchronously
pub trait AsyncFileRead {
    /// Converts to a std reader
    fn to_reader(&self) -> impl std::io::Read + Send + Sync + 'static;
}

/// Writes bytes to file asynchronously
pub trait AsyncFileSeek {
    /// Converts to a std writer
    fn to_seeker(&self) -> impl std::io::Seek + Send + Sync + 'static;
}

/// Writes bytes to file asynchronously
pub trait AsyncFileWrite {
    /// Converts to a std writer
    fn to_writer(&self) -> impl std::io::Write + Send + Sync + 'static;
}

/// Extension trait for `AsyncFileSeek` to add utility methods.
pub trait AsyncFileSeekExt: AsyncFileSeek {
    /// Seeks to a given position in the file.
    fn seek(
        &mut self,
        pos: std::io::SeekFrom,
    ) -> impl Future<Output = Result<u64, std::io::Error>> {
        let mut std = self.to_seeker();
        async move { asyncify(move || std::io::Seek::seek(&mut std, pos)).await }
    }
    /// rewind to the beginning of the stream.
    ///
    /// This is a convenience method, equivalent to `self.seek(SeekFrom::Start(0))`.
    fn rewind(&mut self) -> impl Future<Output = Result<u64, std::io::Error>> {
        Self::seek(self, std::io::SeekFrom::Start(0))
    }
    /// return the current seek position from the start of the stream.
    ///
    /// This is equivalent to `self.seek(SeekFrom::Current(0))`.
    fn stream_position(&mut self) -> impl Future<Output = Result<u64, std::io::Error>> {
        Self::seek(self, std::io::SeekFrom::Current(0))
    }
}

impl<T> AsyncFileSeekExt for T where T: AsyncFileSeek {}
