#![allow(missing_docs)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::pedantic)]
#![allow(clippy::nursery)]
#![allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#![allow(dead_code)]
#![allow(clippy::duplicate_mod)]
#![allow(unused_imports)]

#[test]
fn proxy_serve_mode_starts_listener_process() {
    let exe = env!("CARGO_BIN_EXE_ezr-proxy");
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("probe bind");
    let port = probe.local_addr().expect("port").port();
    drop(probe);

    let mut child = std::process::Command::new(exe)
        .args([
            "serve",
            "--port",
            &port.to_string(),
            "--name",
            "hardening-t",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn ezr-proxy");

    std::thread::sleep(std::time::Duration::from_millis(600));
    let alive = child.try_wait().expect("try_wait").is_none();
    assert!(
        alive,
        "serve 模式 600ms 后进程必须仍存活（空转/usage 退出即变异）"
    );
    let conn = std::net::TcpStream::connect(("127.0.0.1", port));
    assert!(conn.is_ok(), "监听端口必须可连接");
    let _ = child.kill();
    let _ = child.wait();
}

fn spawn_serve(port: u16, extra: &[&str]) -> std::process::Child {
    let exe = env!("CARGO_BIN_EXE_ezr-proxy");
    let mut args = vec![
        "serve".to_string(),
        "--port".to_string(),
        port.to_string(),
        "--name".to_string(),
        "hardening-t".to_string(),
    ];
    args.extend(extra.iter().map(|s| s.to_string()));
    std::process::Command::new(exe)
        .args(&args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn ezr-proxy")
}

#[test]
fn socks5_serve_replies_userpass_method() {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("probe bind");
    let port = probe.local_addr().expect("port").port();
    drop(probe);
    let mut child = spawn_serve(
        port,
        &["--scheme", "socks5", "--user", "u1", "--password", "p1"],
    );
    std::thread::sleep(std::time::Duration::from_millis(600));
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect socks5");
    s.set_read_timeout(Some(std::time::Duration::from_secs(3)))
        .expect("rto");
    use std::io::Write as _;
    s.write_all(&[0x05, 0x01, 0x02]).expect("greeting");
    let mut reply = [0u8; 2];
    let n = std::io::Read::read(&mut s, &mut reply).expect("read method reply");
    assert!(
        n == 2 && reply[0] == 0x05 && reply[1] == 0x02,
        "socks5 问候应答 userpass 方法（5 02），实际 {reply:?} n={n}（PlainHttp 误臂回 400 文本或关连）"
    );
    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn socks5_serve_without_password_exits_2() {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("probe bind");
    let port = probe.local_addr().expect("port").port();
    drop(probe);
    let mut child = spawn_serve(port, &["--scheme", "socks5", "--user", "u1"]);
    std::thread::sleep(std::time::Duration::from_millis(900));
    let st = child.try_wait().expect("try_wait");
    assert!(
        matches!(st, Some(c) if c.code() == Some(2)),
        "socks5 缺 --password 必须 exit 2（实得 {st:?}；守卫 || 误 && 时进程存活）"
    );
    let _ = child.kill();
    let _ = child.wait();
}

#[derive(Debug)]
struct NoVerify;

impl rustls::client::danger::ServerCertVerifier for NoVerify {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        vec![
            rustls::SignatureScheme::RSA_PKCS1_SHA256,
            rustls::SignatureScheme::RSA_PSS_SHA256,
            rustls::SignatureScheme::ECDSA_NISTP256_SHA256,
        ]
    }
}

#[tokio::test]
async fn https_serve_completes_tls_handshake() {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("probe bind");
    let port = probe.local_addr().expect("port").port();
    drop(probe);
    let mut child = spawn_serve(
        port,
        &["--scheme", "https", "--user", "u1", "--password", "p1"],
    );
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    let cfg = rustls::ClientConfig::builder_with_provider(
        rustls::crypto::ring::default_provider().into(),
    )
    .with_protocol_versions(&[&rustls::version::TLS13])
    .expect("versions")
    .dangerous()
    .with_custom_certificate_verifier(std::sync::Arc::new(NoVerify))
    .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(cfg));
    let s = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect https");
    let domain =
        rustls::pki_types::ServerName::try_from("localhost".to_string()).expect("server name");
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        connector.connect(domain, s),
    )
    .await
    .expect("TLS 握手 5s 内必须完成（PlainHttp 误臂将以 HTTP 语义读 ClientHello 而挂起）")
    .expect("TLS 握手必须成功（https 模式）");
    let _ = child.kill();
    let _ = child.wait();
}
