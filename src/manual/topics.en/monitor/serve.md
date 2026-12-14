---
id: monitor/serve
title: Keep watching the current state in a browser
offered: false
summary: Open one loopback address and read the current Cycle, Step, Will and world in a browser. It is read-only, and the address lives only during this run.
related:
  - current
  - artifact/restore
---

[When to read]
  When you want to keep where you stand open on the side while you work.
  When you keep typing `gil monitor` again and again.

[Do now]
      gil monitor --serve

  One address line appears. Paste it into a browser.

      GIL Monitor shows the current project at this address.
      http://127.0.0.1:54321/<address of this run>

      This address is valid only during this run.
      Press Ctrl-C to stop.

[Invariants]
  It is read-only. Nothing is opened, closed or undone from this screen.
  It does not open a browser for you. A person decides which browser to use.
  The address is made new on each run, and it dies when the run ends.
  Knowing the address is the right to see this project — do not paste it into chats, issues or screen shares.
  It cannot be reached from outside this computer. The same goes for other machines on the same network.
  When files or `state.yaml` change, the screen follows on its own. When nothing changed, it does not read again.
  Stop it with Ctrl-C. When it stops, the screen and the address are gone, and nothing is left in the project.

[Correct example]
      gil monitor --serve

  If you only read once and finish, there is no need to watch.

      gil monitor
      gil monitor --html

[Wrong example]
      gil monitor --serve &

  If you send it to the background, you lose the way to stop it. Run it in the foreground and stop it with Ctrl-C.
