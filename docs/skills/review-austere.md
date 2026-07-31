# Skill: Austere Review

**Purpose:** Minimal essential checklist to guarantee engineering quality before shipping.

**When to use:** Before approving any crate for integration. Manual review only—no ceremony.

---

## Essential Checks (7 items)

Only these 7 matter. Everything else is noise.

### 1. No Option<T> Dumping
- Required fields are required (no `Option<T>` for "maybe someday")
- If it can be missing, the entity is invalid, not partial
- Invalid state must be impossible at compile time

**Check:** Grep for `Option<` in struct fields. If found, ask: "Why is this optional? Can we move it to next stage or reject it?"

### 2. Validation at Construction
- Constructor returns `Result<Self, Error>`
- All invariants checked before object exists
- Invalid input is rejected, not stored

**Check:** Does every `pub fn new()` return `Result`? Can you construct an invalid entity? If yes, it's broken.

### 3. Immutability Enforced
- Fields are private (if mutation matters)
- No setters (only constructor, optional lock method)
- Can't accidentally mutate after creation

**Check:** Can you call `.field = value` after construction? If yes, it's broken.

### 4. Determinism Only
- Same input always produces same output
- No `DateTime::now()`, `rand::random()`, UUID generation
- No calling external APIs at construction

**Check:** Run `new()` twice with same args. Do you get identical objects? If no, it's broken.

### 5. No Infrastructure Code
- Zero HTTP/Request/Response
- Zero JSON/serde
- Zero SQL/database
- Pure domain logic only

**Check:** Grep for `http`, `json`, `serde`, `sql`, `database`. If found in entity, it's broken.

### 6. Errors Explain Why
- Every error variant has a `String` message
- Messages show actual values, not templates
- Customer can understand the error without code context

**Check:** Does `ValidationError::InvalidBudget` say why, or just "invalid"? Can you understand what went wrong without reading the code?

### 7. Tests Cover Both Paths
- Happy path (valid input → success)
- Error path (invalid input → specific error)
- At least one test per error variant

**Check:** For each error enum variant, does at least one test trigger it and verify the error message?

---

## How to Review

1. Read the entity file (start to finish)
2. Check all 7 items
3. If all 7 pass, entity is approved
4. If any fail, list the specific violation (file:line, what's wrong)

---

## Common Violations

**Violation 1: Option<T> dumping**
```rust
pub struct BookingAgreement {
    pub deposit_amount: Option<u32>,  // ❌ Why optional?
}
```
→ Reject: deposit is required or agreement is invalid.

**Violation 2: No validation**
```rust
pub fn new(deposit: u32) -> Self {  // ❌ Returns Self, not Result
    Self { deposit }
}
```
→ Reject: can construct with deposit=0 (invalid).

**Violation 3: Mutable fields**
```rust
pub struct BookingAgreement {
    pub locked: bool,  // ❌ Can mutate after creation
}
```
→ Reject: field should be private, lock() should set it.

**Violation 4: Non-determinism**
```rust
pub fn new() -> Result<Self, Error> {
    let id = uuid::Uuid::new_v4();  // ❌ Random
    Ok(Self { id })
}
```
→ Reject: same call produces different id every time.

**Violation 5: Infrastructure leakage**
```rust
pub fn new() -> Result<Self, Error> {
    let client = reqwest::Client::new();  // ❌ HTTP library
    client.post("...").await?;  // ❌ External call
    Ok(Self { ... })
}
```
→ Reject: domain entity doesn't touch HTTP.

**Violation 6: Vague errors**
```rust
ValidationError::InvalidBudget(String)  // Message says "Budget must be > 0"
// But actual call was: new(..., budget=200)
// Error: "Budget must be > 0"  // ❌ Shows template, not actual value
```
→ Reject: error should say "Budget $2.00 is below minimum $5.00".

**Violation 7: Incomplete tests**
```rust
pub enum ValidationError {
    InvalidBudget(String),
    InvalidTimeline(String),
    Contradiction(String),
}
// Tests only check InvalidBudget
// ❌ Other variants untested
```
→ Reject: need tests for InvalidTimeline and Contradiction.

---

## If All 7 Pass

Entity is approved. Ship it.

No more review needed. Trust the tests and the engineering.

---

## If Any Fail

List violations (file:line:what). Send back to builder. No approval until fixed.

---

## Non-Negotiable

These 7 checks are not optional. Every crate must pass all 7.

If something seems important but isn't in the 7, add it here (update the skill).

But don't invent new checks. Stick to these 7.
