use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};

use dangofbt_domain::{PoseFrame, PoseTime, SkeletonProportions};
use dangofbt_protocol::bvh::BvhWriter;

use dangofbt_host_core::BvhRecordingStatus;
use dangofbt_host_core::server_logs::{ServerLogBuffer, format_utc_filename_stamp};

const MAX_RECORDING_FRAMES: usize = 256;
/// Minimum interval between recorded BVH motion frames (125 Hz cap).
const BVH_FRAME_INTERVAL: Duration = Duration::from_millis(8);

pub(crate) struct RecordingSink {
    queue: Arc<RecordingQueue>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    pub(super) active: bool,
    last_recorded_at: Option<PoseTime>,
}

pub(crate) struct RecordingWorker {
    queue: Arc<RecordingQueue>,
    logs: Arc<ServerLogBuffer>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
}

struct RecordingQueue {
    pending: Mutex<RecordingPending>,
    ready: Condvar,
}

struct RecordingPending {
    frames: VecDeque<PoseFrame>,
    controls: VecDeque<(u64, RecordingControl)>,
    written_to_queue: u64,
    closed: bool,
}

pub(super) enum RecordingControl {
    Start {
        path: PathBuf,
        proportions: SkeletonProportions,
        reply: SyncSender<io::Result<PathBuf>>,
    },
    Stop,
    Overflow,
}

