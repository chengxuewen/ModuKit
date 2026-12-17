// app.mjs - the "existing" pure-JS module the example wraps (adoption-followups
// B1). Nothing ModuKit-specific lives here: this is the kind of small helper a
// team already owns (built-in JSON only). The bundle entry next to it adds
// the wire skin; the module itself stays untouched by the kernel story.
export function normalize(text) {
  const value = JSON.parse(text);
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new Error('expected a JSON object');
  }
  const sorted = {};
  for (const key of Object.keys(value).sort()) {
    sorted[key] = value[key];
  }
  return JSON.stringify(sorted);
}

export function keyCount(text) {
  const value = JSON.parse(text);
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new Error('expected a JSON object');
  }
  return String(Object.keys(value).length);
}
