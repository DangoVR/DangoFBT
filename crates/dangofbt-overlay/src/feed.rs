use std::io::{self, BufRead};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use crate::{EXPIRES, Update};

/// The renderer may still be opening the device when a retry or cancellation arrives.
pub(super) struct Feed {
    current: Arc<Update>,
    received: Instant,
    pub(super) changed: Instant,
}

impl Feed {
    fn accept(&mut self, next: Update, now: Instant) -> bool {
        if next.revision < self.current.revision {
            return false;
        }
        if next.revision == self.current.revision {
            if next.attempt == self.current.attempt && next.panel == self.current.panel {
                self.received = now;
            }
            return false;
        }
        self.current = Arc::new(next);
        self.changed = now;
        self.received = now;
        true
    }

    pub(super) fn latest(&self, now: Instant) -> Option<&Arc<Update>> {
        (now.duration_since(self.received) < EXPIRES).then_some(&self.current)
    }
}

fn decode(line: io::Result<String>) -> io::Result<Update> {
    let line = line?;
    serde_json::from_str(&line).map_err(io::Error::other)
}

pub(super) type Subscription = Arc<Mutex<Option<Feed>>>;

pub(super) fn subscribe(input: impl BufRead + Send + 'static) -> io::Result<Subscription> {
    let mut lines = input.lines().map(decode);
    let current = lines.next().ok_or(io::ErrorKind::UnexpectedEof)??;
    let now = Instant::now();
    let feed = Arc::new(Mutex::new(Some(Feed {
        current: Arc::new(current),
        received: now,
        changed: now,
    })));
    let writer = Arc::clone(&feed);
    let renderer = thread::current();
    thread::Builder::new()
        .name("overlay-input".into())
        .spawn(move || {
            for update in lines {
                let Ok(update) = update else { break };
                if writer
                    .lock()
                    .expect("overlay input lock")
                    .as_mut()
                    .expect("single writer")
                    .accept(update, Instant::now())
                {
                    renderer.unpark();
                }
            }
            *writer.lock().expect("overlay input lock") = None;
            renderer.unpark();
        })?;
    Ok(feed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HEARTBEAT, Panel, Prompt};

    fn start(now: Instant) -> Feed {
        Feed {
            current: Arc::new(Update {
                attempt: 4,
                revision: 1,
                panel: Panel {
                    prompt: Prompt {
                        title: "Hold still".into(),
                        detail: String::new(),
                    },
                    ..Panel::default()
                },
            }),
            received: now,
            changed: now,
        }
    }

    #[test]
    fn revisions_order_measurement_changes_across_attempts() {
        let now = Instant::now();
        let mut feed = start(now);
        let first = (*feed.current).clone();
        let mut next = first.clone();
        next.revision = 3;
        next.panel.prompt.title = "抬起脚跟".into();
        assert!(feed.accept(next, now));
        assert!(!feed.accept(first.clone(), now + HEARTBEAT));
        assert_eq!(
            feed.latest(now + HEARTBEAT).unwrap().panel.prompt.title,
            "抬起脚跟"
        );
        let mut home = Update {
            attempt: 0,
            revision: 3,
            ..first
        };
        assert!(!feed.accept(home.clone(), now + HEARTBEAT));
        home.revision += 1;
        assert!(feed.accept(home, now));
        assert_eq!(
            feed.latest(now + HEARTBEAT).unwrap().panel.prompt.title,
            "Hold still"
        );
        assert!(feed.latest(now + EXPIRES).is_none());
    }

    #[test]
    fn lost_parent_or_broken_stream_clears_the_prompt() {
        use std::io::Cursor;
        use std::time::Duration;

        let mut line = serde_json::to_vec(start(Instant::now()).current.as_ref()).unwrap();
        line.push(b'\n');
        for tail in [b"".as_slice(), b"{invalid}\n"] {
            let feed = subscribe(Cursor::new([&line[..], tail].concat())).unwrap();
            let deadline = Instant::now() + Duration::from_secs(1);
            while feed.lock().unwrap().is_some() {
                assert!(
                    Instant::now() < deadline,
                    "lost host left the last cue visible"
                );
                thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
            }
        }
    }

    #[test]
    fn heartbeat_extends_visibility_without_redrawing() {
        let now = Instant::now();
        let mut feed = start(now);
        assert!(!feed.accept((*feed.current).clone(), now + HEARTBEAT));
        assert_eq!(feed.changed, now);
        assert!(feed.latest(now + EXPIRES).is_some());
        assert!(feed.latest(now + HEARTBEAT + EXPIRES).is_none());
    }
}
