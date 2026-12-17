//! Bounded reliable topology history for independently paced bridge consumers.

use std::collections::VecDeque;
use std::num::NonZeroUsize;

use dangofbt_domain::Revision;
use dangofbt_state::BridgeTopology;

/// Position of one bridge in its topology log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopologyCursor(u64);

/// A topology change or explicit instruction to replace the bridge's local topology.
#[derive(Debug)]
pub enum TopologyRead<'a> {
    Transition(&'a BridgeTopology),
    /// At least one transition was overwritten; discard the bridge's cached topology.
    LagResyncRequired {
        /// Number of unread transitions overwritten before this resynchronization.
        missed: u64,
        latest: &'a BridgeTopology,
    },
}

/// Ordered transition ring. All records are retained until overwritten by newer transitions.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct BridgeTopologyLog {
    records: VecDeque<BridgeTopology>,
    capacity: usize,
    published: u64,
}

impl BridgeTopologyLog {
    pub(crate) fn validate_recording(&self, capacity: NonZeroUsize) -> Result<(), &'static str> {
        if self.capacity != capacity.get()
            || self.records.is_empty()
            || self.records.len() > self.capacity
            || self.published == u64::MAX
            || self.published + 1 < self.records.len() as u64
            || !self
                .records
                .iter()
                .map(|t| t.topology_revision)
                .is_sorted_by(|a, b| a < b)
            || self.latest().topology_revision.0 == u64::MAX
        {
            return Err("invalid topology history");
        }
        Ok(())
    }

    /// Preallocates capacity and installs the initial topology.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, initial: BridgeTopology) -> Self {
        let mut records = VecDeque::with_capacity(capacity.get());
        records.push_back(initial);
        Self {
            records,
            capacity: capacity.get(),
            published: 0,
        }
    }

    /// Appends an ordered transition, even if a later transition restores the former topology.
    ///
    /// # Panics
    /// Panics if the topology revision does not increase.
    pub fn publish(&mut self, topology: BridgeTopology) {
        assert!(
            topology.topology_revision > self.latest().topology_revision,
            "topology revision did not increase: {:?}",
            topology.topology_revision
        );
        if self.records.len() == self.capacity {
            self.records.pop_front();
        }
        self.records.push_back(topology);
        self.published += 1;
    }

    /// Returns the current baseline and a cursor for changes strictly after it.
    #[must_use]
    pub fn subscribe(&self) -> (&BridgeTopology, TopologyCursor) {
        (self.latest(), TopologyCursor(self.published))
    }

    /// Latest replacement snapshot (also used when setting up a new subscription).
    #[must_use]
    pub fn latest(&self) -> &BridgeTopology {
        self.records
            .back()
            .expect("topology log always contains the latest snapshot")
    }

    /// Returns the next transition, or reports lag and moves the cursor to the replacement snapshot.
    #[must_use]
    pub fn read(&self, cursor: &mut TopologyCursor) -> Option<TopologyRead<'_>> {
        if cursor.0 == self.published {
            return None;
        }
        let oldest = self.published - (self.records.len() as u64 - 1);
        let next = cursor.0 + 1;
        if next < oldest {
            *cursor = TopologyCursor(self.published);
            return Some(TopologyRead::LagResyncRequired {
                missed: oldest - next,
                latest: self.latest(),
            });
        }
        cursor.0 = next;
        Some(TopologyRead::Transition(
            &self.records[(next - oldest) as usize],
        ))
    }
}

/// Initial topology, before a transport has supplied any trackers.
pub(crate) fn empty_topology() -> BridgeTopology {
    BridgeTopology {
        topology_revision: Revision(0),
        active_routes: [0; dangofbt_domain::BONE_COUNT],
        driver_trackers: Box::new([]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{ActiveStatus, Bone, TrackerKey, TrackerStatus};

    fn topology(revision: u64, status: TrackerStatus) -> BridgeTopology {
        let mut topology = empty_topology();
        topology.topology_revision = Revision(revision);
        topology.active_routes[Bone::Head.index()] = u8::from(status.is_present());
        topology.driver_trackers = Box::new([(
            TrackerKey {
                slot: 0,
                generation: std::num::NonZeroU64::MIN,
            },
            Some(Bone::Head),
            status,
        )]);
        topology
    }

    #[test]
    fn preserves_disconnect_reconnect_and_resynchronizes_lagging_consumers() {
        let up = TrackerStatus::Active(ActiveStatus::Ok);
        let down = TrackerStatus::Disconnected;
        let mut log = BridgeTopologyLog::new(NonZeroUsize::new(2).unwrap(), topology(0, up));
        let (_, mut reader) = log.subscribe();
        let mut lagging = reader;
        log.publish(topology(1, down));
        log.publish(topology(2, up));
        for (revision, status) in [(1, down), (2, up)] {
            let Some(TopologyRead::Transition(next)) = log.read(&mut reader) else {
                panic!("expected topology transition {revision}");
            };
            assert_eq!(next.topology_revision, Revision(revision));
            assert_eq!(next.driver_trackers[0].2, status);
        }
        assert!(log.read(&mut reader).is_none());
        log.publish(topology(3, down));
        let Some(TopologyRead::LagResyncRequired { missed, latest }) = log.read(&mut lagging)
        else {
            panic!("expected an explicit lag notification");
        };
        assert_eq!(missed, 1);
        assert_eq!(latest.topology_revision, Revision(3));
        assert!(log.read(&mut lagging).is_none());
        log.publish(topology(4, up));
        assert!(matches!(
            log.read(&mut lagging),
            Some(TopologyRead::Transition(_))
        ));
    }
}
