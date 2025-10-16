# Asyncless HTTP Server
## A PoC for a fast multi-threaded HTTP server, that doesn't use async, and is faster* then other Rust HTTP servers

*\* faster in the benchmarks I created and ran*

The goal of this repo and mini project was to develop a HTTP server that is faster (or at least as fast) without the overhead of Rust's async ecosystem. No async runtimes and no extra syntax when writing code. In one test it handles about 30% more requests then Warp with lower latency. Sorry for picking on Warp, going through web searches it seems like its overall the fastest server right now.


### What It does:
- Basic HTTP1.1 Parsing
  - This I used a library for
- A simple router that allows for variables in the path

This isn't a resilient or tested http server. There are probably bugs.

### Things I'd like to do:
- Make it more ergonomic
- Expose the registry so requests can have callbacks for IO.
- Test more work/connection assignment alternatives.
- Fix some performance issues 
  - Unnecessary allocations
  - More efficient route look ups

# Benchmark

- Two t3.2xlarge
- Ubuntu 24.04
- Both servers configured with 8 threads
  - One is a client running wrk, one runs the server

The test compares the two http servers implementations that take a variable from a path and responds with it in the body. It also sends some headers back.

`src/bin/main.rs` has this repos server and `src/bin/other_http/check_warp/main.rs` has the other implementation.

wrk Results
```
$ wrk -t 8 -d 10s -c 100 --latency http://172.31.27.149:9000/hello/test
Running 10s test @ http://172.31.27.149:9000/hello/test
  8 threads and 100 connections
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency   537.19us    1.04ms  27.89ms   95.12%
    Req/Sec    30.67k     3.09k   38.26k    69.78%
  Latency Distribution
     50%  308.00us
     75%  437.00us
     90%  838.00us
     99%    4.52ms
  2453667 requests in 10.10s, 191.88MB read
Requests/sec: 242939.18
Transfer/sec:     19.00MB
---
$ wrk -t 8 -d 10s -c 1000 --latency http://172.31.27.149:9000/hello/test
Running 10s test @ http://172.31.27.149:9000/hello/test
  8 threads and 1000 connections
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency     1.31ms    1.37ms  32.68ms   93.91%
    Req/Sec    61.55k    17.95k  104.50k    79.25%
  Latency Distribution
     50%    1.01ms
     75%    1.28ms
     90%    1.71ms
     99%    7.98ms
  4899522 requests in 10.01s, 383.15MB read
Requests/sec: 489376.64
Transfer/sec:     38.27MB
```

Compared to Warp

```
$ wrk -t 8 -d 10s -c 100 --latency http://172.31.27.149:9000/hello/test
Running 10s test @ http://172.31.27.149:9000/hello/test
  8 threads and 100 connections
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency   594.32us    0.88ms  23.40ms   95.52%
    Req/Sec    24.92k     2.77k   31.35k    66.38%
  Latency Distribution
     50%  406.00us
     75%  568.00us
     90%    0.88ms
     99%    4.29ms
  1998146 requests in 10.10s, 228.67MB read
Requests/sec: 197841.45
Transfer/sec:     22.64MB
----
$ wrk -t 8 -d 10s -c 1000 --latency http://172.31.27.149:9000/hello/test
Running 10s test @ http://172.31.27.149:9000/hello/test
  8 threads and 1000 connections
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency     2.84ms    1.52ms  35.19ms   76.06%
    Req/Sec    44.56k     3.75k   58.30k    72.75%
  Latency Distribution
     50%    2.64ms
     75%    3.57ms
     90%    4.55ms
     99%    7.72ms
  3547056 requests in 10.02s, 405.93MB read
Requests/sec: 354018.98
Transfer/sec:     40.51MB
```

### Benchmark Results

This server beats warp on both tests I ran.

These tests are limited but I trust them enough to demonstrate what I was looking for. That is you don't need async to write highly performant servers, and that async runtimes are adding overhead themselves.

I was also worried that it wouldn't really be fair since warp probably does more work,as it's a bit more featureful. Flamegraphs ended up showing that; some of my http handling code wasn't to efficient, and most of the time in both servers was spent reading and writing.

*flamegraph from a run on windows with WSL*
asyncless_http
![wsl flame graph](docs/images/flamegrpahwindows10k.svg)
warp
![wsl flame graph for warp](docs/images/flamegrpahwindows10kwarp.svg)

### Benchmark Limitations
- Small requests and responses
  - It would be good to test more variety of request types and workloads
- Proxy workload
  - It would be good to test how requests themselves causing more IO would work in practice

# How it works
The IO part of the server works with by having a set of worker threads that all take connections as they come. Another thread listens and accepts connections then using a round robin assigns TCPStreams to a thread. That thread then handles the request by calling the router to look up the path and using the handler associated with it.

The router uses a trie to handle looking up paths and storing handlers.
