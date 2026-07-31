# Healing Profile & Healing Outcome

## Definition

HealingProfile tracks a tattoo's recovery from session through full healed state (typically 4-6 weeks).

HealingOutcome is the final assessment after healing is complete.

They answer: **How is this tattoo healing? What's the final healed result?**

## Input

One SessionResult + time + observations over weeks.

## Output

HealingProfile containing:
- Timeline of observations (photos, customer reports) from day 1 through week 6+
- Complications noted (infection, excessive scabbing, color loss, etc.)
- Healing patterns (expected vs. abnormal)
- Customer adherence to aftercare

HealingOutcome containing:
- Final assessment of healed tattoo
- Line retention (what percentage of lines are still sharp)
- Color retention (saturation, fading)
- Overall quality (does it match the approved design?)
- Complications present (permanent effects from healing)
- Touch-up recommendation (yes/no, what needs touching up)
- Longevity prediction (how long will this tattoo age well?)

## Key Questions

1. **What counts as normal healing vs. a problem?**
   - Normal: Scabbing days 3-7, slight swelling, minor oozing → expected
   - Problem: Heavy bleeding day 3+, infection signs, excessive inflammation, allergic reaction → investigate
   - Placement-dependent: Ankle/foot heals differently than back
   - Skin-type-dependent: Sensitive skin, keloid-prone skin have different profiles

2. **How often should we check in?**
   - Day 1: After session (in-studio assessment)
   - Day 3-4: Scabbing peak (customer self-check, ideally photo)
   - Day 7-10: Scabbing falls off (customer self-check, ideally photo)
   - Week 3-4: Full skin turnover (full healing visible)
   - Week 6-8: Final assessment (ready for touch-up decision)

3. **What predicts good vs. poor long-term outcome?**
   - Ink saturation after session (SessionResult)
   - Placement (ConstraintGraph)
   - Skin response during healing (early HealingProfile)
   - Customer aftercare adherence (HealingProfile)
   - Skin type (ProblemSpace)

4. **When do we recommend touch-up?**
   - Expected after 4-6 weeks if edge definition lost
   - Needed if color faded more than anticipated
   - Not needed if healing is perfect (rare but possible)
   - Specific touch-up plan from ExecutionPlan

5. **How do we handle complications?**
   - Infection: Refer to healthcare provider; document but don't treat
   - Allergic reaction: Document, refer; is ink brand a factor?
   - Keloid formation: Document severity; affects future recommendations
   - Color fade faster than expected: Investigate (placement? skin type? ink quality?)

## Invariants

1. **Immutable observations.** Once photo/observation is recorded on date X, it doesn't change.
2. **Complete timeline.** Even if customer doesn't report, try to gather data. Missing data is flagged.
3. **No editorializing.** Record facts (day 7: scabbing appears to be falling off). Don't interpret yet (this is good healing or bad healing).
4. **Placement-aware.** Ankle healing is different from back healing. Note placement-specific norms.
5. **Confidence bounds.** If prediction is uncertain, say so. Don't overstate.

## What Does NOT Live Here

