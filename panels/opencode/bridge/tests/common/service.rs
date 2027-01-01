//! A made-up service with a made-up model, on a port of this computer. What stands in the question says
//! how it answers. For the tests of the bridge and for the trial window.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

/// Gives its port. It lives as long as the program.
pub fn begin() -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || answer(stream));
        }
    });
    Ok(port)
}

fn answer(mut stream: TcpStream) {
    let Ok(other) = stream.try_clone() else { return };
    let mut reader = BufReader::new(other);
    let (mut length, mut line) = (0, String::new());
    while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
        if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = n.trim().parse().unwrap_or(0);
        }
        line.clear();
    }
    let mut body = vec![0; length];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    let body = String::from_utf8_lossy(&body);
    if let Some(at) = body.find("отказ ") {
        let status: String = body[at + "отказ ".len()..].chars().take(3).collect();
        let _ = write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: 2\r\n\r\n{{}}");
        return;
    }
    if body.contains("мрежа") {
        let said = concat!(
            r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"c","function":{"name":"read","arguments":"{\"path\":\"//host/x\"}"}}]},"finish_reason":"tool_calls"}]}"#,
            "\n\ndata: {\"choices\":[],\"usage\":{\"prompt_tokens\":12000,\"completion_tokens\":900}}\n\ndata: [DONE]\n\n"
        );
        let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{said}", said.len());
        return;
    }
    if body.contains("бавно") {
        thread::sleep(Duration::from_secs(20));
    }
    let usage = if body.contains("без брой") {
        ""
    } else {
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":12000,\"completion_tokens\":900}}\n\n"
    };
    let said = format!(
        "data: {{\"choices\":[{{\"delta\":{{\"content\":\"да\"}}}}]}}\n\n{usage}data: [DONE]\n\n"
    );
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{said}", said.len());
}
