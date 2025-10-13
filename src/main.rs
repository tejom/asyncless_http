use mio::unix;
use mio::{
    Events, Interest, Poll, Token,
    net::{self, TcpListener},
};

use std::io::Write;
use std::net::SocketAddr;
use std::sync::{self, mpsc};

mod connection;
mod http_router;
mod http_server;
mod server;
mod thread;

use server::Server;

use crate::http_server::{HTTPRequest, HTTPResponse, HTTPServer};

/*
pub fn handle(data_in: &[u8], out_buf: &mut[u8]) -> usize {
    let mut sz = 0;

    let mut headers = [httparse::EMPTY_HEADER; 16];
    let mut req = httparse::Request::new(&mut headers);


    let res = req.parse(data_in).unwrap();
    if res.is_partial() {
        return 0
    }
    let body_ptr = res.unwrap();

    let mut content_size = 0;
    for h in headers {
        match h.name {
            "Content-Length" => {
                content_size = str::from_utf8(h.value).unwrap().parse().unwrap()
            }
            _ => {}
        }
    }

    let body = &data_in[body_ptr..];
    // parse partial doesnt catch this
    if body_ptr == data_in.len() && content_size != 0{
        return 0
    }

    //println!("body {} {} {} {}", data_in.len(), String::from_utf8(body.to_vec()).unwrap(), body_ptr, String::from_utf8(data_in.to_vec()).unwrap());
    out_buf[sz..sz+HTTP_VER.len()].copy_from_slice(HTTP_VER);
    sz += HTTP_VER.len();
    out_buf[sz..sz+HTTP_200OK.len()].copy_from_slice(HTTP_200OK);
    sz += HTTP_200OK.len();

    let content_type_header = "Content-type: text/text; charset=utf-8\r\n";
    out_buf[sz..sz+content_type_header.len()].copy_from_slice(content_type_header.as_bytes());
    sz += content_type_header.len();

    let data_sz = body.len();
    let content_len_header = format!("Content-Length: {}\r\n",  data_sz);
    out_buf[sz..sz+content_len_header.len()].copy_from_slice(content_len_header.as_bytes());
    sz += content_len_header.len();
    out_buf[sz..sz+HTTP_BREAK.len()].copy_from_slice(HTTP_BREAK);
    sz += HTTP_BREAK.len();


    out_buf[sz..sz+data_sz].copy_from_slice(body);
    sz += data_sz;

    // out_buf[sz..sz+HTTP_BREAK.len()].copy_from_slice(HTTP_BREAK);
    // sz += HTTP_BREAK.len();
    sz
}
*/

fn get_test_path(req: HTTPRequest, res: &mut HTTPResponse) -> Result<(), usize> {

    if let Some(p) = req.params {
        res.body = p[0].to_string();
    }
    res.response_code = 200;
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    //static h: HTTPServer = HTTPServer::new();
    let mut h = HTTPServer::new();
    h.router.add_route("/hello/<foo>", get_test_path);
    Server::new(8, "0.0.0.0:9000".parse()?).run(h);

    Ok(())
}
