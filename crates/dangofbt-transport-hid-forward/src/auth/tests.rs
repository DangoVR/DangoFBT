use super::*;
use std::sync::atomic::Ordering;

/// Synthetic channel bindings exercise consent independent of QUIC timers.
/// Real TLS exporter agreement is covered by the two-endpoint tests.
fn binding(peer: u8, session: u8) -> Binding {
    Binding {
        peer: [peer; 32],
        sas: format!("{:08X}", u32::from(peer)),
        relay: [session; 32],
        host: [session + 1; 32],
        reconnect: [session + 2; 32],
    }
}

fn service(mode: Mode) -> Arc<Forwarding> {
    // None of these refused handshakes can create an identity or persist a key.
    let svc = Arc::new(Forwarding::load(
        &std::env::temp_dir().join(encode(&random::<12>().unwrap())),
    ));
    svc.lock().config.mode = mode;
    svc
}

fn hello(token: Option<[u8; 32]>) -> Frame {
    Frame::Hello {
        name: "Test".to_owned(),
        proof: token,
    }
}

#[test]
fn pending_limit_rate_and_wall_clock_expiry_are_independent_of_heartbeats() {
    let svc = service(Mode::Host);
    let now = Instant::now();
    let mut admissions = Admissions::default();
    let start = |peer| {
        Auth::start(svc.clone(), 0, binding(peer, 20), now)
            .unwrap()
            .0
    };
    let mut sessions = Vec::new();
    for peer in 0..4 {
        let mut auth = start(peer);
        let response = auth.receive(hello(None), now, &mut admissions).unwrap();
        assert!(matches!(
            response,
            Some(Frame::Result {
                status: AuthStatus::PendingSas,
                ..
            })
        ));
        assert!(!auth.ready());
        sessions.push(auth);
    }
    assert_eq!(svc.status().pending.len(), 4);
    assert!(start(5).receive(hello(None), now, &mut admissions).is_err());
    sessions.pop();
    assert!(start(3).receive(hello(None), now, &mut admissions).is_err());
    let mut replacement = start(3);
    replacement
        .receive(hello(None), now + RATE, &mut admissions)
        .unwrap();
    let mut auth = sessions.remove(0);
    for seconds in 1..60 {
        assert!(
            auth.poll(now + Duration::from_secs(seconds))
                .unwrap()
                .is_none()
        );
    }
    assert!(auth.poll(now + EXPIRY).is_err());
    assert!(
        auth.receive(Frame::Confirm(true), now + EXPIRY, &mut admissions)
            .is_err()
    );
    drop((sessions, auth, replacement));
    assert!(svc.status().pending.is_empty());
    assert!(svc.status().peers.is_empty());
}

#[test]
fn each_proof_is_specific_to_the_session_and_direction() {
    let svc = service(Mode::Host);
    let key = [42; 16];
    svc.lock().config.secret = Some(encode(&key));
    let now = Instant::now();
    let mut admissions = Admissions::default();
    let channel = binding(9, 10);
    let previous = binding(9, 17);
    for input in [channel.host, previous.relay] {
        let (mut auth, _) = Auth::start(svc.clone(), 0, binding(9, 10), now).unwrap();
        assert!(
            auth.receive(hello(Some(proof(&key, &input))), now, &mut admissions)
                .is_err()
        );
        assert!(!auth.ready());
        assert!(svc.status().peers.is_empty());
        assert!(svc.status().pending.is_empty());
        assert!(svc.status().pairing_available);
    }
    let relay = service(Mode::Relay);
    relay.lock().pairing = Some(Pairing { host: [8; 32], key });
    assert!(Auth::start(relay.clone(), 0, binding(7, 10), now).is_err());
    for input in [channel.relay, previous.host] {
        let (mut auth, _) = Auth::start(relay.clone(), 0, binding(8, 10), now).unwrap();
        let result = Frame::Result {
            status: AuthStatus::Ok,
            name: "Host".into(),
            proof: Some(proof(&key, &input)),
        };
        assert!(auth.receive(result, now, &mut admissions).is_err());
        assert!(relay.status().peers.is_empty());
        assert!(relay.status().pending.is_empty());
    }
}

#[test]
fn pending_sessions_cannot_send_devices_or_restore_trust_after_a_switch() {
    let svc = service(Mode::Host);
    let mut admissions = Admissions::default();
    let now = Instant::now();
    let (mut auth, _) = Auth::start(svc.clone(), 0, binding(9, 10), now).unwrap();
    assert!(
        auth.receive(
            Frame::Out {
                seq: 1,
                bytes: [0; 64]
            },
            now,
            &mut admissions
        )
        .is_err()
    );
    auth.receive(hello(None), now, &mut admissions).unwrap();
    assert!(
        auth.receive(
            Frame::Mode(dangofbt_protocol::hid::HidProtocolVersion::V3),
            now,
            &mut admissions
        )
        .is_err()
    );
    let id = &svc.status().pending[0].id;
    svc.confirm(id, true).unwrap();
    svc.revision.fetch_add(1, Ordering::AcqRel);
    assert!(
        auth.receive(Frame::Confirm(true), now, &mut admissions)
            .is_err()
    );
    assert!(svc.status().peers.is_empty());
}
