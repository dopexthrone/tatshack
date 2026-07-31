# Skill: Build Domain Crate

**Purpose:** Assemble a cohesive crate containing related domain entities and their business logic.

**When to use:** Packaging domain entities into a reusable module (core, booking, healing, discovery).

---

## Constraints (16 Formalities)

- **Cohesion (#5):** Crate owns one business capability
- **Domain First (#2):** No infrastructure (no HTTP, SQL, frameworks)
- **Deep Modules (#10):** Public API is minimal, implementation hidden
- **Local Reasoning (#14):** Understand crate without reading whole repo
- **Explicitness (#3):** Dependencies flow inward (explicit)
- **Semantic Precision (#1):** Crate name answers "What capability?"
- **Architectural Stability (#13):** Crate is domain logic, implementations adapt to it
- **Software as Knowledge (#16):** Crate encodes a business domain area

---

## Process

### 1. Define Crate Responsibility (What capability does this own?)

```
Crate: booking

Responsibility: Model the agreement between customer and artist.

Entities:
  - BookingAgreement (contract)
  - DepositLifecycle (money state machine)
  - PreConsultationData (prep work)

Does NOT own:
  - Customer discovery (that's discovery crate)
  - Design (that's core crate)
  - Healing tracking (that's healing crate)

Dependencies:
  - Depends on: core (for imports like CustomerId, ArtistId)
  - Depended on by: session, healing, post-session-automation crates
```

### 2. Create Crate Structure

```
crates/booking/
├── Cargo.toml
├── src/
│   ├── lib.rs          (public API)
│   ├── booking_agreement.rs
│   ├── deposit_lifecycle.rs
│   ├── pre_consultation.rs
│   └── error.rs        (BookingError enum)
└── tests/
    └── integration_tests.rs
```

### 3. Write Cargo.toml

```toml
[package]
name = "tatshack-booking"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
tatshack-core = { path = "../core" }  # Only depends on core

[dev-dependencies]
```

### 4. Define Public API (Minimal Surface)

`src/lib.rs` exports only what's essential:

```rust
//! Booking crate: Customer-artist agreement and deposit lifecycle.
//!
//! This crate models the process of booking a consultation and managing the
//! deposit that secures the appointment.
//!
//! Main types:
//! - BookingAgreement: The contract
//! - DepositLifecycle: Money state machine
//! - BookingError: All possible failures

mod booking_agreement;
mod deposit_lifecycle;
mod pre_consultation;
mod error;

// Public API (what other crates can use)
pub use booking_agreement::BookingAgreement;
pub use deposit_lifecycle::{DepositLifecycle, DepositState};
pub use error::BookingError;

// Not exported:
// - Internal helpers (private mod utils)
// - Validation functions (private, used by entities)
// - Intermediate types (private)
```

### 5. Group Entities by Business Concept (One Entity per File)

**booking_agreement.rs** — The contract

```rust
/// BookingAgreement represents the locked contract between customer and artist.
///
/// Once locked, artist and date cannot change without explicit re-booking.
///
/// This type ensures:
/// - Customer and artist are confirmed
/// - Consultation date/time is set
/// - Terms are explicit (cancellation, rebook policy)
/// - No ambiguity
#[derive(Debug, Clone)]
pub struct BookingAgreement {
    // ... fields
}

impl BookingAgreement {
    pub fn new(...) -> Result<Self, BookingError> { ... }
    pub fn lock(&mut self) { ... }
    pub fn is_locked(&self) -> bool { ... }
}
```

**deposit_lifecycle.rs** — State machine

```rust
/// DepositLifecycle tracks money from creation through application/refund.
///
/// State machine ensures:
/// - Valid transitions only
/// - Audit trail preserved
/// - Reason recorded for every change
#[derive(Debug, Clone)]
pub struct DepositLifecycle {
    // ... fields
}

impl DepositLifecycle {
    pub fn new(...) -> Self { ... }
    pub fn transition_to(...) -> Result<(), BookingError> { ... }
}
```

**pre_consultation.rs** — Preparation work

```rust
/// PreConsultationData is what the artist prepares before consultation.
///
/// Ensures artist has reviewed customer references and prepared thoughts.
#[derive(Debug, Clone)]
pub struct PreConsultationData {
    // ... fields
}
```

**error.rs** — All failures

```rust
/// All errors that can occur in booking workflow.
#[derive(Debug, Clone)]
pub enum BookingError {
    InvalidArtist(String),
    DateAlreadyBooked(String),
    DepositRequired(String),
    TransitionNotAllowed(String),
    // ... others
}
```

### 6. Define Module Boundaries

Clear imports, no circular dependencies:

```
booking_agreement.rs
  └─ imports from: core (ArtistId, CustomerId)
  
deposit_lifecycle.rs
  └─ imports from: core (BookingId)
                   booking_agreement.rs (DepositTerms)
  
pre_consultation.rs
  └─ imports from: core (ImageUrl, BookingId)
                   booking_agreement.rs (BookingAgreement)

lib.rs
  └─ imports from: all of the above (re-exports)
```

No circular imports. Dependencies flow inward.

### 7. Test Organization

```rust
// Unit tests in each file (private mod tests)
// at the bottom of booking_agreement.rs:
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_booking_agreement_valid() { ... }
    
    #[test]
    fn test_booking_agreement_missing_date() { ... }
}

// Integration tests in tests/integration_tests.rs
#[test]
fn test_booking_workflow_end_to_end() {
    // Create booking → lock → transition deposit → verify
    let mut booking = BookingAgreement::new(...).unwrap();
    booking.lock();
    assert!(booking.is_locked());

    let mut deposit = DepositLifecycle::new(...);
    deposit.transition_to(DepositState::Held, ...).unwrap();
    assert_eq!(deposit.state, DepositState::Held);
}
```

### 8. Documentation (What question does each entity answer?)

Every public type has doc comments:

```rust
/// BookingAgreement answers: Is there a confirmed date with explicit terms?
///
/// The agreement locks customer, artist, date, and terms once signed.
/// After locking, only explicit re-booking changes it.
///
/// # Example
/// ```ignore
/// let booking = BookingAgreement::new(
///     customer_id: "c1",
///     artist_id: "a1",
///     date: DateTime::...,
///     terms: BookingTerms { ... },
/// )?;
///
/// booking.lock(); // Now immutable
/// assert!(booking.is_locked());
/// ```
///
/// # Errors
/// Returns [BookingError] if:
/// - Artist ID is unknown
/// - Date is already booked
/// - Terms are incomplete
pub struct BookingAgreement { ... }
```

---

## Checklist

Before marking crate complete:

- [ ] Crate name clearly states capability (booking, not booking_system)
- [ ] README.md explains what this crate owns and what it doesn't
- [ ] lib.rs exports only public API (minimal surface)
- [ ] All entities have doc comments explaining their question
- [ ] No infrastructure code (no HTTP, SQL, serialization)
- [ ] Dependencies flow inward (imports from core, not from other feature crates)
- [ ] No circular dependencies
- [ ] One entity per file (cohesion)
- [ ] All errors in error.rs
- [ ] Unit tests in each module
- [ ] Integration tests in tests/ directory
- [ ] All public types are deterministic
- [ ] All validation is explicit (Result<T, Error>)
- [ ] No unwrap() or panic!() in domain logic
- [ ] Code compiles without warnings
- [ ] All tests pass

---

## Example: Minimal Booking Crate

```
crates/booking/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── booking_agreement.rs
│   ├── deposit_lifecycle.rs
│   └── error.rs
└── tests/
    └── booking_workflow_test.rs
```

**lib.rs:**
```rust
pub use booking_agreement::BookingAgreement;
pub use deposit_lifecycle::{DepositLifecycle, DepositState};
pub use error::BookingError;
```

**booking_agreement.rs:**
```rust
pub struct BookingAgreement {
    pub customer_id: String,
    pub artist_id: String,
    pub consultation_date: DateTime,
    locked: bool,
}

impl BookingAgreement {
    pub fn new(...) -> Result<Self, BookingError> { ... }
    pub fn lock(&mut self) { self.locked = true; }
    pub fn is_locked(&self) -> bool { self.locked }
}
```

**error.rs:**
```rust
pub enum BookingError {
    InvalidArtist(String),
    DateAlreadyBooked(String),
}
```

Simple, clear, reusable.
