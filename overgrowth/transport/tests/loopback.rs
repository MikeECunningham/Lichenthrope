// SPDX-License-Identifier: Apache-2.0
use lichenthrope_transport::{Network, Peer, Purpose};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

const WAIT: Duration = Duration::from_secs(4);
fn until<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + WAIT;
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(Instant::now() < end, "timed out waiting for transport");
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn localhost() -> SocketAddr {
    ([127, 0, 0, 1], 0).into()
}
fn greeting() -> Vec<u8> {
    b"published".to_vec()
}
fn join(net: &mut Network, addr: SocketAddr, role: Purpose) -> Peer {
    let mut dial = net.connect(addr, role, WAIT).unwrap();
    until(|| dial.poll()).unwrap()
}

#[test]
fn browse_join_bidirectional_lanes_and_disconnect() {
    let mut host = Network::new().unwrap();
    let mut server = host.listen(localhost(), greeting).unwrap();
    let addr = server.local_addr().unwrap();
    let mut client = Network::new().unwrap();
    let mut probe = join(&mut client, addr, Purpose::Probe);
    assert_eq!(&until(|| probe.receive())[..], greeting());
    drop(probe);
    assert!(server.accept().is_none());
    let mut p = join(&mut client, addr, Purpose::Game);
    assert_eq!(&until(|| p.receive())[..], greeting());
    assert!(server.accept().is_none());
    assert!(p.send(b"first", true));
    let mut q = until(|| server.accept());
    assert_eq!(&until(|| q.receive())[..], b"first");
    for n in 1..50 {
        assert!(q.send(&[n; 100], true));
    }
    for n in 1..50 {
        assert_eq!(&until(|| p.receive())[..], &[n; 100]);
    }
    assert!(q.send(&[42; 4096], false));
    assert!(q.send(b"datagram", false));
    let mut sizes: Vec<_> = (0..2).map(|_| until(|| p.receive()).len()).collect();
    sizes.sort();
    assert_eq!(sizes, [8, 4096]);
    assert!(p.send(&vec![123; 512 * 1024], true));
    assert_eq!(until(|| q.receive()).len(), 512 * 1024);
    assert!(p.traffic().ping_ms >= 0);
    drop(server);
    assert!(q.send(b"last", true));
    assert_eq!(&until(|| p.receive())[..], b"last");
    q.close(1005);
    assert_eq!(until(|| p.reason()), (true, 1005));
}

#[test]
fn reserving_before_a_local_match_reopens_does_not_admit_guests() {
    let mut host = Network::new().unwrap();
    let mut server = host.reserve(localhost()).unwrap();
    let addr = server.local_addr().unwrap();
    let mut client = Network::new().unwrap();
    for role in [Purpose::Probe, Purpose::Game] {
        let mut refused = join(&mut client, addr, role);
        until(|| refused.reason());
        assert!(refused.receive().is_none());
        assert!(server.accept().is_none());
    }
    server.promote(greeting);
    let mut guest = join(&mut client, addr, Purpose::Game);
    assert_eq!(&until(|| guest.receive())[..], greeting());
    assert!(guest.send(b"ready", true));
    let mut peer = until(|| server.accept());
    assert_eq!(&until(|| peer.receive())[..], b"ready");
}

#[test]
fn prepared_host_rejects_wrong_token_and_promotes_without_rebinding() {
    let mut host = Network::new().unwrap();
    let mut client = Network::new().unwrap();
    let mut server = host.prepare(localhost(), b"key").unwrap();
    let addr = server.local_addr().unwrap();
    let mut refused = join(&mut client, addr, Purpose::Handoff(b"wrong".to_vec()));
    until(|| refused.reason());
    assert!(refused.receive().is_none());
    let mut probe = join(&mut client, addr, Purpose::Handoff(b"key".to_vec()));
    assert_eq!(&until(|| probe.receive())[..], b"ready");
    server.set_reply(b"commit");
    until(|| {
        probe
            .receive()
            .filter(|reply| reply == b"commit".as_slice())
    });
    server.promote(greeting);
    server.set_reply(b"hosting");
    assert_eq!(&until(|| probe.receive())[..], b"hosting");
    let mut too_late = join(&mut client, addr, Purpose::Handoff(b"key".to_vec()));
    until(|| too_late.reason());
    assert!(too_late.receive().is_none());
    let mut player = join(&mut client, addr, Purpose::Game);
    assert_eq!(&until(|| player.receive())[..], greeting());
    assert!(player.send(b"joined", true));
    let mut p = until(|| server.accept());
    assert_eq!(&until(|| p.receive())[..], b"joined");
    server.set_reply(b"joined");
    assert_eq!(&until(|| probe.receive())[..], b"joined");
    server.finish_handoff();
    until(|| probe.reason());
    assert!(p.send(b"still playing", true));
    assert_eq!(&until(|| player.receive())[..], b"still playing");
}

#[test]
fn a_new_key_cannot_replace_a_live_session_host() {
    let mut guest = Network::new().unwrap();
    let address = {
        let mut a = Network::new().unwrap();
        let server = a.listen(localhost(), greeting).unwrap();
        let addr = server.local_addr().unwrap();
        let mut p = join(&mut guest, addr, Purpose::Probe);
        assert_eq!(&until(|| p.receive())[..], greeting());
        addr
    };
    let mut b = Network::new().unwrap();
    let _new = b.listen(address, greeting).unwrap();
    let mut dial = guest.connect(address, Purpose::Game, WAIT).unwrap();
    assert!(until(|| dial.poll()).is_err());
}

