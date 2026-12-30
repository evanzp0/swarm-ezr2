use std::collections::VecDeque;
use std::io;
use std::sync::atomic::Ordering;
use std::time::Instant;

use super::*;
use crate::engine::fault::Error as Fault;
use crate::engine::planner::WorkerId;

pub(super) struct Writing {
    pub(super) task: tokio::task::JoinHandle<io::Result<Vec<Vec<u8>>>>,
    pub(super) bytes: u64,
    pub(super) batches: usize,
}

pub(super) struct Writer<'a> {
    pub(super) hub: &'a Hub,
    pub(super) id: WorkerId,
    pub(super) pos: u64,
    pub(super) writing: Option<Writing>,
    pub(super) queue: VecDeque<Vec<u8>>,
    pub(super) queued: u64,
    pub(super) buf: Vec<u8>,
    pub(super) spare: Vec<Vec<u8>>,
    pub(super) closed_at: Instant,
}

impl Writer<'_> {
    pub(super) fn new(hub: &Hub, id: WorkerId, from: u64) -> Writer<'_> {
        Writer {
            hub,
            id,
            pos: from,
            writing: None,
            queue: VecDeque::new(),
            queued: 0,
            buf: Vec::new(),
            spare: Vec::new(),
            closed_at: Instant::now(),
        }
    }

    pub(super) fn pending(&self) -> u64 {
        self.writing.as_ref().map_or(0, |w| w.bytes) + self.queued + self.buf.len() as u64
    }

    pub(super) fn in_memory(&self) -> u64 {
        ((self.writing.as_ref().map_or(0, |w| w.batches) + self.queue.len()) * BATCH
            + self.buf.capacity()) as u64
    }

    pub(super) fn next(&self) -> u64 {
        self.pos + self.pending()
    }

    pub(super) fn push(&mut self, mut data: &[u8]) {
        self.hub
            .held
            .fetch_add(data.len() as u64, Ordering::Relaxed);
        while !data.is_empty() {
            if self.buf.capacity() == 0 {
                self.buf = self
                    .spare
                    .pop()
                    .unwrap_or_else(|| Vec::with_capacity(BATCH));
            }
            let n = (BATCH - self.buf.len()).min(data.len());
            self.buf.extend_from_slice(&data[..n]);
            data = &data[n..];
            if self.buf.len() == BATCH {
                self.close();
            }
        }
    }

    pub(super) async fn step(&mut self, pace: &mut Pace) -> Result<Option<u64>, Fault> {
        if let Some(end) = self.step_wait_done().await? {
            return Ok(Some(end));
        }
        self.step_flush();
        if self.writing.is_some() && self.in_memory() >= hold_cap(self.hub) {
            return self.step_backpressure(pace).await;
        }
        if self.writing.is_none() {
            self.send();
        }
        Ok(None)
    }

    async fn step_wait_done(&mut self) -> Result<Option<u64>, Fault> {
        let write_done = matches!(self.writing.as_ref(), Some(w) if w.task.is_finished());
        if write_done {
            return self.wait().await;
        }
        Ok(None)
    }

    fn step_flush(&mut self) {
        if self.closed_at.elapsed() >= FLUSH_EVERY {
            self.close();
        }
    }

    async fn step_backpressure(&mut self, pace: &mut Pace) -> Result<Option<u64>, Fault> {
        let began = Instant::now();
        let done = self.wait().await;
        pace.waited(self.hub, began.elapsed());
        if done.as_ref().is_ok_and(|e| e.is_none()) && self.writing.is_none() {
            self.send();
        }
        done
    }

    pub(super) async fn finish(&mut self, pace: &mut Pace) -> Result<Option<u64>, Fault> {
        let began = Instant::now();
        self.close();
        let mut end = None;
        let done = loop {
            match self.wait().await {
                Ok(e) => end = e.or(end),
                Err(e) => break Err(e),
            }
            if self.queue.is_empty() {
                break Ok(end);
            }
            self.send();
        };
        pace.waited(self.hub, began.elapsed());
        done
    }

    pub(super) fn close(&mut self) {
        self.closed_at = Instant::now();
        if !self.buf.is_empty() {
            let batch = std::mem::take(&mut self.buf);
            self.queued += batch.len() as u64;
            self.queue.push_back(batch);
        }
    }

    pub(super) fn send(&mut self) {
        let mut batches = Vec::new();
        let mut n = 0usize;
        loop {
            let fits = match self.queue.front() {
                Some(next) => batches.is_empty() || n + next.len() <= WRITE_MAX,
                None => false,
            };
            if !fits {
                break;
            }
            let next = self.queue.pop_front().expect("front checked");
            n += next.len();
            batches.push(next);
        }
        if batches.is_empty() {
            return;
        }
        let n64 = n as u64;
        self.queued -= n64;
        let count = batches.len();
        let (file, at) = (self.hub.file.clone(), self.pos);
        let task = tokio::task::spawn_blocking(move || {
            write_batches(&file, at, &batches).map(|()| batches)
        });
        self.writing = Some(Writing {
            task,
            bytes: n64,
            batches: count,
        });
    }

    pub(super) async fn wait(&mut self) -> Result<Option<u64>, Fault> {
        let Some(w) = self.writing.take() else {
            return Ok(None);
        };
        let written = w.task.await.expect("writer panicked");
        self.hub.held.fetch_sub(w.bytes, Ordering::Relaxed);
        for mut batch in written? {
            if self.spare.len() < SPARE_MAX {
                batch.clear();
                self.spare.push(batch);
            }
        }
        self.pos += w.bytes;
        {
            let mut bytes = self.hub.conn_bytes.lock().expect("bytes 锁");
            *bytes.entry(self.id).or_insert(0) += w.bytes;
        }
        let span_start = self
            .hub
            .conn_span
            .lock()
            .expect("span 锁")
            .get(&self.id)
            .copied()
            .unwrap_or(self.pos);
        let done = self.pos.saturating_sub(span_start);
        self.hub.conn(self.id, |c| c.done = done);
        Ok(self.hub.with_planner(|p| p.commit(self.id, self.pos)))
    }
}

