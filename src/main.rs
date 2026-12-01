use std::collections::HashMap;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::io::{BufRead, BufReader, Read};
use anyhow::Result;

#[derive(Debug, Clone, thiserror::Error)]
enum LocalError {
    #[error("malformed first request line")]
    MalformedFirstLine(String),

    #[error("malformed header line")]
    MalformedHeaderLine(String),
}

#[derive(Default, Debug)]
struct HttpRequest {
    method: String,
    path: String,
    version: String,
    headers: HashMap<String, String>,
    body: String,
}

fn read_line(reader: &mut BufReader<&mut TcpStream>) -> Result<String> {
    let mut line = vec![];
    let mut tmp = [0; 1];
    loop {
        reader.read_until(b'\r', &mut line)?;
        reader.read(&mut tmp)?;
        if tmp[0] == b'\n' {
            line.pop();
            break
        }
    }
    Ok(String::from_utf8(line)?)
}

fn parse_first_line(s: &String, r: &mut HttpRequest) -> Result<()> {
    if
    let Some((method, s)) = s.split_once(' ') &&
    let Some((path, version)) = s.rsplit_once(' ') {
        r.method = method.to_owned();
        r.path = path.to_owned();
        r.version = version.to_owned();
        Ok(())
    } else {
        Err(LocalError::MalformedFirstLine(s.clone()).into())
    }
}

fn parse_header_line(s: &String) -> Result<(String, String)> {
    if let Some((key, value)) = s.split_once(": ") {
        Ok((key.to_lowercase().into(), value.into()))
    } else {
        Err(LocalError::MalformedHeaderLine(s.clone()).into())
    }
}

fn parse_request(s: &mut TcpStream) -> Result<HttpRequest> {
    let mut request: HttpRequest = Default::default();
    let mut reader = BufReader::new(s);
    for i in 0.. {
        let line = read_line(&mut reader)?;
        if i == 0 {
            parse_first_line(&line, &mut request)?;
        } else if line.is_empty() {
            return Ok(request)
        } else {
            let (key, value) = parse_header_line(&line)?;
            request.headers.insert(key, value);
        }
    }
    Ok(request)
}

fn main() -> Result<()> {
    let l = TcpListener::bind("127.0.0.1:0")?;
    println!("listening on http://{:?}", l.local_addr()?);
    loop {
        let (mut s, mut a) = l.accept()?;
        let request = parse_request(&mut s);
        println!("{request:#?}");
        s.shutdown(Shutdown::Both)?;
    }
}
