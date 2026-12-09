"""Check the npm publish workflow (standard library only, no network).

The workflow file must:
  - run on the tags npm-v* and on workflow_dispatch;
  - run every `npm publish` without --dry-run only on a tag npm-v*, in a job that
    has `environment: npm`;
  - check, in that publish job, that the tag is npm-v + the package version;
  - run `npm publish --dry-run --access public` for a manual run;
  - pin every action by a full 40-character commit sha, with a comment;
  - give id-token: write only to the publish job.

Each failure is printed as FILE:LINE: rule. Exit status 1 when a rule fails.

Usage:
  python3 -I tools/check_npm_workflow.py [FILE]   check FILE (default .github/workflows/npm.yml)
  python3 -I tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES = re.compile(r"^\s*(?:-\s+)?uses:")
PINNED = re.compile(r"^\s*(?:-\s+)?uses:\s*\S+@[0-9a-f]{40}\s+# \S")
PUBLISH = re.compile(r"npm publish\b")
TAG_ONLY_IF = re.compile(r"^    if: .*github\.ref_type == 'tag'", re.MULTILINE)
TAG_NPM_IF = re.compile(r"^    if: .*startsWith\(github\.ref_name, 'npm-v'\)", re.MULTILINE)
ENVIRONMENT = re.compile(r"^    environment: npm\s*$", re.MULTILINE)
VERSION_CHECK = re.compile(r'npm-v\$v"')
VERSION_READ = re.compile(r"package\.json'\)\.version")
DRY_RUN = "npm publish --dry-run --access public"
GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - run: bash wasm/build-npm.sh --locked
      - name: Dry run of the publish
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        run: |
          v=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$v" ]; then exit 1; fi
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def jobs(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first line index, end index) for each job under jobs:."""
    found: list[list[object]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            found.append([match.group(1), index, len(lines)])
    for position in range(len(found) - 1):
        found[position][2] = found[position + 1][1]
    return [(str(item[0]), int(item[1]), int(item[2])) for item in found]


def check_tags(name: str, lines: list[str], errors: list[str]) -> None:
    """Refuse a tags trigger that is not npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^\s+tags:", line)]
    if not tag_lines:
        errors.append(f"{name}:1: no tags trigger: the tag pattern must be npm-v*")
    errors.extend(
        f"{name}:{i + 1}: tag pattern is not npm-v*"
        for i in tag_lines
        if "'npm-v*'" not in lines[i]
    )


def job_at(blocks: list[tuple[str, int, int]], total: int, index: int) -> tuple[str, int, int]:
    """Return the job that holds the line `index`."""
    for job_name, start, end in blocks:
        if start <= index < end:
            return job_name, start, end
    return "", 0, total


def check_publish(name: str, lines: list[str], errors: list[str]) -> set[str]:
    """Refuse a real npm publish that a manual run can reach. Return the publish job names."""
    blocks = jobs(lines)
    publish_jobs: dict[str, int] = {}
    for i, line in enumerate(lines):
        if line.lstrip().startswith("#") or not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job_name, start, end = job_at(blocks, len(lines), i)
        block = "\n".join(lines[start:end])
        if not (TAG_ONLY_IF.search(block) and TAG_NPM_IF.search(block)):
            errors.append(f"{name}:{i + 1}: npm publish without --dry-run can run on "
                          f"workflow_dispatch (job {job_name} has no tag-only if for npm-v*)")
        publish_jobs[job_name] = start
    for job_name, start in publish_jobs.items():
        end = next(end for n, s, end in blocks if n == job_name)
        block = "\n".join(lines[start:end])
        if not ENVIRONMENT.search(block):
            errors.append(f"{name}:{start + 1}: publish job {job_name} has no environment: npm")
        if not (VERSION_CHECK.search(block) and VERSION_READ.search(block)):
            errors.append(f"{name}:{start + 1}: publish job {job_name} has no tag/version check "
                          "(tag must be npm-v + version in wasm/js/package.json)")
    return set(publish_jobs)


def check_pins_and_tokens(name: str, lines: list[str], publish_jobs: set[str],
                          errors: list[str]) -> None:
    """Refuse an unpinned action and an id-token grant outside the publish job."""
    blocks = jobs(lines)
    for i, line in enumerate(lines):
        if USES.match(line) and not PINNED.match(line):
            errors.append(f"{name}:{i + 1}: action is not pinned by a full 40-character "
                          "commit sha with a comment: " + line.strip())
        if "id-token: write" in line:
            job_name, _, _ = job_at(blocks, len(lines), i)
            if job_name not in publish_jobs:
                errors.append(f"{name}:{i + 1}: id-token: write is allowed only in the publish "
                              f"job, not in {job_name}")


def check(name: str, text: str) -> list[str]:
    """Return the failure strings for the text of the workflow file `name`."""
    lines = text.splitlines()
    errors: list[str] = []
    check_tags(name, lines, errors)
    publish_jobs = check_publish(name, lines, errors)
    if DRY_RUN not in text:
        errors.append(f"{name}:1: no manual dry run: {DRY_RUN} is required")
    check_pins_and_tokens(name, lines, publish_jobs, errors)
    return errors


def mutations() -> list[tuple[str, str, str, str]]:
    """Return (label, old, new, expected message) for each broken copy of GOOD."""
    tag_if = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
    checkout = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"
    version = 'if [ "$GITHUB_REF_NAME" != "npm-v$v" ]; then exit 1; fi'
    return [
        ("publish without tag-only if", tag_if, "", "can run on workflow_dispatch"),
        ("dry run replaced by publish", "run: " + DRY_RUN,
         "run: npm publish --access public", "can run on workflow_dispatch"),
        ("no environment npm", "    environment: npm\n", "", "environment: npm"),
        ("tag pattern not npm-v*", "tags: ['npm-v*']", "tags: ['v*']", "tag pattern is not npm-v*"),
        ("no tag/version check", version, "true", "tag/version check"),
        ("unpinned action", checkout, "actions/checkout@v4", "not pinned"),
    ]


def self_test() -> int:
    """Refuse a broken copy of GOOD and accept GOOD. Return the exit status."""
    good_errors = check("good.yml", GOOD)
    if good_errors:
        print("self-test: good file rejected: " + "; ".join(good_errors), file=sys.stderr)
        return 1
    for label, old, new, expected in mutations():
        if old not in GOOD:
            print(f"self-test: mutation {label} does not match the good file", file=sys.stderr)
            return 1
        errors = check("bad.yml", GOOD.replace(old, new, 1))
        if not any(expected in error and re.search(r":\d+: ", error) for error in errors):
            print(f"self-test: {label} was not refused with '{expected}'", file=sys.stderr)
            return 1
    print("check_npm_workflow self-test: good file accepted, each broken case refused")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file. Return the exit status."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    path = Path(argv[1] if len(argv) > 1 else DEFAULT)
    errors = check(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"{path}: npm publish gate checked")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