pub(crate) fn recording_queue(
    logs: Arc<ServerLogBuffer>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
) -> (RecordingSink, RecordingWorker) {
    let queue = Arc::new(RecordingQueue {
        pending: Mutex::new(RecordingPending {
            frames: VecDeque::new(),
            controls: VecDeque::new(),
            written_to_queue: 0,
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (
        RecordingSink {
            queue: Arc::clone(&queue),
            status: Arc::clone(&status),
            active: false,
            last_recorded_at: None,
        },
        RecordingWorker {
            queue,
            logs,
            status,
            on_stopped,
        },
    )
}

impl RecordingSink {
    pub(crate) fn start(
        &mut self,
        path: PathBuf,
        proportions: SkeletonProportions,
    ) -> io::Result<PathBuf> {
        let (reply, rx) = mpsc::sync_channel(1);
        self.control(RecordingControl::Start {
            path,
            proportions,
            reply,
        });
        match rx.recv() {
            Ok(Ok(output_path)) => {
                self.active = true;
                self.last_recorded_at = None;
                Ok(output_path)
            }
            Ok(Err(error)) => {
                self.active = false;
                self.last_recorded_at = None;
                Err(error)
            }
            Err(_) => {
                self.active = false;
                self.last_recorded_at = None;
                let msg = "BVH recording worker is not running";
                let mut status = self.status.lock().expect("BVH status lock poisoned");
                status.active = false;
                status.path = None;
                status.last_error = Some(msg.into());
                status.generation += 1;
                Err(io::Error::new(io::ErrorKind::BrokenPipe, msg))
            }
        }
    }

    pub(crate) fn stop(&mut self) {
        self.control(RecordingControl::Stop);
        self.active = false;
        self.last_recorded_at = None;
    }

    pub(super) fn control(&self, control: RecordingControl) {
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        pending.enqueue_control(control);
        self.queue.ready.notify_one();
    }

    pub(crate) fn frame(&mut self, frame: &PoseFrame) {
        if !self.active {
            return;
        }
        // Check elapsed time against the last enqueued motion frame; `checked_since`
        // lets timestamps earlier than the last recorded frame reach `BvhWriter` and surface errors.
        if let Some(last) = self.last_recorded_at
            && let Some(elapsed) = frame.solved_at.0.checked_since(last.0)
            && elapsed < BVH_FRAME_INTERVAL
        {
            return;
        }
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        if pending.frames.len() == MAX_RECORDING_FRAMES {
            // Keep the recording's valid prefix rather than silently skipping frames.
            pending.enqueue_control(RecordingControl::Overflow);
            self.active = false;
            self.last_recorded_at = None;
        } else {
            pending.frames.push_back(*frame);
            pending.written_to_queue += 1;
            self.last_recorded_at = Some(frame.solved_at);
        }
        self.queue.ready.notify_one();
    }
}

impl Drop for RecordingSink {
    fn drop(&mut self) {
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        pending.closed = true;
        self.queue.ready.notify_one();
    }
}

impl RecordingPending {
    fn enqueue_control(&mut self, control: RecordingControl) {
        self.controls.push_back((self.written_to_queue, control));
    }
}

impl RecordingWorker {
    pub(crate) fn run(&self) -> io::Result<()> {
        let mut reader = RecordingFile::new(Arc::clone(&self.status), Arc::clone(&self.on_stopped));
        let mut frames_read = 0;
        loop {
            let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
            while pending.frames.is_empty() && pending.controls.is_empty() && !pending.closed {
                pending = self
                    .queue
                    .ready
                    .wait(pending)
                    .expect("recording lock poisoned");
            }
            if pending
                .controls
                .front()
                .is_some_and(|(after, _)| *after == frames_read)
            {
                let (_, control) = pending
                    .controls
                    .pop_front()
                    .expect("control at the current frame boundary");
                if matches!(control, RecordingControl::Start { .. }) {
                    // The solver waits for the start reply before sending frames.
                    pending.frames.reserve_exact(MAX_RECORDING_FRAMES);
                }
                drop(pending);
                reader.apply(control, &self.logs);
                if reader.writer.is_none() {
                    let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
                    if pending.controls.is_empty() && pending.frames.is_empty() {
                        pending.frames = VecDeque::new();
                    }
                }
            } else if let Some(frame) = pending.frames.pop_front() {
                frames_read += 1;
                drop(pending);
                reader.frame(&frame, &self.logs);
            } else {
                break;
            }
        }
        reader.error = None;
        reader.finish(&self.logs);
        if reader.active_path.take().is_some() {
            let mut status = self.status.lock().expect("BVH status lock poisoned");
            if status.active {
                status.active = false;
                status.generation += 1;
            }
        }
        reader.error.map_or(Ok(()), Err)
    }
}

pub(super) struct RecordingFile {
    writer: Option<BvhWriter<BufWriter<File>>>,
    active_path: Option<PathBuf>,
    pub(super) error: Option<io::Error>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
}

impl Default for RecordingFile {
    fn default() -> Self {
        Self::new(
            Arc::new(Mutex::new(BvhRecordingStatus::default())),
            Arc::new(|| {}),
        )
    }
}

fn open_create_new(path: &Path) -> io::Result<Option<File>> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(None),
        Err(error) => Err(error),
    }
}

pub(crate) fn open_unique_bvh_file(path: &Path) -> io::Result<(PathBuf, File)> {
    let is_dir_hint = path
        .to_str()
        .is_some_and(|raw| raw.ends_with('/') || raw.ends_with('\\'));
    if path.is_dir() || is_dir_hint {
        fs::create_dir_all(path)?;
        let stamp = format_utc_filename_stamp(SystemTime::now());
        let base = format!("bvh-recording-{stamp}");
        for suffix in 0u64.. {
            let file_name = if suffix == 0 {
                format!("{base}.bvh")
            } else {
                format!("{base}-{suffix}.bvh")
            };
            let candidate = path.join(file_name);
            if let Some(file) = open_create_new(&candidate)? {
                return Ok((candidate, file));
            }
        }
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "exhausted unique BVH filename attempts",
        ));
    }
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    if let Some(file) = open_create_new(path)? {
        return Ok((path.to_path_buf(), file));
    }
    let parent = path.parent();
    let stem = path
        .file_stem()
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| OsStr::new("recording"));
    let ext = path.extension();
    for suffix in 1u64.. {
        let mut file_name = OsString::from(stem);
        file_name.push(format!("-{suffix}"));
        if let Some(ext) = ext {
            file_name.push(".");
            file_name.push(ext);
        }
        let candidate = match parent {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join(file_name),
            _ => PathBuf::from(file_name),
        };
        if let Some(file) = open_create_new(&candidate)? {
            return Ok((candidate, file));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "exhausted unique BVH filename attempts",
    ))
}

