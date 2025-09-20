use mio::event::{Event, Source};
use mio::unix;
use mio::{
    Events, Interest, Poll, Token,
    net::{self, TcpListener},
};

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::sync::{self, mpsc};

mod connection;
mod thread;

struct Server {
    address: SocketAddr,

    listener: TcpListener,
    poll: Poll,
    events: Events,

    tp: Vec<thread::Thread>,
    conn_notify_fd: Vec<unix::pipe::Sender>,
    conn_message_queue: Vec<sync::mpsc::Sender<net::TcpStream>>,

    n_threads: usize,
    rr_assign: usize,
}

const LISTENER: Token = Token(1024);

const HTTP_VER: &[u8] = "HTTP/1.1 ".as_bytes();
const HTTP_200OK: &[u8] = "200 OK ".as_bytes();
const HTTP_END: &[u8] = "\r\n\r\n".as_bytes();

pub fn handle(data_in: &[u8], out_buf: &mut[u8]) -> usize {
    let mut sz = 0;
    
    //println!("{}", String::from_utf8(data_in.to_vec()).unwrap());
    out_buf[sz..HTTP_VER.len()].copy_from_slice(HTTP_VER);
    sz += HTTP_VER.len();
    out_buf[sz..HTTP_200OK.len()].copy_from_slice(HTTP_200OK);
    sz += HTTP_200OK.len();

    let data_sz = data_in.len();
    out_buf[sz..data_sz].copy_from_slice(data_in);
    sz += data_sz;
    
    out_buf[sz..HTTP_END.len()].copy_from_slice(HTTP_END);
    sz += HTTP_END.len();
    sz
}

impl Server {
    pub fn new(n_threads: usize, address: SocketAddr) -> Self {
        let tp = Vec::<thread::Thread>::with_capacity(n_threads);
        let mut conn_notify_fd = Vec::with_capacity(n_threads);
        let mut conn_message_queue = Vec::with_capacity(n_threads);
        for _ in 0..n_threads {
            let (tx, rx) = mpsc::channel::<net::TcpStream>();
            let (pipe_tx, pipe_rx) = unix::pipe::new().unwrap();

            conn_message_queue.push(tx);
            conn_notify_fd.push(pipe_tx);

            thread::thread_new(rx, pipe_rx, handle);
        }
        let poll = Poll::new().unwrap();
        let mut listener = TcpListener::bind(address).unwrap();

        poll.registry()
            .register(&mut listener, LISTENER, Interest::READABLE)
            .unwrap();

        Self {
            address,

            listener,
            poll,
            events: Events::with_capacity(128),

            tp,
            conn_notify_fd,
            conn_message_queue,

            n_threads,
            rr_assign: 0,
        }
    }

    pub fn run(&mut self) {
        loop {
            self.poll.poll(&mut self.events, None).unwrap();

            for e in self.events.iter() {
                match e.token() {
                    LISTENER => {
                        let (s, _) = self.listener.accept().unwrap();

                        let tidx = self.rr_assign % self.n_threads;
                        self.conn_message_queue[tidx].send(s).unwrap();
                        self.conn_notify_fd[tidx].write_all(&[1]).unwrap();
                        self.rr_assign += 1;
                    }
                    _ => {
                        unreachable!()
                    }
                }
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    Server::new(8, "127.0.0.1:9000".parse()?).run();

    Ok(())
}
