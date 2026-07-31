# Review & Knowledge Base

## Definition

Review captures the customer's formal satisfaction and feedback after the tattoo is fully healed.

It answers: **Is the customer satisfied? Would they get another tattoo? Would they refer others?**

## Input

One HealingOutcome + customer reflection (typically 6-8 weeks post-session).

## Output

A Review containing:
- Overall satisfaction rating
- Aspect ratings (design match, artist skill, aftercare clarity, final quality, value for money)
- Open feedback (what went well, what could improve)
- Complications reported post-healing (infections, unexpected fading, etc.)
- Recommendation likelihood (would refer? Would return?)
- Formal sign-off

## Key Questions

1. **What dimensions of satisfaction matter?**
   - Design accuracy (did the tattoo match the approved design?)
   - Quality (does it look good now, 6 weeks later?)
   - Artist skill (professionalism, pain management, cleanliness)
   - Communication (were expectations clear? Were they met?)
   - Value (was the price fair for the quality?)
   - Aftercare guidance (was it clear? Did it work?)

2. **What makes a review actionable?**
   - Specific feedback ("the outer circle lost definition" vs. "it didn't last")
   - Context (is the customer a first-timer or seasoned? Affects expectations)
   - Comparison (is their satisfaction relative to other tattoos or general expectations?)

