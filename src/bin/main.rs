use asyncless_http::http_server::{HTTPRequest, HTTPResponse, HTTPServer, HttpCode};
use asyncless_http::server::Server;

fn get_test_path(req: HTTPRequest, res: &mut HTTPResponse) -> Result<(), usize> {
    if let Some(p) = req.params {
        res.body = p[0].to_string();
    }
    res.response_code = HttpCode::OK;

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Server getting started...");

    let mut h = HTTPServer::new();
    h.router.add_route("/hello/<foo>", get_test_path);
    Server::new(8, "0.0.0.0:9000".parse()?).run(h);

    Ok(())
}