- Session execution details (that was SessionResult)
- Design analysis (that was DesignSpace)
- Aftercare instructions (that was ExecutionPlan)
- Customer satisfaction (that's Review)

HealingProfile/Outcome is: **Factual healing trajectory and final state.**

## Example

### Ankle Mandala Healing Profile (6 weeks)

**Input SessionResult:**
```
Session: 2026-08-15
Artist Assessment: "Good saturation, standard healing expected, maybe 5% touch-up needed"
Ink Saturation: Good
Line Quality: Clean
```

**HealingProfile (Observations over 6 weeks):**

```
HEALING TIMELINE: Ankle Mandala

DAY 0 (Session day, 2026-08-15)
  Time: 4:15 PM (end of session)
  Observation: Mandala looks sharp and bold, minimal oozing
  Photo: [session_001_day0_final]
  Customer Feedback: "Looks amazing!"
  Swelling: Moderate (expected)
  Bleeding: Minimal (expected)

DAY 1 (2026-08-16)
  Observation: Customer report (photo)
  Photo: [healing_day1]
  Appearance: Slightly puffy, ink still bold
  Scabbing: None yet
  Swelling: Still moderate
  Customer Feedback: "Sore, but expected. Following aftercare routine."
  Notes: Normal day-1 state

DAY 3 (2026-08-18)
  Observation: Customer report (photo)
  Photo: [healing_day3]
  Appearance: Scabbing beginning around outline edges
  Scabbing: Light scabbing visible (expected, normal)
  Swelling: Reduced from day 1
  Customer Feedback: "Itching now. Not scratching like you said."
  Adherence to Aftercare: ✓ Good (customer reports washing gently, lotion applied)
  Notes: Textbook day-3 scabbing

DAY 7 (2026-08-22)
  Observation: Customer report + photo
  Photo: [healing_day7]
  Appearance: Scabs peeling, mandala still bold underneath
  Scabbing: Heavy scabs starting to fall off (expected)
  Swelling: Fully resolved
  Skin appearance: Pinkish around mandala (normal inflammation)
  Customer Feedback: "Looks darker now with the scabs coming off."
  Adherence to Aftercare: ✓ Good
  Notes: Normal week-1 scab shedding. Customer slightly alarmed by darker appearance (normal—scabs make it look darker).

DAY 10 (2026-08-25)
  Observation: Customer report (no photo sent)
  Customer Report: "Scabs mostly off. Mandala looks good but outer circle seems a little softer?"
  Swelling: None
  Redness: Minimal
  RISK FLAG: "Outer circle seems softer" — might indicate edge definition loss
  Recommendation: Send customer photo instructions for macro shot of outer circle
  Notes: Needs visual confirmation. Could be normal healing or might indicate light touch-up needed.

DAY 10 (FOLLOW-UP - 2026-08-25, evening)
  Photo: [healing_day10_macro]
  Visual Assessment (from photo): Outer circle edge definition is slightly soft but acceptable
  Analysis: Likely normal healing, not ink rejection or fading
  Assessment: Acceptable. Await week-4 assessment.
  Notes: No action needed yet

WEEK 2 (2026-08-29)
  Observation: Customer report
  Photo: [healing_week2]
  Appearance: Most scabs gone, mandala visible in final state
  Skin appearance: Minimal redness, normal pink tone
  Line clarity: Clear, all petals visible and defined
  Color: Black ink appears saturated
  Swelling: None
  Customer Feedback: "Really happy with it. Line clarity looks good now."
  Adherence to Aftercare: ✓ Excellent
  Notes: Healing on track. Outer circle soft concern from day 10 seems to be standard scab-shedding effect.

WEEK 4 (2026-09-12)
  Observation: Customer report + formal photo
  Photo: [healing_week4_formal]
  Appearance: Fully healed (skin texture normal, tattoo visible)
  Line retention: ~95% (outer circle ~90%, inner detail ~98%)
  Color depth: Excellent saturation
  Complications: None observed
  Healing quality: Excellent
  Customer Feedback: "Looks perfect. Ready for touch-up if needed."
  Adherence to Aftercare: ✓ Excellent throughout
  Notes: Minor outer-circle edge softness (consistent with session observation). Touch-up candidate.

WEEK 6 (2026-09-26)
  Observation: Final assessment photo
  Photo: [healing_week6_final]
  Appearance: Fully healed, stable state
  Line retention: ~95% (stable from week 4)
  Color: Deep black, excellent saturation
  Skin texture: Normal (fully healed)
  Complications: None
  Longevity prediction: Excellent (7-10 years minimum before fading significantly)
  Touch-up assessment: Outer circle edge definition could benefit from light touch-up (~30 min), optional
  
  FINAL HEALING ASSESSMENT: ✓ EXCELLENT
```

**HealingOutcome (Final Assessment):**

```
HEALING OUTCOME: Ankle Mandala

SESSION: 2026-08-15
FINAL ASSESSMENT DATE: 2026-09-26 (6 weeks post-session)

HEALING QUALITY: ✓ EXCELLENT
  - Line retention: 95% (outer 90%, inner/petals 98%)
  - Color saturation: Excellent depth, no fading
  - Skin response: Textbook normal
  - Customer adherence: Excellent
  - Complications: None

FINAL APPEARANCE
  - Mandala fully visible and sharp
  - Black ink deep and rich
  - Symmetry maintained
  - Design fidelity: Matches ApprovedDesign exactly ✓

PLACEMENT-SPECIFIC OUTCOMES
  - Ankle placement healing: Better than average
  - Swelling resolved quickly
  - Scabbing normal, not excessive
  - High-movement area (ankle): Healed well despite movement

LONGEVITY PREDICTION
  - Expected life: 7-10 years before significant fading (high quality)
  - Factors supporting longevity:
    ✓ Deep ink saturation
    ✓ Good artist execution
    ✓ Ideal placement (not on high-wear area like fingertip)
    ✓ Simple black ink (fades slower than color)
  - Factors against:
    - Ankle is high-movement (natural loss over years)
    - High-friction area (shoes/socks)

TOUCH-UP RECOMMENDATION
  - Current status: Not urgent. Tattoo looks excellent.
  - Optional: Light touch-up on outer-circle edge (adds ~1 year longevity, improves definition)
  - If customer wants: Schedule 12 weeks post-session (~2026-11-26)
  - Touch-up effort: ~30-45 minutes, 50-75 cost

KNOWLEDGE EXTRACTION
  - Customer skin type: Fair, heals quickly and evenly
  - Placement outcome: Ankle placement successful despite movement concern
  - Artist execution: Excellent precision
  - Design: Geometric mandala proven durable design on ankle
  - Aftercare adherence: Customer education effective; provided detailed aftercare → excellent healing
  
  DATABASE UPDATE:
    - Fair skin + ankle placement + geometric mandala = high-success category
    - Expected touch-up rate for this combination: ~20% (this customer: optional)
    - Healing time: 4-6 weeks (this customer: 4 weeks full healing)

FINAL CUSTOMER SATISFACTION
  - Formal review pending (see Review stage)
  - Informal feedback: Very positive
  - Likelihood to refer: High
  - Likelihood to return for more: High
```

## Output Format

```
{
  healing_profile: {
    session_id: "session_001",
    start_date: "2026-08-15",
    
    observations: [
      {
        days_post_session: 0,
        date: "2026-08-15",
        time: "16:15",
        appearance: "string",
        scabbing: "none" | "light" | "moderate" | "heavy",
        swelling: "none" | "mild" | "moderate" | "severe",
        complications: [],
        photo: "ref",
        customer_report: "string",
        notes: "string"
      }
    ],
    
    timeline: {
      day_1_assessment: "...",
      day_3_scabbing: "...",
      day_7_peak_shedding: "...",
      week_2_visibility: "...",
      week_4_full_healing: "...",
      week_6_stable: "..."
    }
  },
  
  healing_outcome: {
    final_date: "2026-09-26",
    quality: "excellent" | "good" | "acceptable" | "poor",
    
    line_retention: {
      overall_percent: 95,
      by_section: { outer: 90, inner: 98 }
    },
    
    color_retention: {
      saturation: "excellent" | "good" | "acceptable" | "poor",
      fading: "none" | "minimal" | "moderate"
    },
    
    complications: [],
    longevity_prediction_years: 7-10,
    touch_up_recommendation: "yes" | "optional" | "no",
    touch_up_details: { what: "outer circle edge", when_weeks: 12, effort_min: 30 }
  }
}
```

## Next Stage

HealingOutcome + SessionResult flow into Review.

Review answers: **Is the customer satisfied? Would they recommend?**
