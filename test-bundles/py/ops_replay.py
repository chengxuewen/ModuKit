#!/usr/bin/env python3
# test-bundles/py/ops_replay.py - O6 replay fixture: a trigger seed starts an
# ordered 8-message burst on a separate data topic. Each payload envelope is
# `i64 LE capture_ts | UTF-8 body`; the recorder allowlist sees only the data
# topic, and the replay gate checks the bytes survive replay unchanged
# (qos=2 is the embed Lossy(64) window, recorded in channel metadata).

import os
import struct
import sys

here = os.path.dirname(os.path.abspath(__file__))
skin = os.environ.get("MODUKIT_PY_SKIN") or os.path.normpath(
    os.path.join(here, "..", "..", "bindings", "py")
)
sys.path.insert(0, skin)
import bundle_runtime as rt  # noqa: E402

ID = "com.example.ops.replay"
VERSION = "0.1.0"
NAME = "ops-replay"
TRIGGER = "com.example.ops.replay.trigger"
TOPIC = "com.example.ops.replay.topic"
BURST = 8
CAPTURE_BASE = 1700000000000000000

state = {"sent": False}


def on_bus(topic, payload):
    if topic == TRIGGER and not state["sent"]:
        state["sent"] = True
        for i in range(BURST):
            capture_ts = CAPTURE_BASE + i * 1000000
            body = ("frame-%03d" % i).encode("ascii")
            rt.publish(TOPIC, struct.pack("<q", capture_ts) + body, qos=2)


rt.serve(
    ID,
    VERSION,
    NAME,
    services={ID: ["hello"]},
    on_bus=on_bus,
    topics=[(TRIGGER, b"seed")],
)
