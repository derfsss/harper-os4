# Feed the test session to harper-ls: write each message file to a stream and
# wait after it, so that the server has answered before the next one comes.
#
#     feed.py <stream> <seconds> <file>...
#
# <stream> is "-" for standard output, or a name such as PIPE:harperlsp.
# Runs on Python 2.5 (AmigaOS) and on Python 3.
import sys
import time

target, delay, names = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
if target == "-":
    out = getattr(sys.stdout, "buffer", sys.stdout)
else:
    out = open(target, "wb")
for name in names:
    f = open(name, "rb")
    data = f.read()
    f.close()
    out.write(data)
    out.flush()
    time.sleep(delay)
out.close()
