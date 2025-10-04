use mio::unix;
use mio::{
    Events, Interest, Poll, Token,
    net::{self, TcpListener},
};

use std::io::{Write};
use std::net::SocketAddr;
use std::sync::{self, mpsc};

use crate::thread;
use crate::http_server::HTTPServer;

pub struct Server {
    //address: SocketAddr,

    listener: TcpListener,
    poll: Poll,
    events: Events,

    //tp: Vec<thread::Thread>,
    conn_notify_fd: Vec<unix::pipe::Sender>,
    conn_message_queue: Vec<crossbeam::channel::Sender<net::TcpStream>>,
    //thread_handles: Vec<std::thread::ScopedJoinHandle<'_>>,

    n_threads: usize,
    rr_assign: usize,

    //service: &'a crate::http_server::HTTPServer,
}

const LISTENER: Token = Token(1024);
//pub trait ServerHandleFN = Fn (&[u8], &mut [u8]) -> usize;

pub trait ServerHandleFN: Fn (&[u8], &mut [u8]) -> usize{}

impl Server {
    pub fn new(n_threads: usize, address: SocketAddr, /*service: HTTPServer*/) -> Self {
        let _tp = Vec::<thread::Thread>::with_capacity(n_threads);
        let conn_notify_fd = Vec::with_capacity(n_threads);
        let conn_message_queue = Vec::with_capacity(n_threads);
        // for _ in 0..n_threads {
        //     let (tx, rx) = crossbeam::channel::unbounded();
        //     let (pipe_tx, pipe_rx) = unix::pipe::new().unwrap();

        //     conn_message_queue.push(tx);
        //     conn_notify_fd.push(pipe_tx);

        //     std::thread::scope(|s| {
        //         let mut th = thread::Thread::new(rx, pipe_rx, &service);
        //         s.spawn( move || th.work_loop())
        //     });
            
            
            //std::thread::spawn( move || th.work_loop());
            
        //}
        let poll = Poll::new().unwrap();
        let mut listener = TcpListener::bind(address).unwrap();
        
        poll.registry()
            .register(&mut listener, LISTENER, Interest::READABLE)
            .unwrap();

        Self {
            //address,

            listener,
            poll,
            events: Events::with_capacity(128),

            //tp,
            conn_notify_fd,
            conn_message_queue,

            n_threads,
            rr_assign: 0,
            //service: &service,
        }
    }

    pub fn run(&mut self, service: HTTPServer) {
        std::thread::scope(|s| {
                
            for _ in 0..self.n_threads {
                let (tx, rx) = crossbeam::channel::unbounded();
                let (pipe_tx, pipe_rx) = unix::pipe::new().unwrap();

                self.conn_message_queue.push(tx);
                self.conn_notify_fd.push(pipe_tx);

                let mut th = thread::Thread::new(rx, pipe_rx, &service);
                s.spawn( move || th.work_loop());
            }
            
            loop {
                self.poll.poll(&mut self.events, None).unwrap();

                for e in self.events.iter() {
                    match e.token() {
                        LISTENER => {
                            loop {
                                match  self.listener.accept(){
                                    Ok((s, _)) => {
                                        let tidx = self.rr_assign % self.n_threads;
                                        self.conn_message_queue[tidx].send(s).unwrap();
                                        self.conn_notify_fd[tidx].write_all(&[1]).unwrap();
                                        self.rr_assign += 1;
                                    }
                                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                                    Err(e) => {
                                        eprintln!("Accept error: {}", e);
                                        break;
                                    }
                                }

                                
                            }
                            
                        }
                        _ => {
                            unreachable!()
                        }
                    }
                }
            }
        });
    }
}