impl RecordingFile {
    pub(super) fn new(
        status: Arc<Mutex<BvhRecordingStatus>>,
        on_stopped: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            writer: None,
            active_path: None,
            error: None,
            status,
            on_stopped,
        }
    }

    fn mark_stopped_with_error(&self, message: String) {
        {
            let mut status = self.status.lock().expect("BVH status lock poisoned");
            status.active = false;
            status.last_error = Some(message);
            status.generation += 1;
        }
        (self.on_stopped)();
    }

    pub(super) fn apply(&mut self, control: RecordingControl, logs: &ServerLogBuffer) {
        if matches!(control, RecordingControl::Stop) {
            self.error = None;
        }
        self.finish(logs);
        match control {
            RecordingControl::Start {
                path,
                proportions,
                reply,
            } => {
                self.error = None;
                let opened = open_unique_bvh_file(&path).and_then(|(output_path, file)| {
                    BvhWriter::new_with_t_pose(BufWriter::new(file), &proportions)
                        .map(|writer| (output_path, writer))
                });
                match opened {
                    Ok((output_path, writer)) => {
                        logs.info(
                            "bvh",
                            format!("Started BVH recording to {}", output_path.display()),
                        );
                        self.active_path = Some(output_path.clone());
                        self.writer = Some(writer);
                        {
                            let mut status = self.status.lock().expect("BVH status lock poisoned");
                            status.active = true;
                            status.path = Some(output_path.clone());
                            status.last_error = None;
                            status.generation += 1;
                        }
                        let _ = reply.send(Ok(output_path));
                    }
                    Err(error) => {
                        let msg = format!(
                            "Failed to start BVH recording at {}: {error}",
                            path.display()
                        );
                        logs.error("bvh", msg.as_str());
                        {
                            let mut status = self.status.lock().expect("BVH status lock poisoned");
                            status.active = false;
                            status.path = None;
                            status.last_error = Some(msg);
                            status.generation += 1;
                        }
                        let _ = reply.send(Err(error));
                    }
                }
            }
            RecordingControl::Overflow => {
                if self.active_path.take().is_some() {
                    let msg = "BVH writer could not keep up with the solver".to_string();
                    logs.warn(
                        "bvh",
                        "Stopped BVH recording early: writer buffer overflowed",
                    );
                    self.error
                        .get_or_insert_with(|| io::Error::other(msg.clone()));
                    self.mark_stopped_with_error(msg);
                }
            }
            RecordingControl::Stop => {
                if let Some(path) = self.active_path.take() {
                    logs.info("bvh", format!("Stopped BVH recording ({})", path.display()));
                    let mut status = self.status.lock().expect("BVH status lock poisoned");
                    if status.active {
                        status.active = false;
                        status.generation += 1;
                    }
                }
            }
        }
    }

    pub(super) fn frame(&mut self, frame: &PoseFrame, logs: &ServerLogBuffer) {
        if let Some(writer) = &mut self.writer
            && let Err(error) = writer.write_frame(frame)
        {
            let msg = format!("BVH write failed: {error}");
            logs.error("bvh", msg.as_str());
            self.error.get_or_insert(error);
            self.active_path = None;
            self.finish_inner(logs, false);
            self.mark_stopped_with_error(msg);
        }
    }

    pub(super) fn finish(&mut self, logs: &ServerLogBuffer) {
        self.finish_inner(logs, true);
    }

    fn finish_inner(&mut self, logs: &ServerLogBuffer, notify_on_err: bool) {
        if let Some(writer) = self.writer.take() {
            let result = writer.finish().and_then(|mut output| {
                output.flush()?;
                match output.get_ref().sync_data() {
                    Ok(()) => Ok(()),
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
                        ) =>
                    {
                        Ok(())
                    }
                    Err(error) => Err(error),
                }
            });
            if let Err(error) = result {
                let msg = format!("BVH finish failed: {error}");
                logs.error("bvh", msg.as_str());
                self.error.get_or_insert(error);
                if notify_on_err {
                    self.active_path = None;
                    self.mark_stopped_with_error(msg);
                }
            } else if notify_on_err {
                self.error = None;
            }
        }
    }
}

#[test]
fn bvh_recording_reserves_frames_before_start_reply_and_releases_after_stop() {
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseTime, ProfileEpoch, Revision};

    let (mut sink, worker) = recording_queue(
        Arc::new(ServerLogBuffer::default()),
        Arc::new(Mutex::new(BvhRecordingStatus::default())),
        Arc::new(|| {}),
    );
    let queue = Arc::clone(&sink.queue);
    let capacity = || queue.pending.lock().unwrap().frames.capacity();
    assert_eq!(capacity(), 0);
    let thread = std::thread::spawn(move || worker.run());
    let frame = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    let path = std::env::temp_dir().join("dangofbt-bvh-queue.bvh");
    let record = |sink: &mut RecordingSink| {
        let output = sink
            .start(path.clone(), SkeletonProportions::default())
            .unwrap();
        assert!(capacity() >= MAX_RECORDING_FRAMES);
        sink.frame(&frame);
        sink.stop();
        output
    };
    let first = record(&mut sink);
    let second = record(&mut sink);
    drop(sink);
    thread.join().unwrap().unwrap();
    assert_eq!(capacity(), 0);
    for output in [first, second] {
        let data = fs::read_to_string(&output).unwrap();
        fs::remove_file(output).unwrap();
        assert!(data.lines().any(|line| line.trim_end() == "Frames: 2"));
    }
}

