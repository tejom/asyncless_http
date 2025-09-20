use mio::event::{Event, Source};
use mio::unix;
use mio::{
    Events, Interest, Poll, Token,
    net::{self, TcpListener},
};

use std::io::{Read, Write};
use std::sync::{self, mpsc};

pub const CONNTOK: Token = Token(0);

pub struct Connection {
    pub stream: net::TcpStream,
    token: Token,
    write_buf: Vec<u8>,
    read_buf: Vec<u8>,
    write_index: usize,
    cb: fn(&[u8]) -> &[u8],
}

pub enum ConnStatus {
    NeedWriteable,
    NeedReadable,
    NeedReadWrite,
}

impl Connection {
    pub fn new(stream: net::TcpStream, token: Token, cb: fn(&[u8]) -> &[u8]) -> Self {
        Self {
            stream,
            token,
            write_buf: vec![0; 1024],
            write_index: 0,
            read_buf: vec![0; 1024],
            cb,
        }
    }

    pub fn readable(&mut self, _event: &Event) -> Option<ConnStatus> {
        match self.stream.read(&mut self.read_buf) {
            Ok(b) => {
                //println!("{} bytes {:?}", b, String::from_utf8(self.read_buf.clone()))
            }
            Err(e) => {
                println!("some kind of err {}", e);
            }
        }
        //self.counter += 1;
        // if write buf is empty
        let res = (self.cb)(&self.read_buf);
        match self.stream.write(res) {
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                self.write_buf[self.write_index..].copy_from_slice(&res);
                Some(ConnStatus::NeedReadWrite)
            }
            Err(e) => {
                print!("other err {}", e);
                None
            }
            Ok(n) if n == res.len() => Some(ConnStatus::NeedReadable),
            Ok(n) => {
                self.write_buf[self.write_index..].copy_from_slice(&res[n..]);
                Some(ConnStatus::NeedReadWrite)
            }
        }
    }

    pub fn writable(&mut self, _event: &Event) -> Option<ConnStatus> {
        if self.write_index == 0 {
            return None;
        }
        match self.stream.write(&self.write_buf[0..self.write_index]) {
            Ok(n) => {
                self.write_buf.drain(..n);
                self.write_index -= n;
                if self.write_index == 0 {
                    return Some(ConnStatus::NeedReadable);
                } else {
                    return Some(ConnStatus::NeedReadWrite);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                return Some(ConnStatus::NeedReadWrite);
            }
            Err(e) => {
                println!("failed writeable write {}", e);
                None
            }
        }
    }
}
