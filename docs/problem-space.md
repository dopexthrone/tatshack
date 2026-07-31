# Problem Space

## Definition

ProblemSpace is the structured representation of what a customer wants to get tattooed, under what conditions, and with what constraints they bring.

It answers: **What does the customer actually want?**

## Input

Raw customer information:
- Aesthetic intent (what they want to see on their body)
- References (images, styles, artists they admire)
- Placement (where on their body)
- Physical context (skin type, age, existing tattoos, scars)
- Availability (scheduling, frequency of sessions)
- Budget (financial constraint)
- Expectations (healing time, pain tolerance, longevity)
- Constraints (religious/cultural/professional restrictions)
- Health history (allergies, keloid tendency, medications)

## Output

A single, valid `ProblemSpace` struct that contains:
- Customer identity (anonymous or identified)
- Aesthetic requirements (style, mood, visual characteristics)
- Placement specification (body location, size range)
- Physical facts (skin profile, existing marks, scars)
- Temporal facts (sessions available, healing window)
- Economic facts (budget, payment terms)
- Health facts (allergies, conditions, medications)
- Explicit constraints (things that cannot be violated)

## Key Questions

1. **What makes a ProblemSpace valid?**
   - Is there enough information to move to constraint analysis?
   - Are all constraints explicitly stated?
   - Are contradictions resolved (e.g., customer wants photorealistic but has $200 budget)?

2. **What's negotiable vs. fixed?**
   - Budget might be flexible if design is compromised.
   - Placement is usually fixed.
   - Size might be negotiable.
   - Style is the anchor (photorealistic vs. geometric is a hard choice).

3. **What information is missing until it's too vague?**
   - "Something cool" is not a valid aesthetic intent.
   - "Somewhere on my body" is not valid placement.
   - "Cheap" is not valid budget.

4. **How do we handle conflicting customer desires?**
   - Customer wants photorealistic forearm tattoo with $200 budget.
   - Artist availability: 6 months out.
   - Customer wants it done in 2 weeks.
   - Which constraints win? How do we surface the conflict?

## Invariants

1. **Completeness:** A valid ProblemSpace has enough information to analyze constraints.
2. **Clarity:** Every statement in ProblemSpace is unambiguous or explicitly marked as ambiguous.
3. **Non-contradiction:** If contradictions exist (e.g., small budget, complex design, tight timeline), they're explicit.
4. **Traceability:** Every field traces back to customer input. No inferred data yet.
5. **Immutability:** Once formed, ProblemSpace doesn't change. New information → new ProblemSpace.

## What Does NOT Live Here

- Design options (that's DesignSpace)
- Feasibility analysis (that's ConstraintGraph)
- Recommendations (that's DesignSpace or ExecutionPlan)
- Healing predictions (that's downstream)
- Cost breakdowns (that's ExecutionPlan)

ProblemSpace is purely: **What the customer wants and their context.**

## Examples

### Example 1: Valid ProblemSpace

```
Customer: Alex
Aesthetic: Geometric mandala, black ink, high detail
Placement: Upper back, 4x4 inches
Skin: Fair, no scars, no existing tattoos
Health: No allergies, no keloid history
Budget: $500–$800
Timeline: Available weekends, wants completion within 3 months
Constraints: None (no professional/cultural restrictions)
```

**Why valid?** Enough specificity. No contradictions. Clear placement. Realistic budget for scope. Achievable timeline.

### Example 2: Invalid ProblemSpace

```
Customer: Pat
Aesthetic: Something cool
Placement: Somewhere visible
Skin: Normal, I guess
Budget: Cheap
Timeline: Soon
```

**Why invalid?** Almost every field is ambiguous. "Something cool" could mean photorealistic face, tribal, script. "Somewhere visible" could be arm, neck, hand. "Cheap" and "soon" are relative. "Normal skin" isn't a valid category.

**Refinement needed:** Ask Pat to bring references. Narrow placement to 3 options. Define budget in dollars. Define timeline in weeks.

### Example 3: Contradictory ProblemSpace

```
Customer: Jamie
Aesthetic: Photorealistic portrait of deceased parent (high detail, fine lines)
Placement: Ankle
Budget: $200
Timeline: 1 month
```

**Why problematic?** Photorealistic + ankle + $200 is infeasible. Ankle skin has less surface area for detail. Fine lines on ankle heal poorly (bone movement, friction). $200 is too low for this complexity. 1 month means artist availability is tight.

**Question for customer:** Which do we relax? Different placement? Simpler style? Higher budget? Longer timeline?

## Validation Rules

A ProblemSpace is valid if:

- [ ] Aesthetic intent is specific enough to generate designs
- [ ] Placement is named (not vague like "somewhere on my arm")
- [ ] Skin profile is documented
- [ ] Budget is a number, not a relative term
- [ ] Timeline is in concrete units (weeks, not "ASAP")
- [ ] Health history is stated (even if "no known conditions")
- [ ] Constraints are explicit (not implied)
- [ ] No two requirements directly contradict each other *or* contradictions are surfaced as decisions for customer

## Next Stage

Once ProblemSpace is valid, it flows to ConstraintGraph.

ConstraintGraph asks: **Given this ProblemSpace, what's actually feasible?**
