# Post-Session Automations

## Definition

Post-Session Automations are triggered messages and checkups sent to customer after session completes.

They answer: **How do we stay connected, detect problems early, and encourage reviews?**

## Input

One SessionResult (session completed).

## Output

A sequence of automated messages at specific intervals:
- 24h: Check-in + early problem detection
- 7d: Healing stage confirmation
- 1mo: Final assessment + touch-up offer + marketing

## Key Questions

1. **What should 24h message do?**
   - Reassure customer (this is normal)
   - Ask how it feels (pain? Bleeding? Swelling?)
   - Provide quick troubleshooting (minor bleeding is OK, excessive isn't)
   - Offer direct contact if concerned

2. **What should 7d message do?**
   - Confirm healing stage (scabs falling off?)
   - Normalize concerns (itching is normal, don't scratch)
   - Provide visual confirmation guide (what should it look like?)
   - Flag if healing seems abnormal

3. **What should 1mo message do?**
   - Final assessment invitation (photo of healed tattoo)
   - Touch-up offer (if needed, based on healing notes)
   - Marketing (interest in future tattoos? referral program?)
   - Review request (formal customer satisfaction)

4. **How do we know if customer is having problems?**
   - Excessive bleeding or swelling (mentioned in messages)
   - Signs of infection (redness, warmth, discharge)
   - Allergic reaction (unusual swelling, hives)
   - Ink rejection (pockets of ink not taking)
   - These warrant direct outreach (call, not just message)

5. **When should we escalate to artist/studio contact?**
   - If customer reports concerning symptoms
   - If customer hasn't responded by 7d (check in)
   - If 1mo assessment shows unexpected problems
   - Artist can advise, customer can be referred to healthcare if needed

6. **How do we collect reviews?**
   - At each checkpoint (24h, 7d, 1mo)
   - Simple 1–5 star + open comment?
   - Or structured (design quality, artist professionalism, healing, value)?

## Invariants

1. **Messages are templated but personalized.** Same message to all, but customer/artist name included.
2. **Timing is precise.** 24h means ±2 hours from session end time.
3. **Escalation is automatic.** If customer reports concerning symptoms, alert artist/studio immediately.
4. **Review is optional.** Customer can skip, but encouraged at each point.
5. **Historical record.** Every message sent, every response, logged for future consultations (customer history).

## What Does NOT Live Here

- Medical advice (if suspected infection, refer to healthcare provider)
- Payment/touch-up booking (that's a separate booking flow)
- Marketing campaign logic (that's business logic, not automation data)

Post-Session Automations are: **Templated check-in messages at 24h, 7d, 1mo with review requests.**

## Examples

### 24-Hour Checkup Message

```
TRIGGER: SessionResult created 24 hours ago

MESSAGE TO CUSTOMER
Subject: How's your new tattoo? Quick check-in ✓

Hi [Customer Name],

Your tattoo session was yesterday! Here's what to expect in the next 24 hours:

✓ Normal: Some oozing, mild swelling, tender to touch, slight redness
✓ Normal: Light bleeding if you bump it
❌ Concerning: Heavy bleeding (not just oozing), excessive swelling, warmth, pus

How is yours feeling? Reply to this message or tap the link below:
[Quick health check form]

If you have concerns, reply directly or call the studio: [Phone #]

Your aftercare instructions: [Downloadable PDF link]

—[Artist Name] @ [Studio Name]

FOLLOW-UP
If customer reports concerning symptoms: Auto-alert to artist/studio + 
"Please contact customer directly to assess."

If customer replies normal: Log response, no further action until 7-day check.

If customer doesn't respond by 30 hours: Send reminder "Haven't heard from you, just want to make sure you're OK. Quick reply here: [link]"
```

### 7-Day Checkup Message

```
TRIGGER: SessionResult created 7 days ago

MESSAGE TO CUSTOMER
Subject: Your tattoo at 1 week – here's what's happening 👀

Hi [Customer Name],

One week in! Your tattoo is probably scabbing or starting to shed scabs. Here's the timeline:

Days 1–3: Oozing, swelling (DONE ✓)
Days 3–7: Scabbing appears (YOU ARE HERE)
Days 7–14: Scabs shed, real tattoo emerges
Weeks 2–4: Final healing, redness fades
Weeks 4–6: Fully healed and stable

📸 Please share a photo of how it looks right now (this helps us track healing):
[Photo upload link]

Common concern: "The colors look darker!" — Yes, this is normal (scabs make it look darker).
Common concern: "I see some ink falling off in the scabs!" — Normal, some will shed.

Any unusual symptoms? Reply here or call: [Phone #]

—[Artist Name] @ [Studio Name]

CUSTOMER RESPONSE OPTIONS
1. Upload photo: System stores photo for HealingProfile
2. Report concern: Escalate to artist + mark for 1-month assessment
3. No response by day 8: One more reminder, then stop

FOLLOW-UP BY ARTIST (if photo uploaded)
Artist reviews photo, notes if healing looks normal or concerning:
  - Normal: Store in HealingProfile, no action
  - Concerning: Message customer "I see [concern]. Here's what to do: [advice]"
```

### 1-Month Checkup Message

```
TRIGGER: SessionResult created ~30 days ago

MESSAGE TO CUSTOMER
Subject: Your tattoo is healed! Final check + touch-up offer 🎨

Hi [Customer Name],

One month! Your tattoo should be fully healed by now. How does it look?

This is our final healing check. We'd love to know:
  1. Are you happy with how it turned out?
  2. Does it need a touch-up? (edge definition, color depth, etc.)
  3. Any complications? (infections, allergic reactions, etc.)

📸 Final photo upload (we'll compare to day 7):
[Photo upload link]

⭐ Rate your experience (1–5 stars + comments):
[Review form]

TOUCH-UP OFFER
If you'd like to sharpen edges or deepen color, [Artist Name] offers 15–30 min touch-ups 
within the next 60 days at a discount. Interested? Reply here: [Yes/No]

If yes: We'll send you available dates + deposit info (usually $50–$100).

REFERRAL PROGRAM
Love your tattoo? Know someone who wants one? We offer referral bonuses: 
If you refer a friend and they book, you get $[amount] credit toward your next piece.
Share this link: [Referral link]

—[Artist Name] @ [Studio Name]

FOLLOW-UP DATA
- Photo uploaded: Stored in HealingProfile, used to assess final outcome
- Review submitted: Stored in Review, feeds into KnowledgeBase
- Touch-up interest: If yes, initiate new booking flow (separate from this automation)
- No response by day 35: Final reminder, then close out
```

## Data Model (Sketch)

```
AutomationCheckpoint {
  id: CheckpointId,
  session_id: SessionId,
  checkpoint_type: CheckpointType, // Day1, Day7, Day30
  scheduled_time: DateTime,
  message_template_id: String, // which template to use
  personalization: PersonalizationData, // customer name, artist name, studio name
  sent_time: Option<DateTime>,
  delivered: bool,
  customer_response: Option<String>, // open-ended reply
  customer_response_time: Option<DateTime>,
}

AutomationResponse {
  checkpoint_id: CheckpointId,
  response_type: ResponseType, // Photo, ConcernReport, Review, TouchUpInterest, Referral
  content: String,
  timestamp: DateTime,
  escalation_needed: bool, // true = alert artist/studio
  processed: bool,
}

ReviewRequest {
  checkpoint_id: CheckpointId,
  session_id: SessionId,
  rating: Option<u32>, // 1–5
  comment: Option<String>,
  submitted_at: Option<DateTime>,
  published: bool, // should review be published publicly?
}

CheckpointEscalation {
  checkpoint_id: CheckpointId,
  session_id: SessionId,
  reason: String, // "Infection suspected", "Excessive swelling", etc.
  alert_sent_to: Vec<String>, // artist emails, studio phone
  timestamp: DateTime,
  resolved: bool, // did customer confirm it was OK?
}
```

## Next Stage

Healing tracking continues via HealingProfile (customer reports ongoing, if multi-week recovery).

Customer satisfaction is captured via Review.

Data feeds into KnowledgeBase for patterns.

Repeat cycle decision: does customer want follow-up session?

RepeatBooking asks: **Does customer want a follow-up tattoo, or are they done?**
