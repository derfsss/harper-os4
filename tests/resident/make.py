"""Write the resident Harper's test commands for one system.

    make.py <commands.txt> <output> <temporary folder>

The commands are kept in UTF-8; AmigaOS sends ISO 8859-1, so that is what the
output holds. `T:` in a command becomes the temporary folder.
"""
import sys

source, output, temp = sys.argv[1:4]
text = open(source, encoding="utf-8").read().replace("T:", temp)
open(output, "wb").write(text.encode("iso-8859-1"))
print("wrote %s" % output)
