use tungstenite::{client, WebSocket};
use url::Url;
use log::info;
use std::net::TcpStream;
use socks::Socks5Stream;
use std::env;
use std::sync::{Arc, Once};
use anyhow::{Result, Context};

static INIT: Once = Once::new();

// Stream type: TlsStream<TcpStream>.
// We construct it manually to support SOCKS5 proxy and specific rustls version.
pub type TlsStream = rustls::StreamOwned<rustls::ClientConnection, TcpStream>;

pub fn connect_ws(url_str: &str) -> Result<(WebSocket<TlsStream>, tungstenite::handshake::client::Response)> {
    // Ensure default crypto provider is installed (using ring)
    INIT.call_once(|| {
        rustls::crypto::ring::default_provider().install_default().ok();
    });

    let url = Url::parse(url_str)?;
    let host = url.host_str().context("No host in URL")?;
    let port = url.port_or_known_default().unwrap_or(443);
    
    // 1. Establish TCP Connection (Direct or SOCKS5)
    let stream = if let Ok(proxy) = env::var("ALL_PROXY") {
        info!("Using proxy: {}", proxy);
        let proxy_url = Url::parse(&proxy)?;
        let proxy_host = proxy_url.host_str().context("No proxy host")?;
        let proxy_port = proxy_url.port().unwrap_or(1080);
        Socks5Stream::connect((proxy_host, proxy_port), (host, port))?.into_inner()
    } else {
        TcpStream::connect((host, port))?
    };

    // 2. TLS Handshake
    let mut root_store = rustls::RootCertStore::empty();
    let certs_result = rustls_native_certs::load_native_certs();
    for cert in certs_result.certs {
        root_store.add(cert).ok();
    }
    
    let config = rustls::ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    
    let server_name = rustls::pki_types::ServerName::try_from(host.to_string())?;
    let client_conn = rustls::ClientConnection::new(Arc::new(config), server_name)?;
    let tls_stream = rustls::StreamOwned::new(client_conn, stream);
    
    // 3. WebSocket Handshake
    let (socket, response) = client(url, tls_stream)?;
    
    Ok((socket, response))
}
