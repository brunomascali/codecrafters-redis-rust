#![allow(unused_imports)]
use std::{
    collections::HashMap,
    env::VarError,
    io::{self, Read, Write},
    net::SocketAddr,
    rc::Rc,
    sync::{Arc, Mutex, RwLock, mpsc},
    thread,
    time::Duration,
};

use mio::{Events, Interest, Poll, Token, net::TcpStream};
use mio::{event::Event, net::TcpListener};
use nom::AsBytes;

use crate::{
    engine::{Engine, Value::List},
    request::{Encode, Request},
    resp::parse,
};

pub mod engine;
pub mod request;
pub mod resp;

fn main() -> Result<(), io::Error> {
    let mut poll = Poll::new().unwrap();
    let addr: SocketAddr = "127.0.0.1:6379".parse().unwrap();
    let mut listener = TcpListener::bind(addr).unwrap();
    const SERVER: Token = Token(0);
    let mut next = 1;
    let mut engine = Engine::new();

    let mut events = &mut Events::with_capacity(1024);

    let mut connections: HashMap<Token, TcpStream> = HashMap::new();

    poll.registry()
        .register(&mut listener, SERVER, Interest::READABLE)
        .unwrap();

    loop {
        poll.poll(&mut events, Some(Duration::from_millis(500)))
            .unwrap();

        for event in events.iter() {
            match event.token() {
                SERVER => loop {
                    match listener.accept() {
                        Ok((mut conn, _addr)) => {
                            let token = Token(next);
                            next += 1;
                            poll.registry()
                                .register(&mut conn, token, Interest::READABLE)?;
                            connections.insert(token, conn);
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                        Err(e) => return Err(e),
                    }
                },
                token => {
                    if let Some(conn) = connections.get_mut(&token) {
                        let mut closed = false;
                        let mut buf = [0u8; 512];
                        loop {
                            match conn.read(&mut buf) {
                                Ok(0) => {
                                    closed = true;
                                    break;
                                }
                                Ok(_n) => {
                                    let input = str::from_utf8(buf.as_bytes()).unwrap();
                                    let (_input, resp) = parse(&input).unwrap();
                                    let request = Request::from_resp(&resp);
                                    if let Some(req) = request {
                                        match req.clone() {
                                            Request::Set(var, value) => {
                                                engine.set(var, value);
                                            }
                                            Request::SetExpiry(var, value, expiry) => {
                                                engine.set_with_expiry(var, value, expiry);
                                            }
                                            Request::RPush(key, values) => {
                                                for value in values {
                                                    engine.rpush(key.clone(), value);
                                                }
                                            }
                                            Request::LPush(key, values) => {
                                                for value in values {
                                                    engine.lpush(key.clone(), value);
                                                }
                                            }
                                            Request::LPop(key) => {
                                                engine.pop(&key);
                                            }
                                            _ => {}
                                        }
                                        req.encode(conn, &mut engine)?;
                                    } else {
                                        println!("Error during parsing");
                                        break;
                                    }
                                }
                                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                                Err(_) => {
                                    closed = true;
                                    break;
                                }
                            }
                        }
                        if closed {
                            if let Some(mut conn) = connections.remove(&token) {
                                poll.registry().deregister(&mut conn)?;
                            }
                        }
                    }
                }
            }
        }
    }
}
