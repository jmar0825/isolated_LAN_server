use local_ip_address::{list_afinet_netifas, local_ip};
use std::{io, net::UdpSocket, thread};

const IP_ADDR_1: &str = "192.168.77.10:8080";
const IP_ADDR_2: &str = "192.168.77.11:8081";

fn main() {
    // let network_interfaces = list_afinet_netifas().unwrap();
    // for (name, ip) in network_interfaces {
    //     println!("name: {name}, ip: {ip}");
    // }
    let my_ip = local_ip().unwrap();
    println!("{my_ip}");
    let role = std::env::args()
        .nth(1)
        .expect("Must specify if host is mac or a windows.")
        .to_ascii_lowercase();

    let src_ip: String;
    let dest_ip: String;

    if role == "mac" {
        src_ip = IP_ADDR_1.to_string();
        dest_ip = IP_ADDR_2.to_string();
    } else if role == "windows" {
        src_ip = IP_ADDR_2.to_string();
        dest_ip = IP_ADDR_1.to_string();
    } else {
        src_ip = "0.0.0.0:1025".to_string();
        dest_ip = "0.0.0.0:1026".to_string();
    }

    let socket = UdpSocket::bind(src_ip).unwrap();
    socket.connect(dest_ip).unwrap();
    let thread_socket = socket.try_clone().unwrap();

    let thread_handle = thread::spawn(move || {
        let mut buf = [0; 255];

        loop {
            match thread_socket.recv(&mut buf) {
                Ok(size) => {
                    println!(
                        "Message recieved: {}",
                        String::from_utf8_lossy(&buf[..size])
                    );
                }
                Err(_) => {}
            }
        }
    });

    let mut buffer: String = Default::default();

    loop {
        io::stdin().read_line(&mut buffer).unwrap();
        let message = buffer.clone();
        if message.to_lowercase() == "exit" {
            break;
        }
        socket.send(message.as_bytes()).unwrap();
    }
    thread_handle.join().unwrap();
}
