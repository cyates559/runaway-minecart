"""One line for each thing the orchestrator should look at; runs until it is stopped.

    python -u .claude/skills/orchestrator/watch.py [<tell file>]

- a new message in the orchestrator's tell file (the text itself is read there)
- a pane of this project that has stood still for 4 minutes after working, has waited in a
  dialog for 1, or is gone
- new commits on main
Meant for a Monitor, while the user is away: each line wakes the orchestrator.
"""
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ME = "orchestrator"
EVERY = 15  # seconds
STILL, ASKS = 240, 60  # seconds before a pane that stands still, or waits in a dialog, is named


def run(*cmd):
    done = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=40)
    return done.stdout


GIT = Path(run("git", "-C", str(Path(__file__).parent), "rev-parse", "--path-format=absolute", "--git-common-dir").strip())
MAIN = GIT.parent
TELL = Path(sys.argv[1]) if len(sys.argv) > 1 else GIT / "tell" / f"{ME}.md"


def say(text):
    print(f"{time.strftime('%H:%M')} {text}", flush=True)


def messages():
    if not TELL.exists():
        return []
    text = TELL.read_text(encoding="utf-8", errors="replace")
    return re.findall(r"(?ms)^## \d{4}-\d\d-\d\d (\d\d:\d\d) from (\S+)\s+(.*?)(?=^## \d{4}-|\Z)", text)


def panes():
    """The named agents in this project's folders, and what each is doing."""
    ours = str(MAIN).replace("\\", "/").lower()
    agents = json.loads(run("herdr", "agent", "list"))["result"]["agents"]
    here = lambda a: (a.get("cwd") or "").replace("\\", "/").lower().startswith(ours)
    return {a["name"]: a.get("agent_status") for a in agents if a.get("name") and a["name"] != ME and here(a)}


def head():
    return run("git", "-C", str(MAIN), "rev-parse", "main").strip()


def main():
    read, main_at, known = len(messages()), head(), panes()
    since = {}  # a pane that worked and does so no longer: from when on, and whether it was named
    say(f"watching {len(known)} panes, main at {main_at[:7]}, {read} messages so far")
    fails = 0
    while True:
        time.sleep(EVERY)
        try:
            now, all_messages, there = time.time(), messages(), panes()
            for at, who, text in all_messages[read:]:
                say(f"message from {who}: {' '.join(text.split())[:110]}")
            read = len(all_messages)
            for name in known.keys() - there.keys():
                say(f"{name} is gone")
            for name, does in there.items():
                if does == "working":
                    since.pop(name, None)
                elif known.get(name) == "working":
                    since[name] = (now, False)
                begun, named = since.get(name, (now, True))
                if not named and now - begun >= (ASKS if does == "blocked" else STILL):
                    since[name] = (begun, True)
                    say(f"{name} {'waits in a dialog' if does == 'blocked' else 'has stopped'} since {time.strftime('%H:%M', time.localtime(begun))}")
            known, at = there, head()
            if at and at != main_at:
                log = run("git", "-C", str(MAIN), "log", "--format=%h %s", f"{main_at}..{at}").strip().splitlines()
                say(f"main moved by {len(log)}: " + " | ".join(line[:100] for line in log[:5]))
                main_at = at
            fails = 0
        except Exception as wrong:  # herdr or git not answering for a moment is no news
            fails += 1
            if fails == 8:
                say(f"the watcher itself fails: {wrong!r}"[:200])


if __name__ == "__main__":
    main()
