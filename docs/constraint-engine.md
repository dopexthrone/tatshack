# Constraint Engine

## Definition

ConstraintGraph analyzes a ProblemSpace and computes what's physically, anatomically, and practically feasible.

It answers: **What's actually possible?**

## Input

One valid ProblemSpace.

## Output

A ConstraintGraph containing:
- Feasibility bounds (size range, density range, etc.)
- Anatomical factors (bone proximity, nerve density, scar tissue, skin elasticity)
- Healing factors (expected healing time, complication risk by placement)
- Economic factors (minimum viable cost, artist availability)
- Style-specific factors (what technique works for this aesthetic on this placement)
- Derived constraints (if budget is $500, this rules out X, requires Y)

## Key Questions

1. **What factors constrain a tattoo?**
   - Anatomy (not all placements work for all designs)
   - Healing physics (some placements heal poorly; some skin types are problematic)
   - Economics (quality costs time; time has cost)
   - Technique (photorealistic requires different needle than geometric)
   - Artist expertise (not all artists excel at all styles)

2. **What's a hard constraint vs. a soft one?**
   - Hard: Bone directly under placement → certain needle won't work
   - Hard: Keloid history + high-risk placement → high complication risk
   - Soft: Tight budget → fewer colors, simpler design
   - Soft: Artist unavailable for 3 months → customer can wait or choose someone else

3. **How do we represent uncertainty?**
   - "This placement heals 85% perfectly, 10% with minor touch-up, 5% with complications"
   - Should this be a probabilistic model or a category (low/medium/high risk)?

4. **What do we know vs. guess?**
   - We know anatomy (published data)
   - We know healing patterns from similar placements
   - We *guess* how this specific customer will heal (based on skin profile + history)
   - We *guess* how the artist will execute (based on experience + reputation)

## Invariants

1. **Derived from ProblemSpace only.** No external data. No assumptions beyond the ProblemSpace.
2. **Immutable once computed.** Constraints don't change mid-consultation. New info → recompute.
3. **Traceable.** Every constraint has a reason in code. "Why can't this design be larger?" → Answer: "Ankle bone proximity + fine-line healing on ankle"
4. **Conservative.** When uncertain, flag as constraint, not assumption. Better to mark as difficult than to blindly proceed.
5. **Non-contradictory.** The ConstraintGraph itself must be logically consistent. If it's impossible to satisfy all constraints, this must be explicit.

## What Does NOT Live Here

- Design options (DesignSpace generates those)
- Recommendations (ExecutionPlan makes specific choices)
- Customer preferences (that's ProblemSpace)
- Actual execution details (that's ExecutionPlan)

ConstraintGraph is: **Analysis of feasibility.**

## Examples

### Example 1: Ankle Mandala

**Input ProblemSpace:**
```
Aesthetic: Geometric mandala, black ink
Placement: Ankle, 3x3 inches
Skin: Fair, no scars
Budget: $500
Timeline: 1 month
```

**ConstraintGraph Output:**
```
Feasibility: HIGH (ankle mandalas are common, budget adequate)

Anatomical Constraints:
  - Ankle has thin skin over bone
  - Fine lines on ankle have 15% touch-up rate
  - Bone proximity limits needle depth variation

Healing Constraints:
  - Ankle healing: 4-6 weeks (normal)
  - High-movement area → potential for line blur
  - Friction from shoes → monitor for color loss

Economic Constraints:
  - 3x3 geometric at quality standard: $400-$600
  - Budget allows 1-2 touch-up sessions
  - Timeline allows artist selection (not urgent)

Style-Specific Constraints:
  - Geometric + black ink: Standard technique
  - Fine lines recommended: 5RL or 7RL needle
  - No color gradation: Simpler execution
```

### Example 2: Forearm Photorealistic Portrait

**Input ProblemSpace:**
```
Aesthetic: Photorealistic portrait, color
Placement: Forearm, 4x6 inches
Skin: Fair with some acne scars
Budget: $300
Timeline: 3 months
```

**ConstraintGraph Output:**
```
Feasibility: LOW (many constraints conflict)

Anatomical Constraints:
  - Forearm has good canvas for detail
  - Acne scars: Design must work around scars or cover them
  - Scar tissue takes ink differently → color inconsistency risk

Healing Constraints:
  - Forearm movement during healing: High (arm bends constantly)
  - Color photorealistic: High healing complexity
  - Expected healing: 6-8 weeks minimum

Economic Constraints:
  - Photorealistic color portrait: $800-$1500 minimum
  - Budget is $300 → CONFLICT
  - High detail means artist must be experienced (expensive)

Style-Specific Constraints:
  - Photorealistic requires: Very fine needles (3RL, single needle), color blending, shading
  - Touch-ups essential: Plan for 2-3 sessions
  - Artist experience: Critical

Conflicts to Resolve:
  ❌ Budget ($300) insufficient for scope
  ❌ Timeline (3 months) tight for photorealistic + touch-ups
  ❌ Scars in forearm change how portrait lands
```

## Derivation Rules

Constraints derive from:

1. **Anatomy database:** Publish known facts about each body placement (healing rate, bone proximity, nerve density, etc.)
2. **Technique matrix:** For each style (geometric, photorealistic, watercolor, etc.) and placement, what are known constraints?
3. **Skin profile rules:** Fair skin, dark skin, sensitive skin, keloid history—each has different healing profiles.
4. **Budget model:** Link design complexity to cost. "Photorealistic" costs more than "line art."
5. **Timeline model:** How long do different styles/sizes take? What's the healing window?
6. **Artist factors:** If we know artist specializations, use them. If not, use generic best-practice.

## Output Format

ConstraintGraph should output:

```
{
  feasibility: "HIGH" | "MEDIUM" | "LOW" | "IMPOSSIBLE",
  reason: "string explaining feasibility",
  
  constraints: [
    {
      category: "anatomical" | "healing" | "economic" | "technique" | "timeline",
      statement: "string describing the constraint",
      severity: "hard" | "soft",
      reason: "why this constraint exists",
      impact: "what design choices does this rule out?"
    }
  ],
  
  conflicts: [
    {
      between: ["constraint_A", "constraint_B"],
      resolution_options: [
        "increase budget",
        "extend timeline",
        "change placement",
        "simplify design"
      ]
    }
  ]
}
```

## Next Stage

Once ConstraintGraph is computed, it flows to DesignSpace.

DesignSpace asks: **What are all valid design options that satisfy these constraints?**
