# Skill: Build Domain Entity

**Purpose:** Implement a single domain entity (struct) that encodes business knowledge with validation, invariants, and explainability.

**When to use:** Building any primary domain type (ProblemSpace, ApprovedDesign, SessionResult, etc.)

---

## Constraints (16 Formalities)

- **Semantic Precision (#1):** Name must unambiguously answer "What is this?"
- **Domain First (#2):** Structure reflects business reality, not infrastructure
- **Explicitness (#3):** All important state and transitions visible in type
- **Simplicity (#4):** Include only what the domain demands
- **Cohesion (#5):** Entity owns one business concept
- **Determinism (#6):** Validation is reproducible
- **Explainability (#7):** Every field justifies its existence
- **Readability (#9):** Type definition reads like domain documentation
- **Deep Modules (#10):** Private validation, public interface
- **Stable Vocabulary (#11):** Use exact domain terms consistently
- **Local Reasoning (#14):** Entity understood without global context
- **Software as Knowledge (#16):** Type encodes business rules as code

---

## Process

### 1. Define the Entity (What question does it answer?)

Before writing code, state clearly:

```
Entity: ProblemSpace

Question: What does the customer want to get tattooed, under what conditions?

Purpose: Structured representation of customer intent that's complete enough
for constraint analysis and design generation.

Owned by: ProblemSpace module
References: None (owned entities only)
```

### 2. Identify Required Fields (What makes this valid?)

Only include fields the domain demands. Ask for each:

- "Is this required for the entity to exist?"
- "Would the entity be ambiguous without it?"
- "Is this used in downstream business logic?"

If answer is "maybe" or "for future use," omit it. Progressive complexity.

**Example: ProblemSpace (Simple Input Entity)**

```
✓ aesthetic_intent (required: yes, must be specific enough to design)
✓ placement (required: yes, affects feasibility, healing)
✓ budget_cents (required: yes, hard constraint, affects options)
✓ available_weeks (required: yes, affects scheduling)
✓ skin_profile (required: yes, affects healing prediction)
✗ potential_designs (omit: that's DesignSpace's job)
✗ estimated_cost (omit: that's ExecutionPlan's job)
✗ artist_preference (omit: that's discovery/booking's job)
```

**Example: ConstraintGraph (Complex Analysis Entity)**

ConstraintGraph is different—it owns analysis output, not just input fields.

```
✓ feasibility (required: yes, is design possible at all?)
✓ constraints (required: yes, what limits exist?)
  ├─ Each has: category, statement, severity (hard/soft), reason
  └─ Derived from: anatomy, placement, healing physics, economics
✓ conflicts (required: yes, do constraints contradict each other?)
  ├─ Each has: which constraints conflict, resolution options
  └─ Used in: user guidance ("increase budget OR extend timeline")
✓ derived_from (required: yes, audit trail to ProblemSpace)
✗ recommended_design (omit: that's DesignSpace's job)
✗ cost_estimate (omit: that's ExecutionPlan's job)
✗ artist_availability (omit: that's discovery crate's job)

Note: ConstraintGraph doesn't generate designs—it only analyzes feasibility.
Generation happens in DesignSpace (next stage).
```

### 3. Choose Data Types (Not Strings for Everything)

- **String:** Only for open-ended customer input (aesthetic_intent, health_profile)
- **Enum:** For finite, known values (Style, Placement, SizeCategory)
- **NewType/Struct:** For domain concepts that have meaning (Budget, Timeline, SkinProfile)
- **Primitive:** For measurements (u32 for cents, dimensions)
- **Never Option<T>:** If it can be missing, the entity is invalid

### 4. Write the Struct with Documentation

```rust
/// ProblemSpace is the customer's structured intent.
///
/// It answers: What does the customer want to get tattooed, under what conditions?
///
/// Every field is required and validated. Missing information means invalid
/// ProblemSpace, not partial data. Use constructor to validate or error.
#[derive(Debug, Clone)]
pub struct ProblemSpace {
    /// Unique customer identifier (can be anonymous).
    pub customer_id: String,

    /// What the customer wants to see on their body.
    /// Must be specific enough to generate designs (10+ chars, rejects vague phrases).
    pub aesthetic_intent: String,

    /// Named body location (e.g., "outer ankle", not "somewhere visible").
    /// Must be recognized placement.
    pub placement: String,

    /// Budget in cents (use u32 to avoid floating point).
    /// Must be > 0. Customer's hard constraint.
    pub budget_cents: u32,

    // ... more fields following same pattern
}
```

### 5. Implement Validation Constructor

```rust
impl ProblemSpace {
    /// Construct a new ProblemSpace with full validation.
    ///
    /// Returns Ok(ProblemSpace) if all fields are valid and non-contradictory.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        customer_id: String,
        aesthetic_intent: String,
        // ... all fields
    ) -> Result<Self, ValidationError> {
        // Validate each field
        validate_aesthetic_intent(&aesthetic_intent)?;
        validate_placement(&placement)?;
        validate_budget(budget_cents)?;

        // Validate cross-field invariants
        validate_no_contradictions(...)?;

        Ok(Self { customer_id, ... })
    }
}
```

### 6. Define ValidationError Enum

```rust
#[derive(Debug, Clone)]
pub enum ValidationError {
    VagueAestheticIntent(String),
    InvalidPlacement(String),
    InvalidBudget(String),
    Contradiction(String), // photorealistic + $200 + large
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VagueAestheticIntent(msg) => write!(f, "Aesthetic intent too vague: {}", msg),
            // ... others
        }
    }
}

impl std::error::Error for ValidationError {}
```

### 7. Implement Validation Functions (Private)

Each function validates one concern:

```rust
fn validate_aesthetic_intent(intent: &str) -> Result<(), ValidationError> {
    let intent = intent.trim();

    if intent.is_empty() {
        return Err(ValidationError::VagueAestheticIntent(
            "Cannot be empty".to_string(),
        ));
    }

    // Reject common vague phrases
    let vague = ["something cool", "whatever", "i don't know"];
    if vague.iter().any(|p| intent.to_lowercase().contains(p)) {
        return Err(ValidationError::VagueAestheticIntent(
            "Too vague. Be specific: what subject? style? mood?".to_string(),
        ));
    }

    // Must be specific (min length)
    if intent.len() < 10 {
        return Err(ValidationError::VagueAestheticIntent(
            "Too short to be specific. Describe what you want.".to_string(),
        ));
    }

    Ok(())
}
```

### 8. Test All Invariants

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_problem_space() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala with fine lines".to_string(),
            "outer ankle".to_string(),
            50000, // $500
            12,    // 12 weeks
            // ... others
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_vague_aesthetic_intent() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "something cool".to_string(), // INVALID
            // ... others
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::VagueAestheticIntent(_) => (),
            e => panic!("Expected VagueAestheticIntent, got {:?}", e),
        }
    }

    #[test]
    fn test_contradiction_photorealistic_low_budget() {
        // Test that cross-field invariants catch contradictions
        let result = ProblemSpace::new(
            // ... photorealistic + large + $200
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(_) => (),
            _ => panic!("Expected Contradiction"),
        }
    }
}
```

---

## Checklist

Before marking entity complete:

- [ ] Name unambiguously answers "What is this?"
- [ ] Every field is required (no Option<T>)
- [ ] Every field has documentation explaining why it exists
- [ ] Constructor validates all fields
- [ ] Cross-field invariants are checked (contradictions caught)
- [ ] ValidationError enum covers all failure modes
- [ ] Each validation function has one responsibility
- [ ] Tests cover valid cases and all error paths
- [ ] Code is readable (future engineer understands without docs)
- [ ] No infrastructure references (no HTTP, SQL, frameworks)
- [ ] Entity is immutable (no mutators, only constructor)
- [ ] Type is deterministic (same input → same output always)

---

## Example: Completed Entity

See `crates/core/src/problem_space.rs` for full example.

Key takeaways:
- Name: Specific (ProblemSpace, not IntentData)
- Constructor: Validates everything
- Errors: Explain why, suggest fixes
- Tests: Cover happy path + all error cases
- Documentation: Explains what question it answers
- No Option<T>: Invalid state is impossible