3. **How do we handle negative reviews?**
   - Distinguish: Artist fault? Customer non-compliance? Placement/design limits?
   - Can it be fixed? (Touch-up? Modification?)
   - Is it knowledge (this combination doesn't work well)?

4. **What feedback goes to the knowledge base?**
   - "Geometric mandalas on ankle heal well" → Pattern
   - "This customer's skin heals faster than average" → Individual profile update
   - "Artist noted unique scar response" → Technique knowledge
   - "Color retention on this placement worse than expected" → Placement data update

## Invariants

1. **Honest feedback.** No censoring. Positive and negative equally valued.
2. **No pressure.** Review is solicited, not coerced. Customers can decline.
3. **Traceable.** Every rating or comment links back to concrete observations.
4. **Actionable.** Vague reviews are followed up with clarifying questions.
5. **Owned.** If review reveals a system problem, it's noted for improvement.

## What Does NOT Live Here

- Design choices (that was DesignSpace)
- Execution details (that was SessionResult)
- Healing facts (that was HealingProfile)
- Artist evaluation (that could be separate, but not here—this is customer satisfaction)

Review is: **Customer satisfaction and feedback.**

## Example

### Ankle Mandala Review

**Input HealingOutcome:**
```
Quality: Excellent
Line retention: 95%
Color saturation: Excellent
Complications: None
Touch-up recommendation: Optional
Customer informal feedback: Very positive
```

**Review (Formal, 2026-09-26):**

```
CUSTOMER REVIEW: Ankle Mandala Tattoo

CUSTOMER: Alex
TATTOO: Mandala on outer ankle, 3x3 inches, black ink
SESSION DATE: 2026-08-15
HEALING COMPLETE: 2026-09-26 (6 weeks)
REVIEW DATE: 2026-09-26

OVERALL SATISFACTION
  Rating: 5/5 ★★★★★
  Quote: "Exactly what I wanted. Looks beautiful and healed perfectly."

ASPECT RATINGS
  Design accuracy (did tattoo match approved design?): 5/5
    - Comment: "Perfect. Mandala is symmetrical just like we planned."
  
  Quality of execution (line sharpness, ink saturation): 5/5
    - Comment: "Lines are crisp, black is deep, no fading."
  
  Artist skill (professionalism, communication): 5/5
    - Comment: "Very professional. Explained everything. Took breaks when needed."
  
  Pain/comfort management: 5/5
    - Comment: "As painful as I expected, no surprises. Artist was respectful."
  
  Aftercare guidance: 5/5
    - Comment: "Crystal clear instructions. Sent photos for feedback. Really helpful."
  
  Value for money: 5/5
    - Comment: "Worth every penny. Quality is obvious."

OPEN FEEDBACK
  What went well:
    - "The artist paid attention to my ankle swelling and adjusted breaks accordingly."
    - "Healing was smooth. No infections or complications."
    - "Looks better than I imagined. The proportions are perfect on my body."
  
  What could improve:
    - "Nothing really. Very satisfied."
  
  Unexpected:
    - "The scabbing was exactly what you warned about. Prepared me perfectly."

POST-HEALING COMPLICATIONS
  Infections: No
  Unexpected fading: No
  Allergic reactions: No
  Keloid/scar formation: No
  Other: None

RECOMMENDATIONS
  Would you get another tattoo?: Yes, absolutely
  Would you get another from this artist?: Yes
  Would you refer friends?: Yes, strongly
  
  Likelihood to refer (1-10): 10
  Quote: "I'm already showing people. It's beautiful."

FOLLOW-UP
  Touch-up offered?: Optional (outer circle edge)
  Interest in touch-up?: "Not needed. Maybe down the road, but not urgent."
  Interest in follow-up tattoo?: "Definitely considering a matching piece elsewhere."

FORMAL SIGN-OFF
  Reviewed by: [Customer name]
  Date signed: 2026-09-26
  Consent to share anonymized review: Yes
```

**Knowledge Base Update (from this review):**

```
NEW PATTERNS IDENTIFIED:
  
  1. Customer Profile:
     - First-time ankle tattoo: ✓
     - Fair skin, quick healer: ✓
     - High aftercare adherence: ✓
     - Professional/high standards: ✓
  
  2. Design Success:
     - Geometric mandala on ankle: ✓ SUCCEEDS
     - 3x3 size: Ideal for ankle (not too large to distort, not too small)
     - Black ink only: Excellent for ankle (color fades more)
  
  3. Placement Data:
     - Outer ankle: Good healing outcome
     - Movement concern (from ConstraintGraph): Did not prove problematic
     - This suggests outer ankle less movement-prone than inner ankle
  
  4. Healing Profile Update:
     - Fair skin + ankle placement: Heals in ~4 weeks (faster than 6-week average)
     - Complication rate: 0%
     - This combination trending toward: Low-risk category
  
  5. Artist Feedback:
     - Artist skill: High (customer noted professionalism, attention to detail)
     - Pain management: Excellent (customer praised break intervals)
     - Precision: Excellent (mandala perfectly symmetrical per customer)

DATABASE UPDATES:
  ✓ Geometric mandala + ankle + fair skin: Add success data point
  ✓ Outer ankle placement: Healing faster than expected (6 weeks → 4 weeks)
  ✓ Artist [name]: Add portfolio piece (customer consented to photo share)
  ✓ Touch-up rate for this combination: 0% (optional, not urgent)
  ✓ Referral likelihood: High (customer score: 10/10)

FEEDBACK TO ARTIST:
  - Customer praised your professionalism and technique
  - Mandala execution was noted as "perfectly symmetrical"
  - Pain management (break intervals) was specifically appreciated
  - Strong candidate for future referrals from this customer

FEEDBACK TO STUDIO:
  - High customer satisfaction (5/5)
  - Process worked well (design → execution → healing → review)
  - Aftercare education was effective (customer praised clarity)
  - Potential for referrals from this customer
```

## Output Format

```
{
  review_id: "review_001",
  session_id: "session_001",
  healing_outcome_id: "outcome_001",
  
  customer: {
    id: "customer_001" (anonymous or identified),
    first_time_tattoo: true | false,
    previous_tattoos: number
  },
  
  satisfaction: {
    overall_rating: 1-5,
    quote: "string",
    
    aspects: {
      design_accuracy: { rating: 1-5, comment: "string" },
      execution_quality: { rating: 1-5, comment: "string" },
      artist_skill: { rating: 1-5, comment: "string" },
      aftercare_guidance: { rating: 1-5, comment: "string" },
      value_for_money: { rating: 1-5, comment: "string" }
    }
  },
  
  feedback: {
    went_well: ["list", "of", "things"],
    could_improve: ["list", "of", "things"],
    unexpected: ["list", "of", "things"]
  },
  
  recommendations: {
    would_return: true | false,
    would_refer: true | false,
    referral_likelihood_1_10: number,
    interest_in_follow_up: true | false
  },
  
  post_healing_complications: ["none"] | ["list", "of", "complications"],
  
  knowledge_extraction: {
    patterns_identified: ["string"],
    data_for_knowledge_base: ["string"],
    artist_feedback: "string",
    studio_feedback: "string"
  }
}
```

## Final Stage: Knowledge Base Integration

Review data aggregates into the Knowledge Base. The KnowledgeBase:

- Tracks success patterns (what combinations work well?)
- Flags risk patterns (what combinations fail?)
- Updates placement data (how do different placements actually heal?)
- Updates skin type profiles (how does fair skin vs. dark skin heal differently?)
- Tracks artist effectiveness
- Predicts outcomes for future consultations

The loop closes: **Future customers benefit from past customer outcomes.**

---

## The Complete Loop

```
Customer Idea
    ↓ [Consultation]
ProblemSpace (What do they want?)
    ↓ [Analysis]
ConstraintGraph (What's feasible?)
    ↓ [Generation]
DesignSpace (What are the options?)
    ↓ [Selection]
ApprovedDesign (Which one?)
    ↓ [Planning]
ExecutionPlan (How exactly?)
    ↓ [Execution]
SessionResult (What happened?)
    ↓ [Recovery]
HealingProfile → HealingOutcome (How did it heal?)
    ↓ [Satisfaction]
Review (Was the customer happy?)
    ↓ [Learning]
KnowledgeBase (What did we learn?)
    ↓ [Feedback Loop]
↻ Next Customer's Consultation uses updated KnowledgeBase
```

Every tattoo makes the system better.
