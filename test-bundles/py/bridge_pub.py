#!/usr/bin/env python3
# test-bundles/py/bridge_pub.py - B-lane bridge demo publisher fixture. It
# waits for the demo gate file before sending HELLO so the WebSocket client
# can connect and subscribe first, then publishes one JSON envelope in the
# START window on the bridge's exported topic (qos=0 latest-value).

import os
import sys
import time

here = os.path.dirname(os.path.abspath(__file__))
skin = os.environ.get("MODUKIT_PY_SKIN") or os.path.normpath(
    os.path.join(here, "..", "..", "bindings", "py")
)
sys.path.insert(0, skin)
import bundle_runtime as rt  # noqa: E402

ID = "com.example.ops.bridge.pub"
VERSION = "0.1.0"
NAME = "bridge-pub"
TOPIC = "com.example.bridge.signal"
PAYLOAD = b'{"seq":7,"capture_ts":1700000000,"value":42}'

gate = os.environ.get("MODUKIT_BRIDGE_GATE")
if gate:
    deadline = time.time() + 4.0
    while not os.path.exists(gate) and time.time() < deadline:
        time.sleep(0.02)

rt.serve(
    ID,
    VERSION,
    NAME,
    services={ID: ["hello"]},
    topics=[(TOPIC, PAYLOAD)],
)
