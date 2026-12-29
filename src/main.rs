use std::net::UdpSocket;

const HOST_IP: &str = "192.168.42.11";

fn main() {
    let socket = UdpSocket::bind(HOST_IP.to_string());
}
