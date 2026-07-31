# Repeat Cycle

## Definition

Repeat Cycle handles customers who want multiple sessions (for large pieces) or who return for future tattoos.

It answers: **What happens after the first tattoo? Does the customer book again?**

## Input

One completed tattoo (HealingOutcome + Review) + customer decision (want more?).

## Output

Either:
- RepeatBookingFollowUp: Same tattoo, next session (multi-session pieces)
- RepeatBookingNewTattoo: New tattoo from same customer
- CycleEnd: Customer satisfied, no follow-up

## Key Questions

1. **Is this a multi-session piece?**
   - Large back piece: 2–3 sessions planned upfront
   - Complex design: may need touch-up or finishing
   - Deposit rollover: does first deposit carry to session 2?
   - Timeline: when is session 2 scheduled?

2. **For follow-up sessions (same piece):**
   - Deposit state: Is first deposit applied or rolled over?
   - If rolled over: how much new deposit is needed?
   - If applied: new full deposit required?
   - Timing: customer can book within X days at discount, or?
   - Artist continuity: same artist should continue (consistency)

3. **For new tattoos (different piece):**
   - Is customer a "returning customer"? (affects trust, process)
   - Do they remember aftercare? (remind or assume knowledge?)
   - Can we reuse data? (skin profile, style preferences, etc.)
   - Booking discount? (referral/loyalty incentive?)
   - Faster process? (skip some steps or same full process?)

4. **For customers who don't return:**
   - Final review collected at 1mo?
   - Any follow-up from studio? (marketing, referral invite?)
   - Data stored for if they ever come back?

5. **Financial incentives:**
   - Referral bonus: if customer brings friend?
   - Loyalty discount: returning customer gets X% off?
   - Package deal: 3 tattoos at discount?
   - Payment plans: for large multi-session pieces?

## Invariants

1. **Repeat booking uses existing customer profile.** No need to re-verify basic data.
2. **Artist preference is noted.** Customer usually wants same artist; honor if possible.
3. **Deposit from prior session is tracked.** Applied, rolled-over, or refunded—state is clear.
4. **No data loss.** Customer history (past tattoos, style preferences, skin profile, complications) is retained.
5. **Timeline is flexible.** Customers may return months or years later; system should handle long gaps.

## What Does NOT Live Here

