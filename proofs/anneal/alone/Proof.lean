-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Expected
import Anneal.MirWp
import Anneal.MirSymExec
import Init.Data.BitVec.Bootstrap
import Init.Data.BitVec.Lemmas
import Init.Omega
import Init.SimpLemmas
import Init.Tactics

namespace Proof

open Trusted.MirAst Trusted.MirSemantics
open Anneal.MirWp Anneal.MirTotal Anneal.MirSymExec Spec

/-! ## What the compiled function computes -/

noncomputable def answer : SymBool :=
  .bin .bitAnd (.not (.var 0)) (.bin .bitOr (.var 1) (.bin .bitAnd (.var 2) (.var 3)))
noncomputable def vars : List SymVal :=
  [.bool (.var 0), .bool (.var 1), .bool (.var 2), .bool (.var 3)]

theorem run :
    symRunSteps Captured.body_0 80 (symEntry Captured.body_0 vars) = .ret (.bool answer) := rfl

/-- The four answers, by the place of their argument. -/
noncomputable def envOf (a b c d : Bool) : SymEnv := fun id =>
  match id with
  | 0 => .bool a
  | 1 => .bool b
  | 2 => .bool c
  | _ => .bool d

theorem answer_eval (a b c d : Bool) : answer.eval (envOf a b c d) = (!a && (b || (c && d))) := by
  simp only [answer, SymBool.eval, evalBinOpComp_eq]
  cases a <;> cases b <;> cases c <;> cases d <;> rfl

/-! ## The claim -/

theorem all : tells Captured.program := by
  refine ⟨0, ⟨_, rfl, by decide⟩, fun a b c d => ⟨answer.eval (envOf a b c d), ?_, ?_⟩⟩
  · have ok : ValidEntryArgs Captured.body_0 (vars.map (SymVal.eval (envOf a b c d))) :=
      checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, rfl, checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, rfl,
        checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, rfl, checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, rfl,
          rfl⟩⟩⟩⟩
    exact (symRunSteps_entry_behavior (p := Captured.program) (defId := 0)
      rfl rfl (envOf a b c d) ok run).2.2.1
  · rw [answer_eval]
    cases a <;> cases b <;> cases c <;> cases d <;> decide

/-! ## No input at all makes it panic or run for ever -/

theorem safe : BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) := by
  refine symRun_bodyVerified rfl rfl (symRunSteps_ret_symRun run) ?_
  intro xs valid _
  obtain ⟨a, _, rfl, ha, r⟩ := checkArgsMatch_cons_iff.mp valid
  obtain ⟨b, _, rfl, hb, r⟩ := checkArgsMatch_cons_iff.mp r
  obtain ⟨c, _, rfl, hc, r⟩ := checkArgsMatch_cons_iff.mp r
  obtain ⟨d, _, rfl, hd, r⟩ := checkArgsMatch_cons_iff.mp r
  cases checkArgsMatch_nil_iff.mp r
  obtain ⟨a, rfl⟩ := checkVal_bool_iff.mp ha
  obtain ⟨b, rfl⟩ := checkVal_bool_iff.mp hb
  obtain ⟨c, rfl⟩ := checkVal_bool_iff.mp hc
  obtain ⟨d, rfl⟩ := checkVal_bool_iff.mp hd
  exact ⟨envOf a b c d, rfl⟩

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, all⟩
  intro id body found
  match id with
  | 0 =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst body
    exact safe
  | _ + 1 => cases found

end Proof
