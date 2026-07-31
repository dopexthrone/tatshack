# Design Engine

## Definition

DesignSpace generates all design options that satisfy the ConstraintGraph.

It answers: **What are all valid designs we could execute?**

## Input

One ConstraintGraph.

## Output

A DesignSpace containing:
- Multiple design options, each satisfying all hard constraints
- Variations for each option (size, complexity, color, technique)
- Feasibility score for each option (how well it fits within soft constraints)
- Trade-off analysis (size vs. detail, color vs. cost, etc.)

## Key Questions

1. **How do we generate designs systematically?**
   - By style template? (geometric, photorealistic, watercolor, etc.)
   - By placement-specific patterns? (what works on ankles, what works on chests?)
   - By reference images + constraint filtering?
   - By compositional rules? (balance, negative space, flow with body anatomy?)

2. **What counts as a distinct design vs. a variation?**
   - Same subject, different size: Same design, different variation
   - Same subject, different style: Different design
   - Same geometric pattern, different orientation: Same design, different variation

3. **How do we handle style tradeoffs?**
   - Photorealistic costs more than outline
   - Watercolor heals less predictably
   - Black-and-gray is more forgiving than color
   - These create a spectrum of options

4. **What makes a design feasible vs. just possible?**
   - Feasible: All hard constraints satisfied, soft constraints mostly satisfied
   - Possible but hard: Soft constraints violated, but customer can accept the risk
   - Infeasible: Hard constraints violated, cannot proceed

5. **How do we score designs?**
   - By how well they fit the ProblemSpace aesthetic (customer preference)?
   - By how well they satisfy ConstraintGraph (safety/quality)?
   - By customer budget fit?
   - These might conflict. How do we balance?

## Invariants

1. **All designs satisfy hard constraints.** No exceptions.
2. **Soft constraints are noted.** If a design violates a soft constraint, the violation is documented.
3. **Variety.** DesignSpace should generate multiple distinct options (at least 2-3 different styles/approaches if possible).
4. **Traceability.** Each design option explains why it satisfies the constraints.
5. **No ranking yet.** DesignSpace presents options. Customer selects. ExecutionPlan ranks them for cost/feasibility.

## What Does NOT Live Here

- The customer's choice (that happens in selection)
- Execution details (that's ExecutionPlan)
- Estimated cost (that's ExecutionPlan)
- Healing prediction (that's downstream)
- Recommendation ("you should pick this one") — just present options

DesignSpace is: **Generation of valid options.**

## Examples

### Example 1: Ankle Mandala (revisited)

**Input ConstraintGraph:**
```
Hard Constraints:
  - Mandala must fit 3x3 inch area
  - Must be black ink (customer stated)
  - Needle: 5RL or 7RL (fine lines on ankle)

Soft Constraints:
  - Budget $500 (allows touch-ups)
  - Timeline 1 month (feasible)
```

**DesignSpace Output:**

```
Design Option 1: Symmetrical Mandala
  - Concentric circles with petal details
  - Fits 3x3 area perfectly
  - Classic, timeless aesthetic
  - Healing: Well-understood pattern (low risk)
  - Notes: No soft constraint violations

Design Option 2: Asymmetrical Mandala
  - Same concentric core, petals sweep one direction
  - Fits 3x3 area with flow down ankle
  - More dynamic, follows body anatomy
  - Healing: Fine lines on outer sweep (slight touch-up risk)
  - Notes: Minor soft constraint: Slight asymmetry may require touch-up

Design Option 3: Minimalist Mandala
  - Single mandala outline (negative space mandala)
  - Smaller (2.5x2.5), can scale up
  - Simpler execution, lower cost
  - Healing: Less ink, heals faster
  - Notes: Different aesthetic (less detail, more minimalist)
```

### Example 2: Forearm Portrait (revisited from Constraint doc)

**Input ConstraintGraph:**
```
Feasibility: LOW

Hard Constraints:
  - CONFLICT: Budget is $300, photorealistic costs $800+
  - Acne scars must be worked around

Soft Constraints:
  - Forearm movement during healing (high risk for fine work)
  - Timeline 3 months (tight for multi-session photorealistic)
```

**DesignSpace Output:**

```
NO VALID DESIGNS (Hard constraints unresolvable)

Reason: Budget conflicts with aesthetic scope.

Options to resolve conflict:

Option A: Keep Photorealistic Aesthetic, Change Parameters
  - Reduce size (2x3 instead of 4x6): $400-600
  - Reduce detail (painterly instead of photorealistic): $400-600
  - Monochrome instead of color: $500-700
  - Timeline extends to 4-6 months for touch-ups

Option B: Keep Budget ($300), Change Aesthetic
  - Minimalist line portrait (simple outlines): Feasible
  - Symbolic representation instead of literal: Feasible
  - Smaller size (2x2): Feasible
  - Still requires ~2 sessions for quality result

Option C: Keep Budget, Aesthetic, Change Placement
  - Back placement: More healing time, thicker skin, heals better
  - Chest placement: Less movement, better for detail
  - Forearm not suitable for photorealistic at this budget

Decision Required: Customer must choose which constraint to relax.
```

## Generation Strategy

If we had a design generation system, it might work like:

1. **Style templates:** Given aesthetic (geometric, photorealistic, etc.), load template patterns
2. **Constraint filtering:** Apply hard constraints (size, placement, no-color, etc.) to eliminate invalid options
3. **Variation generation:** For remaining options, generate size/complexity variations
4. **Feasibility scoring:** Score each option against soft constraints
5. **Diversity:** If only 1-2 options remain, try different style approaches

## Output Format

```
{
  designs: [
    {
      id: "design_001",
      style: "geometric" | "photorealistic" | "watercolor" | etc,
      description: "string describing the design",
      subject: "mandala", "portrait", "animal", etc,
      complexity: 1-10,
      estimated_size: "3x3 inches",
      
      constraint_satisfaction: {
        hard_constraints: ["✓", "✓", "✓"],
        soft_constraint_violations: [],
        feasibility_score: 0.95
      },
      
      notes: "string explaining any trade-offs or risks"
    }
  ],
  
  decision_required: true | false,
  conflicts: ["list", "of", "unresolved", "conflicts"] // if any
}
```

## Next Stage

Customer selects one design from DesignSpace. Selection flows to ExecutionPlan.

ExecutionPlan asks: **How exactly do we execute this design?**
