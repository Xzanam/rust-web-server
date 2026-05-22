use std::net::{TcpListener, TcpStream};
use std::io::{BufReader, prelude::*};

fn handle_connection(mut stream: TcpStream) { 
    let reader  = BufReader::new( &stream);
    let http_request : Vec<_> = reader.lines()
                                                .map(|result| result.unwrap())
                                                .take_while(|line| !line.is_empty())
                                                .collect();

                                                let hello = "hello World";
    let  reponse = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", hello.len(), hello);
    stream.write_all(reponse.as_bytes()).unwrap();
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }

}
