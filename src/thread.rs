use mio::event::Source;
use mio::unix;
use mio::{Events, Interest, Poll, Token, net};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync;

use crate::connection::{CONNTOK, ConnStatus, Connection};

pub struct Thread {
    poll: Poll,
    events: Events,
    conn_source: unix::pipe::Receiver, // fd for getting notified of new connections
    sid: Cell<usize>,
    token_to_conn: HashMap<Token, Connection>,
    cq: sync::mpsc::Receiver<net::TcpStream>, // message passing to ge the new connection
    cb: fn(&[u8]) -> &[u8],
}

impl Thread {
    pub fn new(
        cq: sync::mpsc::Receiver<net::TcpStream>,
        conn_source: unix::pipe::Receiver,
        cb: fn(&[u8]) -> &[u8]
    ) -> Self {
        let mut t = Thread {
            poll: Poll::new().expect("poll failed thread"),
            events: Events::with_capacity(128),
            conn_source: conn_source,
            sid: Cell::new(3),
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
        self.sid.set(self.sid.get() + 1);
        Token(self.sid.get())
    }

    pub fn work_loop(&mut self) {
        loop {
            self.poll.poll(&mut self.events, None).unwrap();
            let ev = self.events.iter().collect::<Vec<_>>();
            for e in ev {
                let mut interests = Interest::READABLE;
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
                        let mut conn = self.token_to_conn.get_mut(&token).unwrap();
                        if e.is_error() {
                            println!("stream error");
                            continue;
                        }
                        if e.is_read_closed() || e.is_write_closed() {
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
                                interests.add(Interest::WRITABLE);
                            }
                        }
                        if e.is_writable() {
                            if let Some(ConnStatus::NeedReadWrite) = conn.writable(e) {
                                interests.add(Interest::WRITABLE);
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
}

pub fn thread_new(cq: sync::mpsc::Receiver<net::TcpStream>, conn_source: unix::pipe::Receiver, cb: fn(&[u8])-> &[u8]) {
    let mut t = Thread::new(cq, conn_source, cb);

    std::thread::spawn(move || {
        t.work_loop();
    });
}
