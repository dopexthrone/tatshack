# Execution Plan

## Definition

ExecutionPlan takes an ApprovedDesign and produces exact, step-by-step instructions for the artist.

It answers: **How do we execute this design, exactly?**

## Input

One ApprovedDesign (selected from DesignSpace).

## Output

An ExecutionPlan containing:
- Needle specifications (size, grouping, type)
- Voltage/power settings for equipment
- Ink specifications (brand, color codes if applicable)
- Stroke sequence (in what order do we execute)
- Session breakdown (if multi-session, which parts in which sessions)
- Timing (estimated duration per session)
- Artist notes (specific technique choices, placements of guides, etc.)
- Touch-up plan (what will likely need touch-up, when to schedule)
- Customer prep/aftercare instructions

## Key Questions

1. **What needle size is right for this design?**
   - Fine detail: 3RL or single needle
   - Bold lines: 7RL, 9RL
   - Shading: Larger configs (9M1, 11M1, etc.)
   - Trade-off: Larger needle faster but less control

2. **How many sessions are needed?**
   - Size + complexity + customer healing history
   - Are there high-risk areas that need conservative approach?
   - Can we fit whole design in one session or split it?

3. **What's the exact stroke order?**
   - Outlines first, then details?
   - Left to right, top to bottom?
   - Anatomy-aware (avoid swelling areas)?
   - Different for different styles

4. **How do we mitigate common failures?**
   - Ankle tattoos lose edge definition → extra bold outline
   - Chest tattoos distort if client tenses → specific guidance
   - Fine lines on high-movement areas → frequent recalibration
   - Scars → special technique to compensate

5. **What's the touch-up strategy?**
   - Some designs always need touch-up
   - Some placements heal unpredictably
   - Plan ahead for when/what to touch up

## Invariants

1. **One-to-one mapping to ApprovedDesign.** ExecutionPlan executes exactly that design, not interpretations.
2. **Measurable specifications.** Needle size in RL count. Voltage in numbers. Timing in minutes. No vague "medium voltage" or "normal pace."
3. **Safety-first.** If technique is risky (e.g., scalp tattoo), call it out explicitly. Customer must consent to known risks.
4. **Artist skill-aware.** Plan should be executable by a competent artist in that style. It should also note skill requirements ("requires photorealistic experience").
5. **Achievable in stated timeline.** If plan requires 10 hours and customer has 1 session, that's a failure. Replan.

## What Does NOT Live Here

