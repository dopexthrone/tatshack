# Skill: Verify Domain Crate

**Purpose:** Audit a built crate against formalities and readiness for integration.

**When to use:** After a crate is implemented, before merging to main.

---

## Constraints (16 Formalities)

All 16 formalities apply. This verification ensures adherence.

---

## Process

### 1. Naming Audit (Semantic Precision #1)

For every public type/function/field, ask:

**Does this name unambiguously answer "What is this?"**

```
✓ BookingAgreement     (What: Contract between customer and artist)
✓ DepositLifecycle     (What: Money state machine)
✓ SessionArrivalLogic  (What: Handling customer arrival at session)
✗ Manager              (What? Unclear)
✗ Helper               (What? Too generic)
✗ Data                 (What? Could be anything)
✗ Object               (What? Could be anything)
```

**Action:** Rename any type/function that doesn't clearly state what it is.

### 2. Domain Isolation (Domain First #2)

Grep for infrastructure concerns:

```bash
# Should find NOTHING
grep -r "http\|HTTP\|Request\|Response" src/
grep -r "json\|JSON\|serde" src/
grep -r "database\|sql\|SQL\|query" src/
grep -r "unwrap()\|panic!()" src/  # panic only in tests
```

**If found:** Remove infrastructure. Move to adapter layer (not in domain crate).

### 3. Explicitness Audit (Explicitness #3)

State transitions must be visible:

```rust
// ✗ BAD: Hidden state change
impl BookingAgreement {
    pub fn process(&mut self) {
        self.date = some_calculation();  // Where did this come from?
    }
}

// ✓ GOOD: Explicit transition
impl DepositLifecycle {
    pub fn transition_to(
        &mut self,
        next_state: DepositState,
        reason: String,
    ) -> Result<(), BookingError> {
        // Transition is visible in function name and params
    }
}
```

**Action:** Ensure all state changes are explicit methods, not side effects.

### 4. Simplicity Audit (Simplicity #4)

Count concepts in the crate:

```
Booking crate concepts:
- BookingAgreement (entity)
- DepositLifecycle (state machine)
- PreConsultationData (entity)
- BookingTerms (value object)

= 4 concepts ✓ (minimal, focused)

If you have 10+ concepts, crate is too large. Split it.
```

**Action:** If crate is doing too much, split into multiple crates.

### 5. Cohesion Audit (Cohesion #5)

Every module must answer a single question:

```
booking_agreement.rs   → "Is customer/artist/date confirmed?"
deposit_lifecycle.rs   → "Where is the money?"
pre_consultation.rs    → "Is artist prepared?"

All three support "Can we proceed to consultation?"

✓ High cohesion
```

If modules don't support one business question, move them.

### 6. Determinism Audit (Determinism #6)

For every public method, verify:

```rust
// ✗ BAD: Non-deterministic
impl BookingAgreement {
    pub fn create_booking() -> Self {
        // Uses current time (DateTime::now() != deterministic)
        let now = DateTime::now();
        Self { created_at: now }
    }
}

// ✓ GOOD: Deterministic
impl BookingAgreement {
    pub fn new(
        customer_id: String,
        artist_id: String,
        consultation_date: DateTime,  // Passed in, not generated
    ) -> Result<Self, BookingError> {
        // Deterministic: same inputs always produce same output
    }
}
```

**Action:** Remove DateTime::now(), random generation, or any temporal coupling from domain logic.

### 7. Explainability Audit (Explainability #7)

Every validation error must explain why:

```rust
// ✗ BAD: No explanation
return Err(BookingError::InvalidDate);

// ✓ GOOD: Explains why and suggests fix
return Err(BookingError::DateAlreadyBooked(
    format!(
        "Date 2026-09-20 is already booked by artist {}. Try 2026-09-21 or contact studio.",
        artist_id
    )
));
```

**Action:** Ensure all errors carry explanatory messages.

### 8. Readability Audit (Readability #9)

Read the code aloud. Does it tell a story?

```rust
// ✗ BAD: Cryptic
let x = booking.d;
let y = x * 0.8;
if y > budget { reject(); }

// ✓ GOOD: Self-documenting
let booking_cost = booking.estimated_cost;
let customer_can_afford = booking_cost <= budget;
if !customer_can_afford {
    return Err(BookingError::BudgetInsufficient(...));
}
```

**Action:** Rename variables, add comments only if intent is unclear.

### 9. Deep Modules Audit (Deep Modules #10)

Public API should be small, implementation hidden:

