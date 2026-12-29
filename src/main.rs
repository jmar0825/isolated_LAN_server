use std::net::UdpSocket;

const IP_ADDR_1: &str = "192.168.77.11:8081";
const IP_ADDR_2: &str = "192.168.77.10:8080";

fn main() {
    let role = std::env::args()
        .nth(1)
        .expect("Must specify if host is a listener or a sender.")
        .to_ascii_lowercase();

    let src_ip: String;
    let dest_ip: String;

    if role == "listener" {
        src_ip = IP_ADDR_1.to_string();
        dest_ip = IP_ADDR_2.to_string();

        start_listener(src_ip, dest_ip);
    } else if role == "sender" {
        let message = std::env::args()
            .skip(2)
            .next()
            .unwrap_or("No message was specified".to_string());
        src_ip = IP_ADDR_2.to_string();
        dest_ip = IP_ADDR_1.to_string();
        send_message(src_ip, dest_ip, message);
    };
}

fn start_listener(src_ip: String, dest_ip: String) {
    let socket = UdpSocket::bind(src_ip)
        .expect("ERROR: Error occurred in making connection. Please try again.");
    socket
        .connect(dest_ip)
        .expect("ERROR: Error occurred connecting to other user. Check connection and try again.");

    let mut buf = [0; 255];

    match socket.recv(&mut buf) {
        Ok(size) => {
            println!(
                "Message: recieved: {}",
                String::from_utf8_lossy(&buf[..size])
            );
        }
        Err(_) => {}
    }
}

fn send_message(src_ip: String, dest_ip: String, message: String) {
    let socket = UdpSocket::bind(src_ip)
        .expect("ERROR: Error occurred in making connection. Please try again.");
    socket.connect(dest_ip).expect(
        "ERROR: Error occcurred connecting to other user. Check C onnection and try again.",
    );

    let message_packet = message.as_bytes();
    match socket.send(message_packet) {
        Ok(_) => {
            println!("Message successfully sent!");
        }
        Err(e) => {
            println!("Error occurred sending message : {e:#?}")
        }
    }
    // .expect("ERROR: Error occurred while attempting to send message. Please try again");
}
