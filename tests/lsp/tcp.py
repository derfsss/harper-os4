# Run the test session with harper-ls over TCP: connect to 127.0.0.1:4000,
# send each message file and wait after it, then save all that came back.
#
#     tcp.py <output file> <seconds> <file>...
#
# Start harper-ls (without --stdio) first; this waits until it listens.
# Runs on Python 2.5 (AmigaOS) and on Python 3.
import socket
import sys
import time

target, delay, names = sys.argv[1], float(sys.argv[2]), sys.argv[3:]

connection = None
for attempt in range(90):
    try:
        connection = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        connection.connect(("127.0.0.1", 4000))
        break
    except socket.error:
        connection.close()
        connection = None
        time.sleep(2)
if connection is None:
    sys.stdout.write("tcp.py: nothing listens on 127.0.0.1:4000\n")
    sys.exit(20)

connection.settimeout(delay)
received = []


def read_for_a_while():
    # Collect what arrives until nothing has come for <seconds>.
    while True:
        try:
            data = connection.recv(65536)
        except socket.timeout:
            return True
        except socket.error:
            return False
        if not data:
            return False
        received.append(data)


for name in names:
    f = open(name, "rb")
    data = f.read()
    f.close()
    connection.sendall(data)
    before = sum([len(piece) for piece in received])
    open_still = read_for_a_while()
    sys.stdout.write("tcp.py: %s sent, %d bytes came back\n"
                     % (name, sum([len(piece) for piece in received]) - before))
    sys.stdout.flush()
    if not open_still:
        sys.stdout.write("tcp.py: the server closed the connection\n")
        break
connection.close()

out = open(target, "wb")
for data in received:
    out.write(data)
out.close()
sys.stdout.write("tcp.py: %d bytes received\n" % sum([len(data) for data in received]))
