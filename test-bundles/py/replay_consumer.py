#!/usr/bin/env python3
# test-bundles/py/replay_consumer.py - B5 real-deployment replay fixture.
#
# Subscribes to the recorded data topic (com.example.ops.replay.topic by
# default) and appends every payload received across the wall as one hex line
# to MODUKIT_REPLAY_CAPTURE (flushed per message so the leg can assert bytes
# and order after the host exits). The topic name can be overridden with
# MODUKIT_REPLAY_TOPIC.

import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
skin = os.environ.get("MODUKIT_PY_SKIN") or os.path.normpath(
    os.path.join(here, "..", "..", "bindings", "py")
)
sys.path.insert(0, skin)
import bundle_runtime as rt  # noqa: E402

ID = "com.example.b5.replay-consumer"
VERSION = "0.1.0"
NAME = "replay-consumer"
TOPIC = os.environ.get("MODUKIT_REPLAY_TOPIC", "com.example.ops.replay.topic")
CAPTURE = os.environ.get("MODUKIT_REPLAY_CAPTURE", "")


def on_bus(topic, payload):
    if topic == TOPIC and CAPTURE:
        with open(CAPTURE, "a", encoding="utf-8") as handle:
            handle.write(payload.hex() + "\n")
            handle.flush()
            os.fsync(handle.fileno())


rt.serve(ID, VERSION, NAME, on_bus=on_bus, topics=[TOPIC])
