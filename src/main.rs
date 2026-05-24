use std::io::{BufReader, prelude::*};
use std::net::{TcpListener, TcpStream};

use web_server::ThreadPool;

fn handle_connection(mut stream: TcpStream) {
    let reader = BufReader::new(&stream);
    let http_request: String = reader.lines().next().unwrap().unwrap();

    let (status, file_name) = match &http_request[..] {
        "GET / HTTP/1.1" => (
            "HTTP/1.1 200 OK",
            "hello.html", 
        ),
        "GET /sleep HTTP/1.1" => {
            std::thread::sleep(std::time::Duration::from_secs(5));
            (
                "HTTP/1.1 200 OK",
                "hello.html", 
            )
        },

        _ => (
            "HTTP/1.1 404 NOT FOUND",
            "404.html",
        ),
    };
    let contents = std::fs::read_to_string(file_name).unwrap();

    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status,
        contents.len(),
        contents
    );
    stream.write_all(response.as_bytes()).unwrap();
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);
    for stream in listener.incoming().take(2) {

        let stream = stream.unwrap();
        pool.execute(||  handle_connection(stream));

    }
}