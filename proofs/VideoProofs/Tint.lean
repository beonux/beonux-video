-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # Text that can be read with every cover

A model of `contrast` and `hue` in `src/tint.rs`. The brightness of a colour is a whole number
of ten-thousandths here, so the 0.05 of WCAG 2 is 500. The tests of `src/tint.rs` measure the
colours themselves, in 3,600 hues. -/

namespace VideoProofs

/-- Text on a ground reaches 7 to 1, whichever of the two is the brighter one. -/
def isRead (text ground : Nat) : Prop :=
  7 * (min text ground + 500) ≤ max text ground + 500

/-- Light text that can be read on a ground can be read on every darker one. -/
theorem darker_is_no_worse {text ground darker : Nat} (light : ground ≤ text)
    (h : isRead text ground) (less : darker ≤ ground) : isRead text darker := by
  have light' := Nat.le_trans less light
  rw [isRead, Nat.min_eq_right light, Nat.max_eq_left light] at h
  rw [isRead, Nat.min_eq_right light', Nat.max_eq_left light']
  exact Nat.le_trans (Nat.mul_le_mul_left 7 (Nat.add_le_add_right less 500)) h

/-- Dark text that can be read on a ground can be read on every brighter one. -/
theorem brighter_is_no_worse {text ground brighter : Nat} (dark : text ≤ ground)
    (h : isRead text ground) (more : ground ≤ brighter) : isRead text brighter := by
  have dark' := Nat.le_trans dark more
  rw [isRead, Nat.min_eq_left dark, Nat.max_eq_right dark] at h
  rw [isRead, Nat.min_eq_left dark', Nat.max_eq_right dark']
  exact Nat.le_trans h (Nat.add_le_add_right more 500)

/-- Nothing is lost when the two change their places, as on a chosen line. -/
theorem read_both_ways (text ground : Nat) : isRead text ground ↔ isRead ground text := by
  unfold isRead; omega

/-- White is read on a ground of at most 1,000, and black on one of at least 3,000. The pages of all
sets lie outside of the gap between the two. -/
theorem white_needs (ground : Nat) (real : ground ≤ 10000) :
    isRead 10000 ground ↔ ground ≤ 1000 := by
  unfold isRead; omega

theorem black_needs (ground : Nat) : isRead 0 ground ↔ 3000 ≤ ground := by
  unfold isRead; omega

/-- `place`: every direction finds its bin. -/
theorem every_hue_has_a_bin (turn : Nat) : turn % 24 < 24 := Nat.mod_lt _ (by omega)

/-- `hue`: a colour counts from one part in 34. -/
def counts (some_ whole : Nat) : Prop := 0 < some_ ∧ whole ≤ some_ * 34

/-- A picture of one colour has it, and one without any has none. -/
theorem one_colour_counts {whole : Nat} (h : 0 < whole) : counts whole whole := by
  unfold counts; omega

theorem no_colour_never_counts (whole : Nat) : ¬counts 0 whole := by
  unfold counts; omega

end VideoProofs
