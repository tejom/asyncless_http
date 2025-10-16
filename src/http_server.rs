pub struct HTTPServer {
    pub router: http_router::Router,
}

use crate::http_router;

pub struct HTTPRequest<'req> {
    pub params: Option<Vec<&'req str>>,
}

pub struct HTTPResponse {
    pub body: String,
    pub response_code: HttpCode,
}

const HTTP_VER: &[u8] = b"HTTP/1.1 ";

pub enum HttpCode {
    OK,
    NOT_FOUND,
}

impl HttpCode {
    const fn value(&self) -> &[u8] {
        match self {
            HttpCode::OK => b"200 OK\r\n",
            HttpCode::NOT_FOUND => b"404 Not Found\r\n",
        }
    }
}

//const HTTP_200OK: &[u8] = b"200 OK\r\n";
const HTTP_BREAK: &[u8] = b"\r\n";

impl Default for HTTPServer {
    fn default() -> Self {
        Self::new()
    }
}

impl HTTPServer {
    pub fn new() -> Self {
        Self {
            router: http_router::Router::new(),
        }
    }

    pub fn handle_impl(&self, data_in: &[u8], out_buf: &mut [u8]) -> usize {
        let mut sz = 0;

        let mut headers = [httparse::EMPTY_HEADER; 16];
        let mut req = httparse::Request::new(&mut headers);

        let res = req.parse(data_in).unwrap();
        if res.is_partial() {
            return 0;
        }
        let body_ptr = res.unwrap();

        let mut content_size = 0;
        for h in req.headers {
            if h.name == "Content-Length" {
                content_size = str::from_utf8(h.value).unwrap().parse().unwrap()
            }
        }

        // body needs to go into HTTPRequest
        let _body = &data_in[body_ptr..];
        // parse partial doesnt catch this
        if body_ptr == data_in.len() && content_size != 0 {
            return 0;
        }

        let mut res = HTTPResponse {
            body: "".to_string(),
            response_code: HttpCode::NOT_FOUND,
        };
        if let Some(path) = req.path {
            let (path_handler, params) = self.router.look_up(path).unwrap();
            // TODO handle error and go to error handler
            _ = path_handler.handler.unwrap()(HTTPRequest { params }, &mut res);
        }

        let res_code = res.response_code.value();

        out_buf[sz..sz + HTTP_VER.len()].copy_from_slice(HTTP_VER);
        sz += HTTP_VER.len();
        out_buf[sz..sz + res_code.len()].copy_from_slice(res_code);
        sz += res_code.len();

        let content_type_header = "Content-type: text/text; charset=utf-8\r\n";
        out_buf[sz..sz + content_type_header.len()].copy_from_slice(content_type_header.as_bytes());
        sz += content_type_header.len();

        let data_sz = res.body.len();
        let content_len_header = format!("Content-Length: {}\r\n", data_sz);
        out_buf[sz..sz + content_len_header.len()].copy_from_slice(content_len_header.as_bytes());
        sz += content_len_header.len();
        out_buf[sz..sz + HTTP_BREAK.len()].copy_from_slice(HTTP_BREAK);
        sz += HTTP_BREAK.len();

        out_buf[sz..sz + data_sz].copy_from_slice(res.body.as_bytes());
        sz += data_sz;

        sz
    }
}