#[test]
fn one_listener_accepts_both_ip_families_without_snapshot_starvation() {
    use lichenthrope_transport::Channel;
    let mut host = Network::new().unwrap();
    let mut server = host.listen("[::]:0".parse().unwrap(), greeting).unwrap();
    let port = server.local_addr().unwrap().port();
    let mut guest = Network::new().unwrap();
    for ip in ["127.0.0.1", "::1"] {
        let address = SocketAddr::new(ip.parse().unwrap(), port);
        let mut p = join(&mut guest, address, Purpose::Game);
        assert_eq!(&until(|| p.receive())[..], greeting());
        assert!(p.send(b"ready", true));
        let mut q = until(|| server.accept());
        assert_eq!(&until(|| q.receive())[..], b"ready");
        assert!(!q.send_on(&vec![1u8; 10000], Channel::Sound));
        assert!(q.send_on(b"sound", Channel::Sound));
        assert_eq!(&until(|| p.receive())[..], b"sound");
        let bulk = vec![2; 512 << 10];
        for _ in 0..48 {
            q.send(&bulk, false);
        }
        assert!(q.send(b"click", true));
        until(|| p.receive().filter(|bytes| bytes.as_ref() == b"click"));
    }
}

#[test]
fn quitting_host_notifies_guests_before_the_io_worker_stops() {
    // A graceful exit tears down the server and runtime on the same frame.
    // Keeping either alive here would mask a missing connection-close packet.
    let mut client = Network::new().unwrap();
    let mut host = Network::new().unwrap();
    let mut server = host.listen(localhost(), greeting).unwrap();
    let mut guest = join(&mut client, server.local_addr().unwrap(), Purpose::Game);
    assert_eq!(&until(|| guest.receive())[..], greeting());
    assert!(guest.send(b"ready", true));
    let mut p = until(|| server.accept());
    assert_eq!(&until(|| p.receive())[..], b"ready");
    p.close(2004);
    drop(p);
    drop(server);
    drop(host);
    assert_eq!(until(|| guest.reason()), (true, 2004));
}

#[test]
fn joining_during_a_campaign_receives_every_queued_object_in_order() {
    let mut server_net = Network::new().unwrap();
    let mut server = server_net.listen(localhost(), greeting).unwrap();
    let mut client_net = Network::new().unwrap();
    let mut client = join(&mut client_net, server.local_addr().unwrap(), Purpose::Game);
    let _ = until(|| client.receive());
    assert!(client.send(b"join", true));
    let mut host = until(|| server.accept());
    assert_eq!(until(|| host.receive()).as_ref(), b"join");
    // A fresh client initializes the scene before its main thread can
    // consume the initial states. Hundreds of KiB split into many small
    // reliable messages must fit as easily as one large editor update.
    const OBJECTS: u32 = 8_192;
    let mut payload = [0xa5; 80];
    for i in 0..OBJECTS {
        payload[..4].copy_from_slice(&i.to_le_bytes());
        assert!(host.send(&payload, true), "failed to queue object {i}");
    }
    for i in 0..OBJECTS {
        payload[..4].copy_from_slice(&i.to_le_bytes());
        assert_eq!(until(|| client.receive()).as_ref(), payload);
    }
    assert!(client.reason().is_none());
}

#[test]
fn match_stream_preserves_lobby_across_cancel_and_rematch() {
    use std::io::{Read, Write};
    let mut host = Network::new().unwrap();
    let mut server = host.listen(localhost(), greeting).unwrap();
    let mut client = Network::new().unwrap();
    let mut guest = join(&mut client, server.local_addr().unwrap(), Purpose::Game);
    assert_eq!(&until(|| guest.receive())[..], greeting());
    assert!(guest.send(b"first", true));
    let mut peer = until(|| server.accept());
    assert_eq!(&until(|| peer.receive())[..], b"first");
    assert!(guest.commands(false).unwrap().is_none());
    for i in 0..5 {
        let mut a = until(|| peer.commands(true).unwrap());
        a.write_all(&[i, 3]).unwrap();
        let mut b = until(|| guest.commands(false).unwrap());
        b.set_read_timeout(Some(WAIT));
        let mut buf = [0; 2];
        b.read_exact(&mut buf).unwrap();
        assert_eq!(buf, [i, 3]);
        let mut read = a.clone();
        let blocked = std::thread::spawn(move || read.read_exact(&mut [0; 1]));
        a.write_all(&[i + 1]).unwrap();
        b.read_exact(&mut buf[..1]).unwrap();
        assert_eq!(buf[0], i + 1);
        if i % 2 == 0 {
            a.cancel();
            assert!(blocked.join().unwrap().is_err());
        } else {
            b.write_all(b"a").unwrap();
            blocked.join().unwrap().unwrap();
        }
        assert!(peer.send(&[i, 4], true));
        assert_eq!(&until(|| guest.receive())[..], &[i, 4]);
    }
}
