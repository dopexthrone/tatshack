# Session Arrival Logic

## Definition

Session Arrival Logic handles the moment customer arrives (or doesn't) for their booked session.

It answers: **Customer showed up. Now what? What if they're late? What if they don't show?**

## Input

One BookingAgreement + session date arrived + customer arrival status.

## Output

SessionArrivalDecision:
- Proceed with session as planned
- Proceed with session delayed (customer was late)
- Postpone session (customer too late, reschedule)
- No-show recorded (customer didn't arrive)
- Early start (customer early, artist available)

And corresponding deposit action:
- Hold deposit (session proceeding)
- Apply deposit (session completed successfully)
- Refund or forfeit deposit (no-show or cancellation)
- Retain deposit pending reschedule (postponed, new session booked)

## Key Questions

1. **What's "on time"?**
   - Session booked for 11:00 AM
   - Customer arrival window: 10:50 AM – 11:00 AM?
   - Or flexible: 10:45 AM – 11:15 AM?

2. **What if customer is late?**
   - 5–15 minutes: Usually OK, start a bit late
   - 15–30 minutes: Push back session end? Reduce scope?
   - 30+ minutes: Consider rescheduling
   - >60 minutes: No-show territory

3. **What if customer is early?**
   - Artist busy? Customer waits
   - Artist free? Could start early (customer preference)
   - Studio policy: earliest acceptable arrival

4. **No-show (customer doesn't arrive at all):**
   - When do we call it a no-show? (15, 30 minutes after start time?)
   - What happens to deposit? (Forfeit per terms)
   - What happens to slot? (Released or held for reschedule?)
   - Does customer need to contact studio to reschedule?

5. **Deposit mechanics at arrival:**
   - Deposit was "Active" (held)
   - Customer arrives → Deposit moves to "Held" (reserved for this session)
   - Customer doesn't arrive → Deposit forfeited (per terms) or refunded (per terms)
   - Session completes → Deposit moved to "Applied" (charged toward final bill)

6. **What if customer cancels day-of?**
   - After artist setup? After waiting?
   - Forfeit deposit? Refund?
   - Offer to reschedule within X days?

## Invariants

1. **Deposit state changes are recorded.** Every transition logged with timestamp and reason.
2. **Artist time is precious.** If customer no-shows, artist can't recoup time; deposit compensates.
3. **Terms are enforced.** No-show policy from BookingAgreement is applied consistently.
4. **Customer has recourse.** If genuine emergency, offer reschedule opportunity (terms permitting).
5. **Session outcome is deterministic.** No ambiguity: either session happened, postponed, or no-show.

## What Does NOT Live Here

- Actual tattoo execution (that's SessionExecution)
- Payment processing (that's infrastructure)
- Rescheduling policy details (that's BookingTerms)
- Artist internal timing (private)

Session Arrival Logic is: **Handling arrival, no-show, and deposit state based on arrival outcome.**

## Examples

### Example 1: On-Time Arrival

```
BOOKING
  Date: September 20, 2026 @ 2:00 PM
  Deposit: $150 (Active)
  Artist: Jordan

CUSTOMER ARRIVAL
  Actual time: 1:58 PM
  Status: On time

DECISION
  Proceed with session as planned
  
DEPOSIT CHANGE
  State: Active → Held
  Reason: Customer arrived on time
  Timestamp: 1:58 PM
  Session: Proceeding

OUTCOME
  Session starts as scheduled
```

### Example 2: Customer 20 Minutes Late

```
BOOKING
  Date: September 20, 2026 @ 2:00 PM
  Duration: 4 hours (estimated)
  Deposit: $150 (Active)

CUSTOMER ARRIVAL
  Actual time: 2:20 PM
  Status: 20 minutes late

ARTIST ASSESSMENT
  Has setup started? No
  Can adjust end time? Yes (push to 6:20 PM)
  Offer to reschedule? No (late but manageable)

DECISION
  Proceed with session, adjusted end time: 6:20 PM
  
DEPOSIT CHANGE
  State: Active → Held
  Reason: Customer arrived 20 min late, session adjusted
  Timestamp: 2:20 PM
  Session: Proceeding (adjusted)

OUTCOME
  Session proceeds, customer understands it ends later
```

### Example 3: Customer 45 Minutes Late

```
BOOKING
  Date: September 20, 2026 @ 2:00 PM
  Duration: 4 hours (estimated)
  Deposit: $150 (Active)
  Cancellation terms: Forfeit deposit if cancelled within 7 days

CUSTOMER ARRIVAL
  Actual time: 2:45 PM
  Status: 45 minutes late

ARTIST ASSESSMENT
  Has setup started? Yes
  End time push? Possible but challenging (ends at 6:45 PM)
  Quality impact? Possibly, artist rushed
  Offer alternative? Yes

ARTIST → CUSTOMER CONVERSATION
  "You're pretty late. I've started setup. I can continue, but we'll be here until 6:45.
   Or we can reschedule for another time. Your choice, but decide now."

CUSTOMER DECISION
  "Let's reschedule. I'm sorry."

SYSTEM DECISION
  - Reschedule or cancel?
  - If reschedule within 7 days: forfeit current $150 deposit per terms, need new deposit
  - If cancel beyond reschedule window: forfeit $150 per terms

DEPOSIT CHANGE
  State: Active → Forfeited (per cancellation terms)
  Reason: Customer cancelled session day-of (45 min late)
  Timestamp: 2:45 PM
  Explanation: Cancellation within 7-day window = forfeit per booking terms

OUTCOME
  Session cancelled
  Deposit forfeited
  Reschedule requires new $150 deposit
```

### Example 4: No-Show (Customer Doesn't Arrive)

```
BOOKING
  Date: September 20, 2026 @ 2:00 PM
  Deposit: $150 (Active)
  No-show threshold: 30 minutes

CUSTOMER STATUS
  No arrival by 2:30 PM
  Artist tries calling: no answer
  Status: No-show

DECISION (At 2:30 PM)
  No-show declared
  
DEPOSIT CHANGE
  State: Active → Forfeited
  Reason: No-show (no arrival by 2:30 PM)
  Timestamp: 2:30 PM
  Amount lost: $150

ARTIST FOLLOWUP (By 3:00 PM)
  Studio sends message to customer: "We didn't hear from you. Your session slot is released.
   If you'd like to reschedule, a new $150 deposit is required within 7 days or slot is offered to someone else."

CUSTOMER RESPONSE OPTIONS
  1. Reschedule within 7 days: Pay new $150 deposit, pick new date
  2. Reschedule after 7 days: New deposit required, but may need to wait longer for slot
  3. Don't reschedule: Deposit forfeited (per terms), interaction ends

OUTCOME
  Session did not occur
  Deposit forfeited
  Slot released for other customers
```

## Data Model (Sketch)

```
SessionArrivalStatus {
  booking_id: BookingId,
  scheduled_time: DateTime,
  actual_arrival_time: Option<DateTime>, // None = no-show
  arrival_status: ArrivalStatus, // OnTime, Early, Late(minutes), NoShow
}

SessionArrivalDecision {
  booking_id: BookingId,
  decision: ArrivalDecision, // Proceed, ProceedAdjusted, Postpone, NoShow
  adjusted_end_time: Option<DateTime>, // if late arrival
  deposit_action: DepositAction, // Held, Forfeited, Refunded, Applied
  session_status: SessionStatus, // Active, Postponed, Cancelled, NoShow
  timestamp: DateTime,
  notes: String,
}

DepositStateTransition {
  booking_id: BookingId,
  from_state: DepositState,
  to_state: DepositState,
  reason: String,
  timestamp: DateTime,
  session_id: Option<SessionId>, // which session triggered this?
  amount_cents: u32,
}
```

## Next Stage

If session proceeds → SessionExecution.

If session postponed → return to booking rescheduling.

If no-show → customer must rebooking with new deposit.

SessionExecution asks: **How does the artist perform the tattoo?**
