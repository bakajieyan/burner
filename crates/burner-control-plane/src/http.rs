use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

const MAX_HEADER: usize = 16 * 1024;
const MAX_BODY: usize = 1024 * 1024;

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: BTreeMap<String, String>,
    pub bearer: Option<String>,
    pub body: String,
}

pub struct Response {
    pub status: u16,
    pub body: Value,
}

pub fn ok(body: Value) -> Response {
    Response { status: 200, body }
}

pub fn err(status: u16, message: &str) -> Response {
    Response {
        status,
        body: json!({"error": message}),
    }
}

pub fn rejection(error: &str) -> Response {
    let status = if error.contains("too large") {
        413
    } else {
        400
    };
    err(status, error)
}

#[derive(Default)]
struct Headers {
    content_length: usize,
    bearer: Option<String>,
}

impl Headers {
    fn parse<'a>(lines: impl Iterator<Item = &'a str>) -> Result<Headers, String> {
        let mut headers = Headers::default();
        for (name, value) in lines.filter_map(|line| line.split_once(':')) {
            headers.apply(name.trim(), value.trim())?;
        }
        Ok(headers)
    }

    fn apply(&mut self, name: &str, value: &str) -> Result<(), String> {
        match name.to_ascii_lowercase().as_str() {
            "content-length" => {
                self.content_length = value.parse().map_err(|_| "bad content-length")?
            }
            "authorization" => self.bearer = value.strip_prefix("Bearer ").map(str::to_string),
            _ => {}
        }
        Ok(())
    }
}

fn read_head_line(reader: &mut impl BufRead, head: &mut String) -> Result<bool, String> {
    let mut line = String::new();
    let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
    head.push_str(&line);
    if head.len() > MAX_HEADER {
        return Err("headers too large".into());
    }
    Ok(n == 0 || line == "\r\n" || line == "\n")
}

fn parse_query(query: &str) -> BTreeMap<String, String> {
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

pub fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut head = String::new();
    while !read_head_line(&mut reader, &mut head)? {}
    let mut lines = head.lines();
    let request_line = lines.next().ok_or("empty request")?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or("missing method")?.to_string();
    let target = parts.next().ok_or("missing path")?.to_string();
    let headers = Headers::parse(lines)?;
    if headers.content_length > MAX_BODY {
        return Err("body too large".into());
    }
    let mut body = vec![0u8; headers.content_length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    Ok(Request {
        method,
        path: path.to_string(),
        query: parse_query(query),
        bearer: headers.bearer,
        body: String::from_utf8(body).map_err(|_| "body is not UTF-8")?,
    })
}

pub fn write_response(stream: &mut TcpStream, resp: &Response) {
    let reason = match resp.status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        422 => "Unprocessable Entity",
        423 => "Locked",
        _ => "Error",
    };
    let body = resp.body.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        resp.status,
        body.len()
    );
    let _ = stream.flush();
}
