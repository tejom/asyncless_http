use warp::Filter;

#[tokio::main(flavor = "multi_thread", worker_threads = 8)]
async fn main() {
    // GET /hello/warp => 200 OK with body "Hello, warp!"
    let hello = warp::path!("hello" / String)
        .map(|name| format!("Hello, {}!", name));

    warp::serve(hello)
        .run(([0, 0, 0, 0], 9000))
        .await;
}
