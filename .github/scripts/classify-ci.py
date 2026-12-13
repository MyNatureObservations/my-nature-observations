"""Classify the checked-out GitHub change set and verify documentation changes."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys


DOCUMENTATION = {
    b"docs/development/MNO_C11_Windows_Release_Candidate.md",
    b"docs/development/MNO_Development_Production_Environments.md",
    b"docs/development/testing.md",
}
DOC_MODES = {
    b"A": (b"000000", b"100644"),
    b"D": (b"100644", b"000000"),
    b"M": (b"100644", b"100644"),
}
DIFF = ("diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--ignore-submodules=none")


def git(*args):
    return subprocess.check_output(("git", *args))


def commit(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-f]{40}", value):
        raise ValueError("Missing or invalid event commit")
    if git("cat-file", "-t", value) != b"commit\n":
        raise ValueError("Event SHA is not a commit")
    return value


def comparisons(event_name, event, expected_head):
    head = commit(expected_head)
    if git("rev-parse", "HEAD").decode().strip() != head:
        raise ValueError("Checkout does not match the event")
    if git("rev-parse", "--is-shallow-repository") != b"false\n":
        raise ValueError("Checkout history is shallow")

    if event_name == "push":
        before = commit(event["before"])
        if commit(event["after"]) != head:
            raise ValueError("Push head does not match the event")
        git("merge-base", "--is-ancestor", before, head)
        return [(before, head)]

    pull = event["pull_request"]
    base, tip = commit(pull["base"]["sha"]), commit(pull["head"]["sha"])
    if git("rev-list", "--parents", "-n", "1", head).decode().split() != [head, base, tip]:
        raise ValueError("PR checkout is not the expected test merge")
    merge_bases = git("merge-base", "--all", base, tip).decode().splitlines()
    if len(merge_bases) != 1:
        raise ValueError("PR comparison base is ambiguous")
    # Include the PR's changes and any changes introduced by the test merge.
    return [(commit(merge_bases[0]), tip), (base, head)]


def documentation_changes(base, head):
    raw = git(*DIFF, "--raw", "--no-abbrev", "-z", base, head, "--")
    fields = raw.split(b"\0")
    if fields.pop() or len(fields) % 2:
        raise ValueError("Incomplete Git change list")
    files = []
    for metadata, path in zip(fields[::2], fields[1::2]):
        old, new, _, _, status = metadata.removeprefix(b":").split()
        if path not in DOCUMENTATION or DOC_MODES.get(status) != (old, new):
            raise ValueError(f"Outside the documentation policy: {path!r}")
        if status != b"D":
            files.append(path.decode("ascii"))
    return bool(fields), files


def verification_mode(event_name, event, head):
    if event_name not in {"push", "pull_request"}:
        return "full"

    try:
        ranges = comparisons(event_name, event, head)
        changes = [documentation_changes(base, tip) for base, tip in ranges]
        if not any(changed for changed, _ in changes):
            raise ValueError("No paths changed")
    except (KeyError, OSError, TypeError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Using full verification: {error}", file=sys.stderr)
        return "full"

    try:
        for (base, tip), (_, files) in zip(ranges, changes):
            git(*DIFF, "--check", base, tip, "--")
            for path in files:
                git("show", f"{tip}:{path}").decode("utf-8")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Documentation verification failed: {error}", file=sys.stderr)
        if isinstance(error, subprocess.CalledProcessError) and error.output:
            print(error.output.decode("utf-8", errors="replace"), file=sys.stderr)
        return "documentation-fail"
    return "documentation-pass"


if __name__ == "__main__":
    event_name = os.environ.get("GITHUB_EVENT_NAME")
    if event_name not in {"push", "pull_request"}:
        print("full")
    else:
        try:
            event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
            print(verification_mode(event_name, event, os.environ.get("GITHUB_SHA")))
        except (KeyError, OSError, ValueError) as error:
            print(f"Using full verification: {error}", file=sys.stderr)
            print("full")
