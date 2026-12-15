#!/usr/bin/env python3
# test-bundles/py/ops_record.py - O5b recorder fixture: a trigger seed starts
# an 81-message Lossy(64) burst on a separate data topic (all publishes on
# the recorded topic use the same declaration, per the first-QoS-sticks rule),
# so a recorder subscribed before boot drains 64 values and sees 17 honest
# drops on its own receiver (gap stats stream).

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
TRIGGER = "com.example.ops.record.trigger"
TOPIC = "com.example.ops.record.topic"
BURST = 81

state = {"sent": False}


def on_bus(topic, payload):
    if topic == TRIGGER and not state["sent"]:
        state["sent"] = True
        for i in range(BURST):
            rt.publish(TOPIC, ("burst-%03d" % i).encode("ascii"), qos=2)


rt.serve(
    ID,
    VERSION,
    NAME,
    services={ID: ["hello"]},
    on_bus=on_bus,
    topics=[(TRIGGER, b"seed")],
)