#[test]
fn bvh_recording_throttles_high_rate_frames_to_125hz_and_preserves_t_pose() {
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseTime, ProfileEpoch, Revision};

    let (mut sink, worker) = recording_queue(
        Arc::new(ServerLogBuffer::default()),
        Arc::new(Mutex::new(BvhRecordingStatus::default())),
        Arc::new(|| {}),
    );
    let thread = std::thread::spawn(move || worker.run());
    let path = std::env::temp_dir().join(format!("dangofbt-bvh-125hz-{}.bvh", std::process::id()));
    let output = sink.start(path, SkeletonProportions::default()).unwrap();
    // Simulate 500 Hz (2 ms steps) over 0..=16 ms: should emit motion frames at 0, 8, 16 ms.
    for ms in (0..=16).step_by(2) {
        let frame = PoseFrame {
            sequence: ms / 2 + 1,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms))),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        sink.frame(&frame);
    }
    sink.stop();
    drop(sink);
    thread.join().unwrap().unwrap();

    let data = fs::read_to_string(&output).unwrap();
    fs::remove_file(output).unwrap();
    assert!(data.lines().any(|line| line.trim_end() == "Frames: 4"));
    assert!(
        data.lines()
            .any(|line| line.trim_end() == "Frame Time: 0.0080")
    );
}

#[test]
fn bvh_recording_sink_enforces_8ms_boundary_and_surfaces_backwards_timestamps() {
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseTime, ProfileEpoch, Revision};

    let make_frame = |seq: u64, ms: u64| PoseFrame {
        sequence: seq,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms))),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };

    // 7 ms is dropped while 8 ms is kept (T-pose + 100 ms + 108 ms => 3 frames).
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let (mut sink, worker) = recording_queue(
        Arc::new(ServerLogBuffer::default()),
        Arc::clone(&status),
        Arc::new(|| {}),
    );
    let thread = std::thread::spawn(move || worker.run());
    let path = std::env::temp_dir().join(format!("dangofbt-bvh-bound-{}.bvh", std::process::id()));
    let output = sink.start(path, SkeletonProportions::default()).unwrap();
    sink.frame(&make_frame(1, 100));
    sink.frame(&make_frame(2, 107));
    sink.frame(&make_frame(3, 108));
    sink.stop();

    // Backwards timestamp relative to the last enqueued frame (100 -> 108 -> 104) surfaces an error.
    let err_path =
        std::env::temp_dir().join(format!("dangofbt-bvh-back-{}.bvh", std::process::id()));
    let err_output = sink
        .start(err_path, SkeletonProportions::default())
        .unwrap();
    sink.frame(&make_frame(4, 100));
    sink.frame(&make_frame(5, 108));
    sink.frame(&make_frame(6, 104));
    sink.stop();
    drop(sink);
    thread.join().unwrap().unwrap();

    let data = fs::read_to_string(&output).unwrap();
    fs::remove_file(output).unwrap();
    assert!(data.lines().any(|line| line.trim_end() == "Frames: 3"));
    let _ = fs::remove_file(err_output);

    let snapshot = status.lock().unwrap();
    assert!(!snapshot.active);
    assert!(snapshot.last_error.is_some());
}

