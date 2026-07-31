# Studio Discovery

## Definition

Studio Discovery is how a customer finds and evaluates tattoo artists/studios.

It answers: **Where can I get my tattoo done, and who should I trust?**

## Input

Customer's need for a tattoo.

## Output

An ordered list of artists ranked by fit to customer's criteria.

## Key Questions

1. **What does a customer actually search for?**
   - Portfolio fit (can they do my style?)
   - Reviews/credibility (will they do good work?)
   - Availability (can they do it in my timeframe?)
   - Price (does it fit my budget?)
   - Location (can I get there?)
   - Vibe (do I like this artist?)

2. **How do we represent "artist search criteria"?**
   - Style preferences (geometric, photorealistic, etc.)
   - Budget range (min/max in dollars)
   - Timeline urgency (weeks until desired session)
   - Placement type (what's being tattooed affects artist choice)
   - Experience level (first tattoo? Veteran?)
   - Geographic preference (local, willing to travel, distance limit)

3. **What makes an artist "matching"?**
   - Portfolio includes or suggests competence in requested style
   - Reviews suggest reliability and quality
   - Has availability in customer's timeframe
   - Price point overlaps with budget
   - Location is accessible

4. **How do we rank matches?**
   - By portfolio fit (primary)
   - By review score
   - By availability (urgent need weights high availability)
   - By price alignment
   - By customer reviews mentioning their specific request (social proof)

5. **What data do we need about each artist?**
   - Style specializations
   - Portfolio (images of past work)
   - Review data (rating, volume, sentiment)
   - Availability (how far ahead booked)
   - Price per hour or per piece
   - Location and accessibility
   - Response time to inquiries
   - Booking mechanism (Instagram DM, website form, etc.)

## Invariants

1. **Search criteria must be valid.** Budget > 0, timeline > 0, style recognized.
2. **Artist profiles must be current.** Availability and price are snapshots; data can age.
3. **Rankings are deterministic.** Same criteria always produce same ranking (allows testing).
4. **No duplicates.** Each artist appears once in results.
5. **Top result is best fit.** Ranking algorithm must be verifiable and explainable.

## What Does NOT Live Here

- Consultation with the artist (that comes later)
- Booking agreement (that's next phase)
- Artist's internal schedule/capacity (private)
- Payment processing (that's infrastructure)

Studio Discovery is: **Finding and ranking artists by fit.**

## Examples

### Example 1: Customer with Clear Criteria

```
Customer: Morgan
Criteria:
  - Style: Geometric
  - Budget: $300–$600
  - Timeline: 4 weeks available
  - Placement: Forearm
  - Skill level: Have 2 prior tattoos
  - Location: Within 50 km
```

**Search Results (Ranked):**

```
1. Artist: Jordan @ Stone Studio
   - Geometric specialization: ✓ Strong portfolio
   - Reviews: 4.8/5 (120 reviews)
   - Availability: Can book in 2 weeks
   - Price: $500–$700 per session
   - Location: 12 km away
   - Response time: <4 hours
   - Fit Score: 0.94 (excellent)
   Reasoning: Strong geometry portfolio, price overlaps, available in timeframe

2. Artist: Casey @ Ink Collective
   - Geometric specialization: ✓ Good portfolio
   - Reviews: 4.6/5 (89 reviews)
   - Availability: Can book in 3 weeks
   - Price: $400–$600 per session
   - Location: 35 km away
   - Response time: <12 hours
   - Fit Score: 0.87 (good)
   Reasoning: Excellent price fit, good geometry skills, slightly farther

3. Artist: Riley @ Downtown Tattoo
   - Geometric specialization: ~ Minor (mixed styles)
   - Reviews: 4.5/5 (210 reviews)
   - Availability: 8 weeks booked (conflict)
   - Price: $450–$550 per session
   - Location: 8 km away
   - Response time: <24 hours
   - Fit Score: 0.62 (acceptable, but availability gap)
   Reasoning: Close by and reliable, but availability doesn't match timeline
```

### Example 2: Customer with Vague Criteria

```
Customer: Alex
Criteria:
  - Style: "Something original"
  - Budget: Unspecified
  - Timeline: "Someday"
  - Placement: Not sure
  - Skill level: First tattoo
  - Location: Local
```

**Search Result:**

```
ERROR: Criteria too vague to search meaningfully.

Required clarifications:
  - What style appeals to you? (photorealistic, watercolor, minimalist, etc.)
  - What's your budget range? (even rough: $100–$500?)
  - Timeline: weeks, months, or whenever?
  - Where on your body? (or open to suggestion?)

Once clarified, we can rank artists properly.
```

## Data Model (Sketch)

```
ArtistSearchCriteria {
  style_preferences: Vec<Style>,
  budget_range: (min_cents: u32, max_cents: u32),
  timeline_weeks: u32,
  placement_type: Option<Placement>,
  experience_level: ExperienceLevel, // FirstTime, Experienced, Veteran
  geographic_preference: Location,
  max_travel_km: u32,
}

ArtistProfile {
  id: ArtistId,
  name: String,
  styles: Vec<Style>,
  portfolio: Vec<PortfolioImage>,
  reviews: ReviewSummary, // avg_rating, count, sentiment
  availability: Availability, // earliest_booking_date, sessions_per_month
  pricing: PricingModel, // per_hour or per_piece
  location: Location,
  response_time: Duration,
  booking_method: BookingChannel, // instagram_dm, website_form, email, etc
  specializations: Vec<Specialization>,
}

ArtistRanking {
  artist_id: ArtistId,
  fit_score: f32, // 0.0–1.0
  reasons: Vec<String>, // why this artist matches
  ranking_position: usize, // 1st, 2nd, 3rd, etc.
}
```

## Next Stage

Customer selects an artist from the ranking and initiates contact → BookingInquiry.

BookingInquiry asks: **What happens when customer reaches out?**
