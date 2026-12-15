#!/usr/bin/env python3
# test-bundles/py/ops_record.py - O5b recorder fixture: publishes one seed
# in the START window and then a burst of Lossy(64) messages on the same
# topic, so a recorder subscribed before boot drains 64 values and sees 17
# honest drops on its own receiver (gap stats stream).

import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
skin = os.environ.get("MODUKIT_PY_SKIN") or os.path.normpath(
    os.path.join(here, "..", "..", "bindings", "py")
)
sys.path.insert(0, skin)
import bundle_runtime as rt  # noqa: E402

ID = "com.example.ops.record"
VERSION = "0.1.0"
NAME = "ops-record"
TOPIC = "com.example.ops.record.topic"
BURST = 80

state = {"sent": False}


def on_bus(topic, payload):
    if topic == TOPIC and not state["sent"]:
        state["sent"] = True
        for i in range(BURST):
            rt.publish(TOPIC, ("burst-%03d" % i).encode("ascii"), qos=2)


rt.serve(
    ID,
    VERSION,
    NAME,
    services={ID: ["hello"]},
    on_bus=on_bus,
    topics=[(TOPIC, b"seed")],
)