- Design generation (that was DesignSpace)
- Constraint analysis (that was ConstraintGraph)
- Customer preferences (that was ProblemSpace)
- Actual session outcome (that's SessionResult)
- Healing tracking (that's HealingProfile)

ExecutionPlan is: **Exact instructions for artist.**

## Examples

### Example 1: Ankle Mandala (Full Plan)

**Input ApprovedDesign:**
```
Style: Symmetrical Mandala
Size: 3x3 inches
Ink: Black only
Placement: Outer ankle
```

**ExecutionPlan Output:**

```
EXECUTION PLAN: Ankle Mandala

NEEDLE SPECS
  - Outline: 5RL (fine lines for mandala detail)
  - Detail fill: 7RL (concentric circles)
  - No shading (customer wants clean black)

VOLTAGE
  - Setup: 7.5-8V (steady fine lines on ankle)
  - Calibration: Check at 5-min marks (ankle moves easily)

INK
  - Brand: [Specify brand used in artist's shop]
  - Color: Pure black (no gray mixing)
  - Quantity: ~5ml estimated

SESSION BREAKDOWN
  Session 1 (3-4 hours):
    - Placement guide (stencil on ankle)
    - Outer circle outline (5RL)
    - Inner petal outlines (5RL)
    - Risk: Outer swelling common on ankle; monitor
    - Breaks: Every 45 min for client/skin recovery
  
  Session 2 (2-3 hours, 4-6 weeks later):
    - Touch-up (if needed) for edge definition
    - Fine detail sharpening (5RL)
    - Color depth check

STROKE SEQUENCE
  1. Outer circle (full circumference, steady hand)
  2. Inner circle (concentric)
  3. Petal guide marks (light)
  4. Petal outline (5RL, careful on curves)
  5. Fill petals with 7RL (concentric shading effect)
  6. Final detail pass (7RL, accent lines)

ANKLE-SPECIFIC NOTES
  - Ankle bone proximity: Expect slight swelling after 20 min
  - Ankle movement: Client will naturally tense; ask for frequent stretches
  - Skin type on ankle: Thinner; use lighter pass pressure than standard
  - Healing on ankle: 5-7 days for scabbing; line definition common in week 2

TIMING
  - Total session 1: 3-4 hours
  - Total session 2 (touch-up): 1-2 hours
  - Recovery: Full healing 4-6 weeks

TOUCH-UP PLAN
  - Expected touch-up needed: Yes (high-movement area)
  - When: 4-6 weeks post-session
  - What: Edge definition on outer circle, petal points
  - Prep: Schedule during consultation; many clients forget

CUSTOMER PREP/AFTERCARE
  - Before: No caffeine/alcohol 24h, eat well, hydrate
  - During: Breaks every 45 min, ask questions
  - After Day 1-3: Wash gently 2x/day with mild soap, pat dry, apply lotion sparingly
  - After Day 4-14: Continue washing, lotion, avoid soaking/sweating
  - Footwear: Soft socks/shoes only for 2 weeks (friction risk on ankle)
  - Activity: No running/intense exercise for 7 days
```

### Example 2: Back Piece (Multi-Session)

**Input ApprovedDesign:**
```
Style: Watercolor phoenix
Size: 6x8 inches
Placement: Upper back
Color: Reds, oranges, yellows
```

**ExecutionPlan Output:**

```
EXECUTION PLAN: Back Phoenix Watercolor

SESSION STRUCTURE (3 sessions)
  Session 1: Outline + base colors (4-5 hours)
  Session 2: Secondary colors + detail (3-4 hours, 4 weeks later)
  Session 3: Touch-up + final shading (2 hours, 8 weeks after Session 1)

NEEDLE SPECS
  Session 1:
    - Outline: 5RL (phoenix contour)
    - Base color fill: 9M1 (large, smooth color lay-in)
  
  Session 2:
    - Detail work: 7RL (secondary colors, blending)
    - Shading: 9M1 + 11M1 (depth effects)
  
  Session 3:
    - Touch-up: 5RL (any fine lines needing sharpening)
    - Final blending: 9M1 (watercolor effect smoothing)

INK
  - Base: Black for outline
  - Colors: Red, orange, yellow, white (watercolor effect needs white)
  - Brand: [Specify]
  - Watercolor technique note: Requires artist expertise in color transition

BACK-SPECIFIC NOTES
  - Back anatomy: Scapula, spine proximity; design avoids direct spine
  - Back movement: Moderate during healing (unlike forearm/ankle)
  - Back healing: Excellent, thick skin (lower complication risk)
  - Watercolor on back: Requires frequent color blending; takes longer per session

SESSION 1 DETAIL (Outline + Base)
  Timeline: 4-5 hours
  Needle: 5RL outline, 9M1 fill
  
  Steps:
    1. Stencil placement on back (ensure client can view in mirror)
    2. Outline phoenix contour (5RL, slow deliberate strokes)
    3. Base color lay-in (9M1, red primary)
    4. Transition zones (orange over red, blending edges)
    5. Yellow highlights (sparse, watercolor effect)
  
  Breaks: Every 60 min (back can handle longer than ankle)
  Pain management: Back less sensitive than ribs; standard approach

SESSION 2 DETAIL (Secondary + Depth, 4 weeks post-Session 1)
  Timeline: 3-4 hours
  Needle: 7RL detail, 9M1 + 11M1 shading
  
  Steps:
    1. Assess Session 1 healing (check for color loss areas)
    2. Add secondary colors (darker reds, burnt orange)
    3. Blend zones (9M1 feathering)
    4. Depth shading (11M1 on darker areas)
    5. White accents (watercolor effect highlights)
  
  Notes: This session is where watercolor "read" solidifies

SESSION 3 DETAIL (Touch-up + Final Polish, 8 weeks post-Session 1)
  Timeline: 2 hours
  Needle: 5RL + 9M1
  
  Steps:
    1. Assess Sessions 1-2 healing over full 8 weeks
    2. Touch-up any line definition loss (5RL)
    3. Final color smoothing (9M1, feathering passes)
    4. Client review in mirror before finishing

TOUCH-UP PLAN
  - Common touch-up: Color smoothing (watercolor technique requires this)
  - Timing: 12 weeks post-Session 1
  - Duration: 1-2 hours
  - Cost: Typically included in multi-session design contract

CUSTOMER PREP/AFTERCARE (Unique for Back)
  - Before: Standard (no caffeine, hydrate, rest)
  - After Day 1-7: Loose clothing only (shirt/bra rubbing = ink loss)
  - After Day 8-28: Can resume normal clothing but gentle activity
  - Activity: No swimming/soaking for 4 weeks (back heals slower in water)
  - Lying down: Sleep on stomach only (avoid lying on back) for 2 weeks
  - Healing: Back heals very well; complication rare
```

## Output Format

```
{
  approved_design_id: "design_001",
  
  needle_specs: {
    session_1: [
      { purpose: "outline", size: "5RL", quantity: 1 },
      { purpose: "fill", size: "9M1", quantity: 2 }
    ],
    session_2: [ ... ],
    session_3: [ ... ]
  },
  
  session_breakdown: [
    {
      session_number: 1,
      estimated_duration_hours: 4,
      steps: ["step1", "step2", ...],
      needle_schedule: [...],
      anatomical_notes: "string"
    }
  ],
  
  touch_up_plan: {
    likely_needed: true | false,
    what: "description",
    when_weeks: 6,
    estimated_duration: "1-2 hours"
  },
  
  customer_instructions: {
    prep: "string",
    aftercare_days_1_7: "string",
    aftercare_weeks_2_4: "string",
    activity_restrictions: [...]
  },
  
  artist_skill_required: "beginner" | "intermediate" | "advanced" | "specialist",
  risk_factors: ["list", "of", "known", "risks"]
}
```

## Next Stage

ExecutionPlan is handed to the artist. Session is executed.

SessionResult records what actually happened.

SessionResult answers: **How did execution differ from plan? What actually happened?**
