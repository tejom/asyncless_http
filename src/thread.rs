use mio::event::Source;
use mio::unix;
use mio::{Events, Interest, Poll, Token, net};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync;
use std::sync::atomic::AtomicUsize;
use crossbeam;

use crate::connection::{CONNTOK, ConnStatus, Connection};

pub struct Thread<'a> {
    poll: Poll,
    events: Events,
    conn_source: unix::pipe::Receiver, // fd for getting notified of new connections
    sid: AtomicUsize,
    token_to_conn: HashMap<Token, Connection<'a>>,
    cq: crossbeam::channel::Receiver::<net::TcpStream>, // message passing to ge the new connection
    cb: &'a crate::http_server::HTTPServer,
}

impl<'a> Thread<'a> {
    pub fn new(
        cq: crossbeam::channel::Receiver<net::TcpStream>,
        conn_source: unix::pipe::Receiver,
        cb: &'a crate::http_server::HTTPServer
    ) -> Self {
        let mut t = Thread {
            poll: Poll::new().expect("poll failed thread"),
            events: Events::with_capacity(1024),
            conn_source: conn_source,
            sid: 3.into(),
            token_to_conn: HashMap::new(),
            cq,
            cb,
        };
        t.poll
            .registry()
            .register(&mut t.conn_source, CONNTOK, Interest::READABLE)
            .unwrap();
        t
    }

    fn next_token(&self) -> Token {
        let old = self.sid.fetch_add(1, sync::atomic::Ordering::Relaxed);
        //self.sid.set(self.sid.get() + 1);
        Token(old)
    }

    pub fn work_loop(&mut self) {
        loop {
            self.poll.poll(&mut self.events, None).unwrap();
            let ev = self.events.iter().collect::<Vec<_>>();
            for e in ev {
                let interests = Interest::READABLE;
                match e.token() {
                    CONNTOK => {
                        if let Ok(mut s) = self.cq.recv() {
                            //println!("conn notified");

                            let tok = self.next_token();
                            self.poll
                                .registry()
                                .register(&mut s, tok, Interest::READABLE)
                                .unwrap();
                            let conn = Connection::new(s, tok, self.cb);
                            self.token_to_conn.insert(tok, conn);
                        }
                    }
                    token => {
                        let conn = self.token_to_conn.get_mut(&token).unwrap();
                        // if e.is_error() {
                        //     println!("stream error");
                        //     continue;
                        // }
                        if e.is_error() || e.is_read_closed() || e.is_write_closed() {
                            //println!("closed");
                            conn.stream
                                .deregister(self.poll.registry())
                                .expect("couldnt deregister");
                            if let Some(c) = self.token_to_conn.remove(&token) {
                                drop(c)
                            }
                            continue;
                        }
                        if e.is_readable() {
                            if let Some(ConnStatus::NeedReadWrite) = conn.readable(e) {
                                _ = interests.add(Interest::WRITABLE);
                            }
                        }
                        if e.is_writable() {
                            if let Some(ConnStatus::NeedReadWrite) = conn.writable(e) {
                                _ = interests.add(Interest::WRITABLE);
                            }
                        }
                        conn.stream
                            .reregister(self.poll.registry(), token, interests)
                            .unwrap();
                    }
                }
            }
        }
    }

    // pub fn run(&'a mut self) {
    //     std::thread::spawn( move || {
    //         self.work_loop();
    //     });
    // }
}

// pub fn thread_new(cq: sync::mpsc::Receiver<net::TcpStream>, conn_source: unix::pipe::Receiver, cb: &crate::http_server::HTTPServer) {
//     let mut t = Thread::new(cq, conn_source, cb);

    
// }