- Financial processing (that's infrastructure)
- Marketing campaigns (that's business logic)
- Loyalty program logic (that's business, not domain)

Repeat Cycle is: **Handling follow-up sessions and new tattoos from returning customers.**

## Examples

### Example 1: Multi-Session Piece (Session 2 of 3)

```
SESSION 1 COMPLETE (Sept 25, 2026)
  Tattoo: Back phoenix, session 1 (outline + base colors)
  Deposit paid: $300
  Estimated session cost: $600
  Deposit status: Applied to session 1 bill ($600 final charge - $300 deposit = $300 paid)

CUSTOMER FEEDBACK (1mo checkup)
  Status: Healing great
  Touch-up needed: No
  Interest in session 2: Yes, ready to book

REPEAT BOOKING (Initiated by customer)
  "When can I come back for session 2?"

ARTIST/STUDIO RESPONSE
  "Session 2 is November 15 at 10 AM. Deposit is $300 again to hold the slot.
   Your balance from session 1: $0 (paid in full).
   New session estimate: $700."

BOOKING AGREEMENT SESSION 2
  Date: November 15, 2026 @ 10:00 AM
  New deposit: $300 required
  Estimated cost: $700
  Cancellation: Same terms as session 1 (7-day forfeit)
  Artist continuity: Same artist (noted preference)

CUSTOMER DEPOSIT
  Pays $300 new deposit for session 2
  
SESSION 2 COMPLETES (Nov 15, 2026)
  Tattoo: Back phoenix, session 2 (secondary colors + depth)
  Deposit applied: $300
  Final charge: $700 - $300 = $400 due today
  
SCHEDULED SESSION 3
  Already booked at time of session 2
  Date: December 20, 2026 @ 10:00 AM
  Same deposit/process as session 2

OUTCOME
  Customer returns for session 3 as planned
  Continuity with same artist maintained
  No gap, no re-onboarding needed
```

### Example 2: New Tattoo from Returning Customer

```
CUSTOMER: Morgan
Prior history: One ankle mandala tattoo (Sept 2026, healed great, left 5-star review)

INQUIRY (Jan 2027, 4 months later)
  "Hi, I want another tattoo. Can I book with Jordan again?"

ARTIST RESPONSE
  "Hey Morgan! Good to hear from you! Yes, I'd love to do another.
   Same process: consultation, then session. What are you thinking?"

RETURNING CUSTOMER BENEFITS
  ✓ Skip full artist discovery (already chose)
  ✓ Reuse skin profile (no need to re-ask about healing)
  ✓ Know artist's style (already experienced)
  ✓ Faster booking (trust established)
  ? New deposit amount (usual $100–$150)
  ? Loyalty discount (perhaps 10% off final cost?)

CONSULTATION
  Shorter than first tattoo? (Artist already knows customer, skin, preferences)
  Same full process? (Depends on studio policy)

NEW BOOKING AGREEMENT
  Date: February 15, 2027 @ 2:00 PM
  Design scope: Large colorful animal (different from geometric mandala)
  Deposit: $150 (with 10% loyalty discount on final cost)
  Estimated cost: $800–$1200
  Same artist: Jordan

SESSION COMPLETES
  Healing normal, review 5 stars again
  
CUSTOMER LIFETIME VALUE
  Session 1: $600
  Session 2: $700 (if from same piece)
  or New tattoo: $800–$1200
  Plus: Referrals (if customer sends friends)
  Plus: Loyalty (likely to return again)
```

### Example 3: Touch-Up Follow-Up

```
SESSION COMPLETE (Sept 25, 2026)
  Tattoo: Geometric mandala on ankle
  Healing: Fine, but outer circle edge slightly soft (normal for placement)

1-MONTH CHECKUP
  Photo: Outer circle edge definition is light
  Touch-up offered: Yes, 15–30 min at discount

CUSTOMER RESPONSE
  "Yes, I'd like the touch-up"

TOUCH-UP BOOKING
  Type: Quick touch-up (not full re-booking)
  Duration: ~30 min
  Deposit: $50 (or waived, per studio policy)
  Cost: $100–$150
  Turnaround: Within 30 days of session (while skin still healing, easier to touch)

TOUCH-UP SESSION (Oct 15, 2026)
  Artist sharpens outer circle edge with 5RL needle
  Duration: 25 min
  Cost: $120 (deposit of $50 applied, customer pays $70)

OUTCOME
  Outer circle now sharp and defined
  Final review: 5 stars with "edge is perfect now"
```

## Data Model (Sketch)

```
RepeatBookingContext {
  customer_id: CustomerId,
  prior_session_id: Vec<SessionId>, // all prior sessions
  prior_artist_preference: Option<ArtistId>, // usually wants same artist
  customer_history: CustomerProfile, // skin profile, style preferences, known risks
  loyalty_status: LoyaltyStatus, // first-time, returning, frequent
}

RepeatBookingType {
  follow_up_same_piece: bool, // true = multi-session (session 2 of 3)
  new_tattoo: bool, // true = completely new design
  touch_up: bool, // true = quick edge/color sharpening
  estimated_cost: u32, // cents
}

FollowUpSession {
  original_session_id: SessionId,
  follow_up_number: u32, // 2 of 3?
  scheduled_date: DateTime,
  deposit_treatment: DepositTreatment, // Rolled_Over, New_Deposit, Waived
  artist_continuity_required: bool, // should be same artist
}

TouchUpSession {
  original_session_id: SessionId,
  reason: String, // "Edge definition", "Color depth", "Minor correction"
  estimated_duration_min: u32,
  deposit_required: bool,
  urgency: Urgency, // Within30Days (easier healing), Flexible, Whenever
}

CustomerLoyaltyData {
  customer_id: CustomerId,
  total_sessions: u32,
  first_session_date: DateTime,
  last_session_date: DateTime,
  total_spend_cents: u32,
  average_rating: f32, // from reviews
  referrals_made: u32, // customers they referred
  loyalty_discount_eligible: bool, // do they qualify?
}
```

## Cycle Closes or Repeats

- **New multi-session piece:** Proceeds to next scheduled session
- **New tattoo from returning customer:** Proceeds to booking/consultation
- **No follow-up:** Cycle ends, customer data retained for future re-engagement

---

## System Closure: Full Loop

```
Studio Discovery
    ↓
Booking & Pre-Consultation
    ↓
Consultation (ProblemSpace formed)
    ↓
Design Pipeline (ConstraintGraph → DesignSpace → ExecutionPlan)
    ↓
Session Arrival Logic
    ↓
Session Execution
    ↓
Post-Session Automations (24h, 7d, 1mo)
    ↓
Healing & Review
    ↓
Repeat Cycle (Follow-up? New tattoo? Done?)
    ↓
If Repeat: Loop back to Booking or Consultation
If Done: Customer retained in database for future re-engagement
```

The system is a **reusable library**. Any tattoo software can use these components:
- Standalone discovery? Use `studio-discovery` module.
- Just handle booking? Use `booking` module.
- Build a session tracker? Use `session`, `session-arrival-logic`, `post-session-automations`.
- Analyze healing? Use `healing` docs + HealingProfile type.
- Full customer journey? Compose all modules.
