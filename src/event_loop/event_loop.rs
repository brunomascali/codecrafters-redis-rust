use std::{
    collections::{HashMap, VecDeque},
    io::Write,
    net::TcpStream,
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{self, Receiver},
    },
};

use crate::event_loop::event::Event;

pub struct Connection {
    stream: TcpStream,
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
}

pub struct EventLoop {
    connections: HashMap<usize, Connection>,
    rx: Receiver<Event>,
    next_token: usize,
}

impl Connection {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            read_buf: Vec::new(),
            write_buf: Vec::new(),
        }
    }
}

impl EventLoop {
    pub fn new(rx: Receiver<Event>) -> Self {
        Self {
            connections: HashMap::new(),
            rx,
            next_token: 0,
        }
    }

    pub fn accept(&mut self, stream: TcpStream) {
        self.connections
            .insert(self.next_token, Connection::new(stream));
        self.queue.push_back((self.next_token, Event::PING));
        self.next_token += 1;
    }

    pub fn run(&mut self) {
        while let Some((id, msg)) = self.queue.pop_front() {
            let mut stream = &self.connections.get(&id).unwrap().stream;
            stream.write_all(b"PONG");
        }
    }

    pub fn add_message(&mut self, message: Event, mut stream: TcpStream) {
        let guard = self.p.0.lock().unwrap();
        if !*guard {
            self.messages.push_back((message, stream));
        }
    }
}
