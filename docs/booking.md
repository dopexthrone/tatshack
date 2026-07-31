# Booking & Pre-Consultation

## Definition

Booking is the process of reaching agreement with an artist, securing a consultation slot, and managing the deposit lifecycle.

It answers: **How do we lock in a date, confirm the artist, and hold the booking?**

## Input

One ArtistProfile (selected from discovery) + Customer initiating contact.

## Output

A BookingAgreement with:
- Confirmed artist
- Consultation date/time
- Deposit amount and status
- Terms (cancellation policy, rebook rules)
- Pre-consultation data prepared by artist

## Key Questions

1. **How does contact happen?**
   - Instagram DM, website form, email, phone call
   - Artist responds (or doesn't)
   - Artist confirms availability

2. **What must be agreed before booking is locked?**
   - Artist and date/time
   - Deposit amount
   - Cancellation terms
   - What happens if customer is late/no-show
   - What happens if customer cancels (refund, rollover, forfeit)

3. **Deposit mechanics:**
   - Amount: percentage of estimated cost or flat fee?
   - State: Active (customer owes), Applied (used toward tattoo), Held (waiting), Rolled-over (next session)
   - Refund: Under what conditions?
   - Rollover: If follow-up session booked, does deposit transfer?
   - Timeline: New deposit needed within 24h to keep "penciled" info?

4. **Pre-consultation data:**
   - What should customer provide before consultation?
   - References/inspiration images
   - Body measurements (for placement planning)
   - Health history (relevant allergies, keloid tendency)
   - What should artist review beforehand?
   - Artist studies customer references, prepares baseline design thoughts

5. **Consultation format:**
   - Phone or in-person?
   - If in-person, at studio?
   - If phone, when can it happen?
   - How long is consultation?

## Invariants

1. **Immutable once confirmed.** Once BookingAgreement is signed, artist and date cannot change without explicit re-booking.
2. **Deposit state is tracked.** Every deposit transition is recorded: active → held → applied/rolled-over/refunded.
3. **Terms are explicit.** No ambiguity about cancellation, rebook, or no-show policy.
4. **Artist is responsible for pre-work.** Artist must review references before consultation.
5. **Customer must confirm before session.** Booking is not final until 24–48h before session.

## What Does NOT Live Here

- Consultation execution (that's next phase)
- Design decisions (that's consultation + design pipeline)
- Money processing (that's infrastructure)
- Artist's internal availability (private)

Booking is: **Agreement on artist, date, deposit, and terms.**

## Examples

### Example 1: Smooth Booking

```
INQUIRY (Customer → Artist via Instagram)
"Hi! I'm interested in a geometric mandala on my ankle. Can you do that? I'm free in 4 weeks."

RESPONSE (Artist → Customer, within 4 hours)
"Hey! Yes, I do geometric work. I have slots on [dates]. 
Deposit is $150 to hold the date. Consultation is free, in-person at the studio.
Cancellation within 7 days forfeits deposit. After 7 days, full refund.
Let me know which date works."

CONFIRMATION (Customer → Artist)
"Friday, September 20th works. I'll pay the deposit now."
[Deposit processed: $150]

BOOKING AGREEMENT (Artist confirms)
Date: September 20, 2026 @ 2:00 PM
Location: Stone Studio, downtown
Deposit: $150 (applied toward final cost)
Consultation: In-person, ~30 minutes
Cancellation: Forfeit deposit if cancelled within 7 days
No-show: Forfeit deposit + deposit required to reschedule
Estimated session cost: $500–$800 (to be finalized after consultation)

BOOKING STATUS
  - Locked: ✓ Yes
  - Deposit: $150 Active
  - Pre-consultation data: Customer to send references by Sept 18

PRE-CONSULTATION WORK (Artist, by Sept 19)
  - Customer references reviewed
  - Body placement ideas sketched
  - Baseline design thoughts prepared
  - "Geometric mandala on ankle: proportions, detail level TBD in consultation"
```

### Example 2: Complex Booking (Multi-Session)

```
INQUIRY (Customer → Artist)
"I want a full back phoenix in watercolor. This is big. Can you do it?"

RESPONSE (Artist)
"I can! This will likely be 2–3 sessions. First deposit is $300 to hold dates.
Each session ~$600–$800. Once first session is booked, we finalize the full plan."

CUSTOMER REQUEST
"How soon can you start? I want it done by December."

ARTIST AVAILABILITY
"September 25th for consultation + session 1.
Session 2: November 15th.
Session 3: December 20th.
Does that work?"

BOOKING AGREEMENT (Multi-Session)
Session 1 (Session 25, 2026 @ 11:00 AM)
  - Deposit: $300 (applied to session 1)
  - Estimated cost: $600
  - Deposit status: Active

Session 2 (November 15, 2026 @ 10:00 AM)
  - Deposit: $300 (new, required by Nov 1 to hold)
  - Estimated cost: $700
  - Deposit status: Pending (not yet collected)

Session 3 (December 20, 2026 @ 10:00 AM)
  - Deposit: $300 (new, required by Dec 1 to hold)
  - Estimated cost: $700
  - Deposit status: Pending

Cancellation Policy: If cancelled 7+ days before session, deposit refunded.
If cancelled within 7 days, deposit forfeited + new deposit required to reschedule.

PRE-CONSULTATION WORK (Artist, by Sept 23)
  - Customer references reviewed (watercolor phoenix images)
  - Back canvas size measured (customer to provide height/width)
  - Color palette ideas prepared
  - Multi-session breakdown sketched (which parts in which session)
```

## Data Model (Sketch)

```
BookingInquiry {
  customer_id: CustomerId,
  artist_id: ArtistId,
  contact_method: BookingChannel, // instagram_dm, email, phone, etc.
  message: String,
  timestamp: DateTime,
  status: InquiryStatus, // Sent, Received, Responded, Confirmed, Declined
}

BookingAgreement {
  id: BookingId,
  customer_id: CustomerId,
  artist_id: ArtistId,
  consultation_date: DateTime,
  consultation_format: Format, // PhoneCall, InPerson
  consultation_duration_min: u32,
  
  terms: BookingTerms {
    deposit_amount_cents: u32,
    cancellation_forfeit_within_days: u32, // forfeit deposit if cancelled within this window
    refund_after_days: bool, // full refund if cancelled after this window
    no_show_consequence: String, // forfeit deposit, must rebook
    rebook_new_deposit_required: bool, // true = customer needs new deposit to reschedule
  },
  
  locked: bool, // true = agreement confirmed
  created_at: DateTime,
  expires_at: Option<DateTime>, // if not confirmed by this date, booking released
}

DepositLifecycle {
  booking_id: BookingId,
  amount_cents: u32,
  state: DepositState, // Active, Held, Applied, RolledOver, Refunded
  state_history: Vec<(DepositState, DateTime, reason: String)>,
  applied_toward_sessions: Vec<SessionId>, // which sessions did this deposit pay for?
}

PreConsultationData {
  booking_id: BookingId,
  customer_references: Vec<ImageUrl>, // inspiration images
  customer_health_history: Option<String>, // allergies, keloid tendency, etc.
  customer_measurements: Option<String>, // for placement planning
  artist_baseline_thoughts: Option<String>, // artist's initial impression
  artist_prep_notes: Vec<String>, // what artist is thinking about
  ready_for_consultation: bool, // true = artist has reviewed everything
}
```

## Next Stage

Consultation date arrives. Customer and artist meet → ConsultationExecution.

ConsultationExecution asks: **How do we gather data and agree on design?**
