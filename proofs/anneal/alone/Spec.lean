-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- For all sixteen cases, `alone` answers yes exactly when the sound does not
move and either the film was alone already, or sound is there and is late. So a
film never leaves a sound that moves, and never waits for one that is late. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::alone" id ∧
    ∀ moves was comes late : Bool,
      ∃ yes : Bool,
        Returns program id [.bool moves, .bool was, .bool comes, .bool late] (.bool yes) ∧
        (yes = true ↔ moves = false ∧ (was = true ∨ (comes = true ∧ late = true)))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
