-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The choice of subtitles as one number

A model of `Wish::note` and `Wish::from_note` in `src/ask/mod.rs`, for the one wish that is
not simply its own number: 0 stands for no subtitles, and every track moves up by one. That
bytes are read only where they are is proved in beonux-common. -/

namespace VideoProofs

/-- A track has a number of 32 bits, a note has one of 64. -/
abbrev Track := Fin (2 ^ 32)

/-- `Wish::Subtitles(chosen).note()` -/
def note : Option Track → Nat
  | none => 0
  | some track => track + 1

/-- `Wish::from_note(3, value)`: no wish, or a wish for no subtitles or for a track -/
def fromNote (value : Nat) : Option (Option Track) :=
  if value = 0 then some none
  else if h : value - 1 < 2 ^ 32 then some (some ⟨value - 1, h⟩)
  else none

/-- Every choice comes back. -/
theorem choice_comes_back (chosen : Option Track) : fromNote (note chosen) = some chosen := by
  cases chosen with
  | none => rfl
  | some track => simp [fromNote, note]

/-- So no two choices look the same. -/
theorem choices_differ {one other : Option Track} (same : note one = note other) : one = other := by
  have h := congrArg fromNote same
  simpa [choice_comes_back] using h

/-- Every number that is taken for a choice is the note of that choice. -/
theorem only_notes_are_read {value : Nat} {chosen : Option Track}
    (h : fromNote value = some chosen) : note chosen = value := by
  unfold fromNote at h
  split at h
  · cases h; simp_all [note]
  · split at h <;> cases h
    simp only [note]; omega

/-- The largest one fits into the note. -/
theorem note_fits (chosen : Option Track) : note chosen < 2 ^ 64 := by
  cases chosen with
  | none => simp [note]
  | some track => have := track.isLt; simp only [note]; omega

end VideoProofs
