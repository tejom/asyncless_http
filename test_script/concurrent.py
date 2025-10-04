# /// script
# dependencies = [
#   "requests",
# ]
# ///

import requests
import random
from threading import Thread
import threading

import os

def custom_excepthook(args):
    print(f"Unhandled exception in thread: {args.exc_type.__name__}: {args.exc_value}")
    os._exit(1) # Exit the program

threading.excepthook = custom_excepthook

num_threads = 36
num_requests = 1_000

def check_res():
    for _ in range (0,num_requests):
        r = str(random.randint(1, 80000000000000000000000000000000000000000000))
        res = requests.get("http://localhost:9000", data=str(r))
        assert r == res.text, f"{r} -- {res} text {res.text}"
        print(res.text)

t = []
for x in range (0,num_threads):
    th = Thread(target=check_res)
    th.start()
    th.join()


