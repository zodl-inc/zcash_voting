use std::{
    net::{SocketAddr, TcpListener},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use rustls::{server::Acceptor, NamedGroup};
use zcash_voting::{lwd::open_channel, HelperTransport, HyperTransport};

const CLIENT_HELLO_TIMEOUT: Duration = Duration::from_secs(10);

/// Loopback TLS endpoint that reads the ClientHello of one connection and then
/// closes it, so a test sees what a client offers without a certificate.
struct ClientHelloEndpoint {
    address: SocketAddr,
    named_groups: Receiver<Vec<NamedGroup>>,
}

impl ClientHelloEndpoint {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (sender, named_groups) = mpsc::channel();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(CLIENT_HELLO_TIMEOUT)).unwrap();
            let mut acceptor = Acceptor::default();
            let accepted = loop {
                assert_ne!(acceptor.read_tls(&mut stream).unwrap(), 0);
                if let Some(accepted) = acceptor.accept().ok().unwrap() {
                    break accepted;
                }
            };
            let offered = accepted.client_hello().named_groups().unwrap().to_vec();
            sender.send(offered).unwrap();
        });
        Self {
            address,
            named_groups,
        }
    }

    fn url(&self) -> String {
        format!("https://{}", self.address)
    }

    fn named_groups(self) -> Vec<NamedGroup> {
        self.named_groups
            .recv_timeout(CLIENT_HELLO_TIMEOUT)
            .expect("the client sends a ClientHello")
    }
}

/// Key exchange groups that `transport` offers to an HTTPS server.
pub async fn groups_offered_by_transport(transport: &HyperTransport) -> Vec<NamedGroup> {
    let endpoint = ClientHelloEndpoint::start();
    let response = HelperTransport::get(transport, &endpoint.url(), CLIENT_HELLO_TIMEOUT).await;
    assert!(
        response.is_err(),
        "the endpoint never completes a handshake"
    );
    endpoint.named_groups()
}

/// Key exchange groups that the lightwalletd dialer offers to an HTTPS server.
pub async fn groups_offered_by_lightwalletd_channel() -> Vec<NamedGroup> {
    let endpoint = ClientHelloEndpoint::start();
    let channel = open_channel(&endpoint.url()).await;
    assert!(channel.is_err(), "the endpoint never completes a handshake");
    endpoint.named_groups()
}