```
Booking crate public API:
  - BookingAgreement::new()
  - BookingAgreement::lock()
  - DepositLifecycle::new()
  - DepositLifecycle::transition_to()
  - BookingError

Private (in domain, not exported):
  - validate_artist_exists()
  - validate_date_format()
  - DepositTerms (internal value object)

✓ 7 public items (small surface)
✓ Implementation hidden
```

**Action:** Anything not needed by other crates should be private.

### 10. Vocabulary Audit (Stable Vocabulary #11)

Same concept = same name everywhere:

```
✓ CONSISTENT:
  DepositState::Active (in DepositLifecycle)
  DepositState::Held (in DepositLifecycle)
  DepositState::Applied (in DepositLifecycle)

✗ INCONSISTENT:
  deposit.state = "active"
  deposit.status = Active  // Same concept, different name
  deposit.condition = "processing"
```

**Action:** Audit for synonyms. One concept = one name.

### 11. Mechanical Sympathy Audit (Mechanical Sympathy #12)

Check for wasteful allocations:

```rust
// ✗ BAD: Unnecessary allocation
pub fn get_reasons(&self) -> Vec<String> {
    self.state_history
        .iter()
        .map(|t| t.reason.clone())  // Cloning strings
        .collect()
}

// ✓ GOOD: Efficient
pub fn audit_trail(&self) -> Vec<&DepositStateTransition> {
    self.state_history.iter().collect()
}
```

**Action:** Use references where possible. Allocate only when necessary.

### 12. Architectural Stability Audit (Architectural Stability #13)

Domain logic is protected; implementation is flexible:

```
If you changed the domain (BookingAgreement, DepositLifecycle):
  - Did you update all tests?
  - Did you update documentation?
  - Will this break other crates that depend on this?
  
If you changed only implementation details:
  - No tests should need updating
  - No documentation should change
  - No breaking changes
```

**Action:** Ensure domain logic is isolated from implementation changes.

### 13. Local Reasoning Audit (Local Reasoning #14)

An engineer should understand this crate without reading other crates:

- [ ] README.md explains what this crate owns
- [ ] README.md explains what it doesn't own
- [ ] Doc comments on every public type explain its purpose
- [ ] Error enum is fully documented
- [ ] No references to external systems (no "see core crate" without context)

**Action:** Add documentation until crate is self-contained.

### 14. Evidence Audit (Evidence #15)

Every pattern/abstraction exists because of observed need:

```
✓ State machine for DepositLifecycle (observed: many possible states)
✓ ValidationError enum (observed: multiple failure modes)
✓ Result<T, Error> pattern (observed: operations can fail)

✗ Abstract trait for "Booking" (no observed second implementation)
✗ Generic helper function (used only once)
✗ Premature optimization (no profiling data)
```

**Action:** Remove patterns without evidence. Keep only what's needed.

### 15. Compilation & Tests

```bash
# Must pass
cargo build
cargo test
cargo clippy --all-targets

# Should have no warnings
cargo build 2>&1 | grep -i warning
cargo test 2>&1 | grep -i warning
```

**Action:** Fix all warnings.

### 16. Integration Check

Can this crate be used by other crates?

```
Booking crate should be usable by:
  - Session crate (to reference BookingAgreement)
  - Healing crate (to reference DepositLifecycle)
  - Automations (to reference PreConsultationData)
  
Test: Try importing from crate in another crate
  use tatshack_booking::{BookingAgreement, DepositLifecycle};
  
Should compile without errors.
```

**Action:** Verify crate can be imported and used.

---

## Checklist

- [ ] All public types have unambiguous names
- [ ] No infrastructure code (HTTP, SQL, serialization)
- [ ] All state transitions are explicit methods
- [ ] Crate answers one business question
- [ ] Every module is cohesive
- [ ] All methods are deterministic
- [ ] All errors explain why
- [ ] Code is readable without comments
- [ ] Public API is minimal
- [ ] Same concept = same name
- [ ] Allocations are efficient
- [ ] Domain logic is protected
- [ ] Crate is self-contained (local reasoning)
- [ ] Patterns exist due to observed need
- [ ] Compiles without warnings
- [ ] All tests pass
- [ ] Can be imported and used by other crates

---

## Failure Modes

**Crate fails verification if:**

1. Public type names are ambiguous → Rename
2. Infrastructure code present → Remove or move
3. Non-deterministic methods → Fix (remove randomness/time)
4. Errors don't explain → Add context
5. Too many public items → Privatize implementation
6. Circular dependencies → Refactor
7. Panic!() in domain logic → Return Result
8. Tests failing → Fix logic
9. Compiler warnings → Fix code
10. Can't be imported by other crates → Check visibility

Any failure blocks merge. Fix and re-verify.
