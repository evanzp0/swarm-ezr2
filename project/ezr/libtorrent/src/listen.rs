use socket2::{Domain, Socket, Type};

#[must_use]
pub fn bind_tcp_v6_only(port: u16) -> Option<std::net::TcpListener> {
    let sock = Socket::new(Domain::IPV6, Type::STREAM, None).ok()?;
    sock.set_only_v6(true).ok()?;
    sock.bind(&std::net::SocketAddr::from(([0u8; 16], port)).into())
        .ok()?;
    sock.listen(128).ok()?;
    Some(sock.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_tcp_v6_only_coexists_with_v4_same_port() {
        let v4 = std::net::TcpListener::bind(("0.0.0.0", 0)).expect("v4 绑定");
        let port = v4.local_addr().expect("v4 本地").port();
        let v6 = bind_tcp_v6_only(port).expect("同端口 v6 TCP 绑定成功");
        assert!(v6.local_addr().expect("v6 本地").is_ipv6());
        assert_eq!(v6.local_addr().expect("v6 本地").port(), port);
    }

    #[test]
    fn bind_tcp_v6_only_rejects_v4_clients() {
        let holder = std::net::TcpListener::bind(("0.0.0.0", 0)).expect("占位绑定");
        let port = holder.local_addr().expect("占位本地").port();
        drop(holder);
        bind_tcp_v6_only(port).expect("v6 绑定");
        let refused = std::net::TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127u8, 0, 0, 1], port)),
            std::time::Duration::from_secs(3),
        );
        assert!(refused.is_err(), "V6ONLY TCP 监听必须拒绝 v4 客户端");
    }

    #[test]
    fn bind_tcp_v6_only_returns_none_when_port_taken() {
        let holder = std::net::TcpListener::bind(("::", 0)).expect("v6 占位绑定");
        let port = holder.local_addr().expect("占位本地").port();
        assert!(bind_tcp_v6_only(port).is_none(), "端口被占返回 None");
    }
}