#[test]
fn bvh_recording_with_directory_path_creates_timestamped_file() {
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, ProfileEpoch, Revision};
    use std::time::Instant;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-dir-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let mut file = RecordingFile::new(Arc::clone(&status), Arc::new(|| {}));
    let logs = ServerLogBuffer::default();
    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.clone(),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    let output_path = rx.recv().unwrap().unwrap();
    assert!(file.error.is_none());
    assert!(status.lock().unwrap().active);
    let frame = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    file.frame(&frame, &logs);
    file.finish(&logs);
    assert!(file.error.is_none());

    let entries: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0], output_path);
    let name = entries[0].file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("bvh-recording-"));
    assert!(name.ends_with(".bvh"));
    let contents = fs::read_to_string(&entries[0]).unwrap();
    assert!(contents.starts_with("HIERARCHY"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn open_unique_bvh_file_never_overwrites_existing_files_or_same_second_dir_captures() {
    use std::time::Instant;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-unique-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let explicit = dir.join("capture.bvh");
    let (p0, mut f0) = open_unique_bvh_file(&explicit).unwrap();
    f0.write_all(b"first").unwrap();
    drop(f0);
    let (p1, mut f1) = open_unique_bvh_file(&explicit).unwrap();
    f1.write_all(b"second").unwrap();
    drop(f1);
    let (p2, mut f2) = open_unique_bvh_file(&explicit).unwrap();
    f2.write_all(b"third").unwrap();
    drop(f2);
    assert_eq!(p0, explicit);
    assert_eq!(p1, dir.join("capture-1.bvh"));
    assert_eq!(p2, dir.join("capture-2.bvh"));
    assert_eq!(fs::read(&p0).unwrap(), b"first");
    assert_eq!(fs::read(&p1).unwrap(), b"second");
    assert_eq!(fs::read(&p2).unwrap(), b"third");

    let (d0, _) = open_unique_bvh_file(&dir).unwrap();
    let (d1, _) = open_unique_bvh_file(&dir).unwrap();
    assert_ne!(d0, d1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_open_failure_rejects_start_without_marking_active() {
    use std::thread;
    use std::time::Instant;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-fail-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let blocker = dir.join("not-a-dir");
    fs::write(&blocker, b"file").unwrap();

    let logs = Arc::new(ServerLogBuffer::default());
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let (mut sink, worker) =
        recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
    let worker_thread = thread::spawn(move || worker.run());

    let err = sink
        .start(blocker.join("bad.bvh"), SkeletonProportions::default())
        .unwrap_err();
    assert!(!sink.active);
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.path.is_none());
    assert!(snap.last_error.is_some());
    assert!(snap.generation >= 1);
    drop(err);

    drop(sink);
    worker_thread.join().unwrap().unwrap();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_overflow_and_write_error_clear_active_and_invoke_callback() {
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, ProfileEpoch, Revision};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-err-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let logs = ServerLogBuffer::default();
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let stopped_calls = Arc::new(AtomicU64::new(0));
    let stopped_cb = {
        let stopped_calls = Arc::clone(&stopped_calls);
        Arc::new(move || {
            stopped_calls.fetch_add(1, Ordering::SeqCst);
        })
    };
    let mut file = RecordingFile::new(Arc::clone(&status), stopped_cb);
    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.join("overflow.bvh"),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    assert!(rx.recv().unwrap().is_ok());
    assert!(status.lock().unwrap().active);

    file.apply(RecordingControl::Overflow, &logs);
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());
    assert_eq!(stopped_calls.load(Ordering::SeqCst), 1);
    assert!(file.error.is_some());

    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.join("write-err.bvh"),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    assert!(rx.recv().unwrap().is_ok());
    assert!(file.error.is_none());
    assert!(status.lock().unwrap().last_error.is_none());

    let frame2 = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(20))),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    let frame1 = PoseFrame {
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(10))),
        ..frame2
    };
    file.frame(&frame2, &logs);
    assert!(file.error.is_none());
    file.frame(&frame1, &logs);
    assert!(file.error.is_some());
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());
    assert_eq!(stopped_calls.load(Ordering::SeqCst), 2);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_overflow_sets_status_error_yet_worker_shutdown_returns_ok() {
    use std::thread;
    use std::time::Instant;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-overflow-shutdown-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let logs = Arc::new(ServerLogBuffer::default());
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let (mut sink, worker) =
        recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
    let worker_thread = thread::spawn(move || worker.run());

    sink.start(dir.join("overflow.bvh"), SkeletonProportions::default())
        .unwrap();
    assert!(status.lock().unwrap().active);

    sink.control(RecordingControl::Overflow);
    sink.active = false;

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let snap = status.lock().unwrap().clone();
        if !snap.active && snap.last_error.is_some() {
            break;
        }
        assert!(Instant::now() < deadline, "timed out waiting for overflow");
        thread::sleep(Duration::from_millis(2));
    }

    drop(sink);
    worker_thread.join().unwrap().unwrap();
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());

    let _ = fs::remove_dir_all(&dir);
}
