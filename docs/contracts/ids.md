# Node identifier contract — OrganEyes
Work order A-10. Authoritative definition of stable node IDs.
Referenced by B-01 (Node struct: stable id, layer enum, label, attributes map).

## Format

```
<kind>:<slug>
```

- `kind`: entity-type tag. `[a-z][a-z0-9-]{0,31}` — starts with a lowercase ASCII
  letter, then lowercase letters, digits, or hyphens. Max 32 chars.
  Examples: `person`, `org`, `product`, `domain`, `regulator`, `filing`, `competitor`, `channel`.
- `slug`: human-meaningful discriminator. `[a-z0-9][a-z0-9-]{0,62}` — starts with a
  lowercase ASCII letter or digit, then lowercase letters, digits, or hyphens. Max 63 chars.
- Separator: exactly one ASCII colon `:`.
- Total ID max length: **96 bytes** (32 + 1 + 63).
- Charset: ASCII only. No Unicode, no whitespace, no uppercase. IDs are case-sensitive
  and are always stored in canonical lowercase form.

The layer (HUMAN / TECHNICAL / JURISDICTIONAL / MARKET) is a separate enum field on
the Node — it is NOT embedded in the ID. Embedding the layer would duplicate state
and break ID stability when a node's layer assignment is corrected.

## Canonicalization (input → canonical ID)

Apply in order; if validation fails after canonicalization, reject the ID:

1. Strip leading/trailing whitespace.
2. Lowercase (ASCII).
3. Replace each maximal run of whitespace or underscores with a single `-`.
4. Validate against the grammar above, plus:
   - exactly one `:`; non-empty `kind` and `slug`
   - no leading/trailing `-` in either segment
   - no `--` (consecutive hyphens) in either segment

Canonicalization is deterministic: the same input always yields the same ID, and a
canonical ID canonicalizes to itself (idempotent).

## Stability rules

- IDs are immutable once assigned. A node's ID never changes.
- IDs are never reused: deleting a node tombstones its ID permanently.
- Two distinct nodes never share an ID (uniqueness enforced by the store, B-02).

## Valid examples

1. `person:sean-jordan`
2. `org:embed-ai-solutions-ltd`
3. `domain:managestrata-ca`

## Invalid examples

1. `Person:Sean-Jordan` — uppercase violates the charset; canonical form would be
   `person:sean-jordan`, but the raw string is not a valid ID as given.
2. `person:` — empty slug.
3. `person:sean jordan` — raw space violates the charset (canonicalization would map it
   to `person:sean-jordan`, which is a *different* valid ID, not this string).

## Rust mapping (for B-01)

`Node.id: String` (or a validated newtype) holding exactly the canonical form above.
Validation is a pure function over bytes; no allocation beyond the `String` itself.

---

# Edge identifier contract — OrganEyes
Work order A-11. Authoritative definition of stable edge IDs.
Referenced by B-02 (Edge struct: stable id, from/to node ids, relationship, confidence, source).

## Design decision

Edge IDs are **opaque digests**, not human-readable composites. Rationale:
node IDs are human-addressable (`person:sean-jordan`); edges are traversed, never
typed by hand. A composite like `person:a-owns-org:b` would embed three mutable-looking
segments, invite hand-construction (and forgery), and explode in length. The digest
makes identity a pure function of the claim triple — exactly what the neutrality
doctrine needs: the *claim* is the identity, sources are evidence for it.

## Format

```
edge:<64 lowercase hex chars>
```

- Literal prefix `edge:`.
- 64 chars = full SHA-256 hex digest, lowercase. No truncation: 64 hex chars keeps
  collision resistance at the hash's full strength; a shorter prefix would trade
  away the uniqueness guarantee for readability nobody needs.
- Total ID length: **69 bytes**, fixed.
- Charset: ASCII `[0-9a-f]` after the prefix. Validation regex: `^edge:[0-9a-f]{64}$`.

## Derivation (from endpoints + relationship)

Given canonical `from_id`, canonical `to_id` (both valid node IDs per the contract
above), and canonical `rel` (a relationship token from the controlled vocabulary,
B-06; lowercase, validated):

1. Canonicalize all three inputs first (node-ID canonicalization above; rel must
   already be a vocabulary member — unknown relationships are rejected at
   construction, B-02, never hashed).
2. Build the preimage bytes: `from_id + "\x00" + rel + "\x00" + to_id`, UTF-8 encoded.
   NUL separators are unambiguous: node IDs and rel tokens can never contain NUL
   (ASCII charset, no whitespace), so the preimage parses back to exactly one triple.
3. `digest = SHA-256(preimage)`, lowercase hex.
4. Edge ID = `"edge:" + digest`.

Derivation is deterministic: the same triple always yields the same ID, on any
machine, in any language. Edge IDs are **never caller-supplied** — the constructor
derives them. Accepting caller-supplied edge IDs would allow collisions and
impersonation of claims.

## Uniqueness rule

- **One edge per (from, rel, to) triple.** The triple is the identity.
- A second source asserting the *same* triple does NOT create a new edge — it
  appends to the edge's source attributions. Source multiplicity lives in
  attribution (B-03), not in identity. This is the neutrality doctrine made
  structural: the map holds one claim, many evidences.
- Distinct relationships between the same nodes are distinct edges:
  `(a, owns, b)` and `(a, advises, b)` hash differently.
- Direction is significant: `(a, employs, b)` ≠ `(b, employs, a)`. Symmetric
  relationships are a *query* concern (C/D workstreams), never an identity concern —
  the IDs stay distinct.
- Self-loops are valid: `from_id == to_id` is allowed (e.g. `org:acme` `owns`
  `org:acme` for a holding structure). The preimage still hashes uniquely.

## Stability rules

- IDs are immutable once assigned. An edge's ID never changes.
- IDs are never reused: deleting an edge tombstones its ID permanently.
- The digest binds the *canonical* triple: if a node's ID is corrected (it shouldn't
  be — node IDs are immutable), the edge is a different edge. In practice this never
  happens; it is stated so the invariant is explicit.

## Worked examples

Preimage uses NUL (`\x00`) separators; digests computed with SHA-256:

1. `person:founder` —`owns`→ `company:embed-ai`
   `edge:16b92558457d03b4ef1b99841140591fc3b62d6a20cdfda8e4f31c25b1ae29cc`
2. `company:embed-ai` —`owns`→ `product:managestrata`
   `edge:0504770598ee113abfc83813ded0f4f4b791cd7ef496971cbeba8a73d444873c`
3. Self-loop: `person:founder` —`advises`→ `person:founder`
   `edge:0707ea9938c5996abc5149e11291dd67bcf2fd36c2b91d1a4d23cf320d3ee500`

## Invalid examples

1. `edge:16B92558...` — uppercase hex is not canonical; validation rejects it.
2. `edge:16b92558` — truncated digest; must be exactly 64 hex chars.
3. `person:founder-owns-company:embed-ai` — composite form; not an edge ID. Hand-built
   composites are never valid edge IDs.
4. Any caller-supplied `edge:` ID passed to the constructor — rejected; the
   constructor derives, never accepts.

## Rust mapping (for B-02)

`Edge.id: String` holding exactly the canonical form above. Construction signature
takes `(from: &NodeId, rel: &Relationship, to: &NodeId)` and derives the ID via
SHA-256 — there is no code path that accepts a pre-built edge ID string. Validation
of an existing ID string (for deserialization) is a pure byte check against
`^edge:[0-9a-f]{64}$`; re-derivation from the triple is the stronger check and is
preferred wherever the triple is available.
