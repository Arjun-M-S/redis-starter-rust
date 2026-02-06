import socket
import time
import random
import string

# Configuration
HOST = '127.0.0.1'
PORT = 6379
TOTAL_REQUESTS = 100000 

def generate_random_string(length=8):
    return ''.join(random.choices(string.ascii_letters, k=length))

def run_benchmark():
    print(f"Connecting to {HOST}:{PORT}...")
    
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.connect((HOST, PORT))
        
        print(f"Starting benchmark: {TOTAL_REQUESTS} SET commands...")
        start_time = time.time()
        
        for i in range(TOTAL_REQUESTS):
            key = f"key:{i}"
            value = "benchmark_val"
            command = f"*3\r\n$3\r\nSET\r\n${len(key)}\r\n{key}\r\n${len(value)}\r\n{value}\r\n"
            sock.sendall(command.encode('utf-8'))
            response = sock.recv(1024)
            
            if b"+OK" not in response:
                print(f"Error on request {i}: {response}")
                break

        end_time = time.time()
        duration = end_time - start_time
        rps = TOTAL_REQUESTS / duration
        
        print("\n--- Benchmark Results ---")
        print(f"Total Time: {duration:.4f} seconds")
        print(f"Throughput: {rps:.2f} Requests Per Second (RPS)")
        
        sock.close()
        
    except ConnectionRefusedError:
        print("❌ Could not connect. Is your Rust server running?")
    except Exception as e:
        print(f"❌ Error: {e}")

if __name__ == "__main__":
    run_benchmark()