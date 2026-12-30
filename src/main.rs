use std::{
    io::{self, Read},
    net::UdpSocket,
    thread,
};

const IP_ADDR_1: &str = "192.168.77.10:8080";
const IP_ADDR_2: &str = "192.168.77.11:8081";

fn main() {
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

    // if role == "listener" {
    //     src_ip = IP_ADDR_1.to_string();
    //     dest_ip = IP_ADDR_2.to_string();
    //     let socket = UdpSocket::bind(src_ip)
    //         .expect("ERROR: Error occurred in making connection. Please try again.");
    //     socket.connect(dest_ip).expect(
    //         "ERROR: Error occurred connecting to other user. Check connection and try again.",
    //     );
    //     let listener_socket = socket.try_clone().expect("ERROR: Error cloning socket");

    //     let handle = thread::spawn(move || {
    //         start_listener(listener_socket);
    //     });
    //     println!("Still here in main thread");
    //     socket
    //         .send("trying to send a message from main thread too".as_bytes())
    //         .unwrap();
    //     handle.join().unwrap();
    // } else if role == "sender" {
    //     src_ip = IP_ADDR_2.to_string();
    //     dest_ip = IP_ADDR_1.to_string();
    //     let socket = UdpSocket::bind(src_ip).unwrap();
    //     socket.connect(dest_ip).unwrap();
    //     let mut buffer: String = Default::default();
    //     loop {
    //         io::stdin().read_line(&mut buffer).unwrap();
    //         let message = buffer.clone();
    //         socket.send(message.as_bytes()).unwrap();
    //     }
    // };
}

fn start_listener(socket: UdpSocket) {
    let mut buf = [0; 255];

    println!("Listener started, about to wait for message");
    loop {
        match socket.recv(&mut buf) {
            Ok(size) => {
                println!(
                    "Message recieved: {}",
                    String::from_utf8_lossy(&buf[..size])
                );
            }
            Err(_) => {}
        }
    }
}

fn send_message(src_ip: String, dest_ip: String, message: String) {
    let socket = UdpSocket::bind(src_ip)
        .expect("ERROR: Error occurred in making connection. Please try again.");
    socket.connect(dest_ip).expect(
        "ERROR: Error occcurred connecting to other user. Check C onnection and try again.",
    );

    let message_packet = message.as_bytes();
    socket
        .send(message_packet)
        .expect("ERROR: Error occurred while attempting to send message. Please try again");

    println!("Message sent successfully");
}
