# app.py - the "existing" pure-stdlib module the example wraps (WP6 Slice B).
#
# Nothing ModuKit-specific lives here: this is the kind of small helper a
# team already owns (stdlib `json` only). The bundle entry next to it adds
# the wire skin; the module itself stays untouched by the kernel story.
import json


def normalize(text):
    """Canonical JSON: keys sorted, compact separators."""
    return json.dumps(json.loads(text), sort_keys=True, separators=(",", ":"))


def key_count(text):
    value = json.loads(text)
    if not isinstance(value, dict):
        raise ValueError("expected a JSON object")
    return str(len(value))
