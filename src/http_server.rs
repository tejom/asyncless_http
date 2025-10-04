pub struct HTTPServer{
    //pub handle: fn(&[u8], &mut [u8]) -> usize,
    // counter: usize
}

use crate::server::{self, ServerHandleFN};

const HTTP_VER: &[u8] = b"HTTP/1.1 ";
const HTTP_200OK: &[u8] = b"200 OK\r\n";
const HTTP_BREAK: &[u8] = b"\r\n";

impl HTTPServer {
    pub const fn new() -> Self{
        Self{
            //counter: 0,
        }
    }
    
   pub fn handle_impl(& self, data_in: &[u8], out_buf: &mut[u8]) -> usize {
    //self.counter+=1;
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
}
