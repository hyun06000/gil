---
id: action/open-contract
title: The action contract written when opening an executable position
summary: An executable Step opens only when you write what you are about to do in three fields. GIL does not make up that content.
applies_when:
  project: present
  step_status: none
related:
  - current
---

[When to read]
  When `gil open <kind>` refused with "you did not write what you are going to do".
  When it refused because one of the three fields is missing or empty.

[Do now]
  Write the action you are opening now in three fields and pass it on stdin.

      gil open <kind> <<'EOF'
      objective: …
      next_action: …
      done_when: …
      EOF

  These are the only fields.

{{open_requires}}

[Invariants]
  objective    the **one** purpose this action solves
  next_action  the **very next** action to perform in the real world now
  done_when    the **observable** completion condition that lets you close this action

  None of the three fields may be empty. A field with only spaces is empty too.
  Write only one action for one position — and only one Will is bound.
  Opening a Cycle (a container such as `gil open experiment`) needs no contract.

  **GIL does not make up these three sentences.** A kind name does not know *what* you will do.

[Correct example]
      objective: Verify the responsible point where a failed reservation changes the stock
      next_action: Run the public tests and acceptance to observe the failing state before the fix
      done_when: Have the result of comparing the stock and the ledger before and after the failed request

[Common failures]
      next_action: gil close
      done_when: Complete the work

  A GIL command was written in `next_action`. A GIL command is a means of recording, not work done in the real
  world. What you write here is **work done to folders, code and people**.

  `done_when` points to itself with "complete". Then no one can judge what must be seen
  to close it. Write **what, once in hand, means it is done**.

[Related topics]
  current
