# bundle.py - the script-bundle entry that wraps app.py (WP6 Slice B).
#
# The kernel spawns this file as `<runner> bundle.py --fd=0`; the control
# socket IS fd 0 and stdout/stderr are nulled, so this file never prints.
# The wire work lives in the runtime skin copied next to it; the service
# bodies are the existing module's functions.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bundle_runtime as rt  # noqa: E402
import app  # noqa: E402

ID = "com.example.modukit.wrap-json-py"
VERSION = "0.1.0"
NAME = "wrap-json-py"


def on_call(method, payload):
    text = payload.decode("utf-8")
    if method == "normalize":
        return (0, app.normalize(text).encode("utf-8"))
    if method == "key-count":
        return (0, app.key_count(text).encode("utf-8"))
    return (-1, b"")  # the child's own code is the unknown-method authority


rt.serve(ID, VERSION, NAME,
         services={ID: ["normalize", "key-count"]},
         on_call=on_call)