impl Drop for Writer<'_> {
    fn drop(&mut self) {
        let left = self.pending();
        self.hub.held.fetch_sub(left, Ordering::Relaxed);
    }
}

pub(super) fn hold_cap(hub: &Hub) -> u64 {
    HOLD_MAX / hub.quota_now().max(1) as u64
}

#[cfg(windows)]
fn read_at_windows(file: &std::fs::File, mut at: u64, len: usize) -> io::Result<Vec<u8>> {
    use std::os::windows::fs::FileExt;
    let mut buf = vec![0u8; len];
    let mut got = 0usize;
    while got < len {
        let n = file.seek_read(&mut buf[got..], at)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        got += n;
        at += n as u64;
    }
    Ok(buf)
}

#[cfg(unix)]
fn read_at_unix(file: &std::fs::File, mut at: u64, len: usize) -> io::Result<Vec<u8>> {
    use std::os::unix::fs::FileExt;
    let mut buf = vec![0u8; len];
    let mut got = 0usize;
    while got < len {
        let n = file.read_at(&mut buf[got..], at)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        got += n;
        at += n as u64;
    }
    Ok(buf)
}

pub(super) fn read_at(file: &std::fs::File, at: u64, len: usize) -> io::Result<Vec<u8>> {
    #[cfg(windows)]
    {
        read_at_windows(file, at, len)
    }
    #[cfg(unix)]
    {
        read_at_unix(file, at, len)
    }
}

pub(super) fn write_batches(
    file: &std::fs::File,
    mut at: u64,
    batches: &[Vec<u8>],
) -> io::Result<()> {
    for b in batches {
        write_all_at(file, at, b)?;
        at += b.len() as u64;
    }
    Ok(())
}

#[cfg(windows)]
fn write_all_at_windows(file: &std::fs::File, mut at: u64, mut data: &[u8]) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !data.is_empty() {
        let n = file.seek_write(data, at)?;
        if n == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        at += n as u64;
        data = &data[n..];
    }
    Ok(())
}

#[cfg(unix)]
fn write_all_at_unix(file: &std::fs::File, mut at: u64, mut data: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    while !data.is_empty() {
        let n = file.write_at(data, at)?;
        if n == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        at += n as u64;
        data = &data[n..];
    }
    Ok(())
}

pub(super) fn write_all_at(file: &std::fs::File, at: u64, data: &[u8]) -> io::Result<()> {
    #[cfg(windows)]
    {
        write_all_at_windows(file, at, data)
    }
    #[cfg(unix)]
    {
        write_all_at_unix(file, at, data)
    }
}
