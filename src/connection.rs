use mio::event::{Event};
use mio::{
    Token,
    net,
};

use std::io::{Read, Write};


pub const CONNTOK: Token = Token(0);

pub struct Connection<'a> {
    pub stream: net::TcpStream,
    //token: Token,
    write_buf: Vec<u8>,
    read_buf: Vec<u8>,
    write_index: usize,
    read_ptr: usize,
    cb: &'a crate::http_server::HTTPServer,
}

pub enum ConnStatus {
    //NeedWriteable,
    NeedReadable,
    NeedReadWrite,
}

impl<'a> Connection<'a> {
    pub fn new(stream: net::TcpStream, _token: Token, cb: &'a crate::http_server::HTTPServer) -> Self {
        Self {
            stream,
            //token,
            write_buf: vec![0; 1024*4],
            write_index: 0,
            read_buf: vec![0; 1024],
            read_ptr: 0,
            cb,
        }
    }

    pub fn readable(&mut self, _event: &Event) -> Option<ConnStatus> {
        //println!("read buf ptr {}", self.read_ptr);

        let req_sz = self.stream.read(&mut self.read_buf[self.read_ptr..]).ok()?;
        self.read_ptr += req_sz;
            
        let res_sz = self.cb.handle_impl(
            &self.read_buf[..self.read_ptr], 
            &mut self.write_buf[self.write_index..]);
        if res_sz == 0 {
            // need to read more
            return None
        }
        self.read_ptr = 0;
        self.write_index += res_sz; 
        match self.stream.write(&self.write_buf[..self.write_index]) {
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                Some(ConnStatus::NeedReadWrite)
            }
            Err(e) => {
                print!("other err {}", e);
                None
            }
            Ok(n) => {
                self.write_index -= n;
                if self.write_index == 0 {
                    Some(ConnStatus::NeedReadable)
                } else {
                    Some(ConnStatus::NeedReadWrite)
                }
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
