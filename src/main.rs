use std::{io, net::UdpSocket, thread};

// These ip addresses and ports were manually assigned so that the two users can talk without internet or a DHCP server
// in order to focus on just communicating between devices on a network
const IP_ADDR_1: &str = "192.168.77.10:8080";
const IP_ADDR_2: &str = "192.168.77.11:8081";

fn main() {
    // the two hosts I used were a mac and windows computer, so that is how i resolved which ip they should use
    let user = std::env::args()
        .nth(1)
        .expect("Must specify if host is mac or a windows.")
        .to_ascii_lowercase();

    let src_ip: String;
    let dest_ip: String;

    if user == "mac" {
        src_ip = IP_ADDR_1.to_string();
        dest_ip = IP_ADDR_2.to_string();
    } else if user == "windows" {
        src_ip = IP_ADDR_2.to_string();
        dest_ip = IP_ADDR_1.to_string();
    } else {
        // if for whatever reason something fails we try the broadcast address
        src_ip = "0.0.0.0:1025".to_string();
        dest_ip = "0.0.0.0:1026".to_string();
    }

    // since we have reapeated calls over a loop to send() and recv() I chose to use the bind() and connect() interface
    // since the socket will only ever communicate with one other host
    let socket = UdpSocket::bind(src_ip).unwrap();
    socket.connect(dest_ip).unwrap();
    let thread_socket = socket.try_clone().unwrap();

    // we clone the socket and pass it to a separate thread so that we can listen for messages in the background and send a message whenever we want
    // this thread just continuously listens for any thing sent to it and prints to stdin in whatever was sent
    let thread_handle = thread::spawn(move || {
        let mut buf = [0; 255];

        loop {
            match thread_socket.recv(&mut buf) {
                Ok(size) => {
                    println!("{}", String::from_utf8_lossy(&buf[..size]));
                }
                Err(_) => {}
            }
        }
    });

    // the main thread will continuously wait for io events and whenever anything is written to stdin in it will send that to the other host
    let mut buffer: String = Default::default();
    io::stdin().read_line(&mut buffer).unwrap();

    loop {
        let message = buffer.clone();

        if message.to_lowercase() == "exit" {
            break;
            todo!("this doesnt work currently to end the chat");
        }
        socket.send(message.as_bytes()).unwrap();
    }
    thread_handle.join().unwrap();
}
