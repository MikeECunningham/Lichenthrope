// SPDX-License-Identifier: Apache-2.0
//! A Windows wildcard IPv6 listener is IPv6-only unless dual stack is
//! requested before bind. Some Winsock providers also lack the ancillary
//! packet options used by Quinn. Keep QUIC and the application protocol
//! identical on those providers, using ordinary single-datagram I/O.
use quinn::{
    AsyncUdpSocket, Endpoint, EndpointConfig, Runtime, ServerConfig, TokioRuntime, UdpPoller,
    udp::{RecvMeta, Transmit},
};
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    io::{self, IoSliceMut},
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll, ready},
};
use tokio::{io::ReadBuf, net::UdpSocket};

pub(super) fn endpoint(address: SocketAddr, server: Option<ServerConfig>) -> io::Result<Endpoint> {
    let raw = Socket::new(
        Domain::for_address(address),
        Type::DGRAM,
        Some(Protocol::UDP),
    )?;
    if server.is_some() && address.is_ipv6() && address.ip().is_unspecified() {
        raw.set_only_v6(false)?;
    }
    raw.set_nonblocking(true)?;
    raw.bind(&address.into())?;
    let runtime = Arc::new(TokioRuntime);
    let socket = match runtime.wrap_udp_socket(raw.try_clone()?.into()) {
        Ok(socket) => socket,
        Err(err)
            if err.kind() == io::ErrorKind::Unsupported
                || matches!(err.raw_os_error(), Some(10022 | 10042 | 10045 | 10047)) =>
        {
            eprintln!("UDP packet metadata unavailable ({err}), using basic QUIC socket");
            Arc::new(Datagrams(UdpSocket::from_std(raw.into())?))
        }
        Err(err) => return Err(err),
    };
    Endpoint::new_with_abstract_socket(EndpointConfig::default(), server, socket, runtime)
}

#[derive(Debug)]
struct Datagrams(UdpSocket);

impl AsyncUdpSocket for Datagrams {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Box::pin(Writable {
            socket: self,
            wake: None,
        })
    }
    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        // The default max_transmit_segments is one.
        let sent = self
            .0
            .try_send_to(transmit.contents, transmit.destination)?;
        if sent != transmit.contents.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        Ok(())
    }
    fn poll_recv(
        &self,
        cx: &mut Context<'_>,
        bufs: &mut [IoSliceMut<'_>],
        meta: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        let mut buf = ReadBuf::new(&mut bufs[0]);
        let addr = match ready!(self.0.poll_recv_from(cx, &mut buf)) {
            // A truncated datagram or an unreachable peer must not close
            // the shared endpoint for all other players.
            Err(err) if matches!(err.raw_os_error(), Some(10040 | 10054)) => {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            other => other?,
        };
        let len = buf.filled().len();
        meta[0] = RecvMeta {
            addr,
            len,
            stride: len,
            ..Default::default()
        };
        Poll::Ready(Ok(1))
    }
    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.local_addr()
    }
}

// Each connection needs its own waker. Tokio's single poll_send_ready
// slot would let players replace one another's notifications.
struct Writable {
    socket: Arc<Datagrams>,
    wake: Option<Pin<Box<dyn Future<Output = io::Result<()>> + Send + Sync>>>,
}
impl std::fmt::Debug for Writable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Writable").field(&self.socket).finish()
    }
}
impl UdpPoller for Writable {
    fn poll_writable(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        let wake = this.wake.get_or_insert_with(|| {
            let socket = this.socket.clone();
            Box::pin(async move { socket.0.writable().await })
        });
        let result = ready!(wake.as_mut().poll(cx));
        this.wake = None;
        Poll::Ready(result)
    }
}
