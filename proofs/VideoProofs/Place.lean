-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The place in a film

A model of `reached` and `wait` in `src/play/step.rs` and of `jump_by` in `src/play/mod.rs`.
The program counts the first two in 128 bits. `wide_enough` shows that this is wide enough, so the numbers here may be as
large as they like. -/

namespace VideoProofs

/-- `step::reached` -/
def reached (base passed percent end_ : Nat) : Nat :=
  min (base + passed * percent / 100) end_

/-- `step::wait`, without its largest number -/
def wait (base place percent : Nat) : Nat :=
  ((place - base) * 100 + (percent - 1)) / percent

/-- `Playing::jump_by`, from the place where the film is -/
def moved (place : Nat) (by_ : Int) (end_ : Nat) : Nat :=
  min (place + by_).toNat end_

/-- However long it plays and however fast, the place lies inside the film. -/
theorem stays (base passed percent end_ : Nat) : reached base passed percent end_ ≤ end_ :=
  Nat.min_le_right ..

/-- A film that plays never goes back. -/
theorem goes_on {base passed later percent end_ : Nat} (h : passed ≤ later) :
    reached base passed percent end_ ≤ reached base later percent end_ := by
  have : passed * percent / 100 ≤ later * percent / 100 :=
    Nat.div_le_div_right (Nat.mul_le_mul_right _ h)
  unfold reached; omega

/-- A new speed, a pause and a jump begin to count at the same place. -/
theorem keeps_the_place {base percent end_ : Nat} (h : base ≤ end_) :
    reached base 0 percent end_ = base := by
  simp [reached]; omega

/-- At the normal speed a second of the clock is a second of the film. -/
theorem normal_speed (base passed end_ : Nat) :
    reached base passed 100 end_ = min (base + passed) end_ := by
  simp [reached]

/-- A jump lands inside the film. -/
theorem jump_stays (place : Nat) (by_ : Int) (end_ : Nat) : moved place by_ end_ ≤ end_ :=
  Nat.min_le_right ..

/-- A jump lands where it was asked, when that is a place in the film. -/
theorem lands_where_asked {place end_ : Nat} {by_ : Int}
    (low : 0 ≤ place + by_) (high : place + by_ ≤ end_) :
    (moved place by_ end_ : Int) = place + by_ := by
  unfold moved; omega

/-- Otherwise it lands at the end that is nearer. -/
theorem lands_at_an_end {place end_ : Nat} {by_ : Int} :
    (place + by_ < 0 → moved place by_ end_ = 0) ∧
      ((end_ : Int) < place + by_ → moved place by_ end_ = end_) := by
  unfold moved; omega

/-- The film is at a picture when its time has come. -/
theorem not_too_early {base place percent end_ : Nat}
    (h : 0 < percent) (inside : place ≤ end_) :
    place ≤ reached base (wait base place percent) percent end_ := by
  have := Nat.lt_mul_div_succ ((place - base) * 100 + (percent - 1)) h
  have le : (place - base) * 100 ≤ wait base place percent * percent := by
    unfold wait; rw [Nat.mul_comm _ percent]; rw [Nat.mul_add, Nat.mul_one] at this; omega
  unfold reached; omega

/-- It was not there before. -/
theorem not_too_late {base place percent end_ passed : Nat}
    (ahead : base < place) (h : 0 < percent) (early : passed < wait base place percent) :
    reached base passed percent end_ < place := by
  have most : wait base place percent * percent ≤ (place - base) * 100 + (percent - 1) :=
    Nat.div_mul_le_self ..
  have less : (passed + 1) * percent ≤ wait base place percent * percent :=
    Nat.mul_le_mul_right _ early
  rw [Nat.add_mul, Nat.one_mul] at less
  unfold reached; omega

/-- What the program counts fits into 128 bits, for times of 64 bits and speeds of 16. -/
theorem wide_enough {base passed percent : Nat}
    (hb : base < 2 ^ 64) (hp : passed < 2 ^ 64) (hs : percent < 2 ^ 16) :
    base + passed * percent < 2 ^ 128 ∧ base * 100 < 2 ^ 128 := by
  have := Nat.mul_le_mul (Nat.le_of_lt hp) (Nat.le_of_lt hs)
  constructor <;> omega

end VideoProofs
