#!/usr/bin/env python3
"""Create the roadmap parent issues and sub-issues from documentation/roadmap/*.md.

GitHub issues are the source of truth for roadmap work. The Markdown files in
`documentation/roadmap/` are the reviewable definitions those issues are created
from: every file carries front matter (id, kind, title, milestone, labels,
parent) and the issue body below it.

The script is idempotent. It matches existing issues on their exact title and
reuses them, attaches each sub-issue to its parent through the sub-issues API,
and rewrites the index table between the markers in `documentation/ROADMAP.md`.

`--dry-run` performs no network calls and writes nothing; use it to review the
plan and the resulting index table.

Requires the GitHub CLI (`gh`) authenticated for the repository, and Issues
enabled in the repository settings.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST_DIR = ROOT / "documentation" / "roadmap"
ROADMAP = ROOT / "documentation" / "ROADMAP.md"
INDEX_BEGIN = "<!-- roadmap:index:begin -->"
INDEX_END = "<!-- roadmap:index:end -->"

REQUIRED = ("id", "kind", "title", "labels")
KINDS = ("parent", "sub")


def run(args: list[str], check: bool = True) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(args, cwd=ROOT, text=True, capture_output=True)
    if check and result.returncode != 0:
        detail = (result.stderr or result.stdout).strip()
        raise SystemExit(f"error: {' '.join(args)} failed\n{detail}")
    return result


def gh(*args: str) -> str:
    return run(["gh", *args]).stdout.strip()


def parse_item(path: Path) -> dict[str, str]:
    text = path.read_text(encoding="utf-8")
    if not text.startswith("---"):
        raise SystemExit(f"error: {path.relative_to(ROOT)} is missing front matter")
    end = text.find("\n---", 3)
    if end < 0:
        raise SystemExit(f"error: {path.relative_to(ROOT)} has unterminated front matter")

    meta: dict[str, str] = {}
    for line in text[4:end].splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        key, _, value = line.partition(":")
        meta[key.strip()] = value.strip().strip('"').strip("'")
    meta["body"] = text[end + 4 :].lstrip("\n").rstrip() + "\n"
    meta["path"] = str(path.relative_to(ROOT))
    return meta


def load_items() -> list[dict[str, str]]:
    items = []
    for path in sorted(MANIFEST_DIR.glob("*.md")):
        item = parse_item(path)
        item["labels_list"] = [label.strip() for label in item.get("labels", "").split(",") if label.strip()]
        items.append(item)
    return items


def validate(items: list[dict[str, str]]) -> None:
    ids = set()
    for item in items:
        missing = [field for field in REQUIRED if field not in item]
        if missing:
            raise SystemExit(f"error: {item['path']} is missing {', '.join(missing)}")
        if item["kind"] not in KINDS:
            raise SystemExit(f"error: {item['path']} has unknown kind `{item['kind']}`")
        if item["kind"] == "parent" and "milestone" not in item:
            raise SystemExit(f"error: parent {item['id']} needs a milestone")
        if item["kind"] == "sub" and "parent" not in item:
            raise SystemExit(f"error: sub-issue {item['id']} needs a parent")
        if item["id"] in ids:
            raise SystemExit(f"error: duplicate id `{item['id']}` in {item['path']}")
        ids.add(item["id"])
        if not item["body"].strip():
            raise SystemExit(f"error: {item['path']} has an empty body")

    for item in items:
        if item["kind"] == "parent":
            if not item["milestone"].isdigit():
                raise SystemExit(f"error: parent {item['id']} needs a numeric milestone")
            continue
        parent = item.get("parent", "")
        if not parent:
            raise SystemExit(f"error: sub-issue {item['id']} needs a parent")
        match = next((candidate for candidate in items if candidate["id"] == parent), None)
        if match is None or match["kind"] != "parent":
            raise SystemExit(f"error: sub-issue {item['id']} points at unknown parent `{parent}`")


def sub_order(item: dict[str, str]) -> int:
    value = item.get("order", "50")
    return int(value) if value.isdigit() else 50


def ordered(items: list[dict[str, str]]) -> list[dict[str, str]]:
    parents = sorted(
        (item for item in items if item["kind"] == "parent"),
        key=lambda item: int(item["milestone"]),
    )
    result: list[dict[str, str]] = []
    for parent in parents:
        result.append(parent)
        children = [item for item in items if item["kind"] == "sub" and item.get("parent") == parent["id"]]
        result.extend(sorted(children, key=sub_order))
    return result


def milestone_url(repo: str, number: str) -> str:
    return f"https://github.com/{repo}/milestone/{number}"


def issue_url(repo: str, number: int) -> str:
    return f"https://github.com/{repo}/issues/{number}"


def render_index(items: list[dict[str, str]], repo: str, numbers: dict[str, int]) -> str:
    rows = [
        "| Phase | Milestone | Parent issue | Open sub-issues |",
        "| --- | --- | --- | --- |",
    ]
    parents = sorted(
        (item for item in items if item["kind"] == "parent"),
        key=lambda item: int(item["milestone"]),
    )
    for parent in parents:
        milestone = f"[#{parent['milestone']}]({milestone_url(repo, parent['milestone'])})"
        number = numbers.get(parent["id"])
        if number:
            issue = f"[#{number}]({issue_url(repo, number)})"
        else:
            issue = f"pending (`{parent['id']}`)"
        children = [item for item in items if item.get("parent") == parent["id"]]
        rows.append(f"| {parent['title']} | {milestone} | {issue} | {len(children)} |")
    return "\n".join(rows)


def update_roadmap(block: str) -> None:
    text = ROADMAP.read_text(encoding="utf-8")
    start = text.find(INDEX_BEGIN)
    end = text.find(INDEX_END)
    if start < 0 or end < 0 or end < start:
        raise SystemExit(f"error: {ROADMAP.relative_to(ROOT)} is missing the roadmap index markers")
    start += len(INDEX_BEGIN)
    ROADMAP.write_text(text[:start] + "\n" + block + "\n" + text[end:], encoding="utf-8")


def repo_slug() -> str:
    return gh("repo", "view", "--json", "nameWithOwner", "-q", ".nameWithOwner")


def issues_enabled() -> bool:
    return gh("repo", "view", "--json", "hasIssuesEnabled", "-q", ".hasIssuesEnabled") == "true"


def milestone_titles(repo: str) -> dict[str, str]:
    raw = gh("api", f"repos/{repo}/milestones?state=all&per_page=100")
    return {str(item["number"]): item["title"] for item in json.loads(raw)}


def existing_labels(repo: str) -> set[str]:
    raw = gh("label", "list", "--repo", repo, "--limit", "100", "--json", "name")
    return {item["name"] for item in json.loads(raw)}


def existing_issues(repo: str) -> dict[str, int]:
    """Map exact issue titles to numbers so re-runs never duplicate an issue."""
    raw = gh(
        "issue",
        "list",
        "--repo",
        repo,
        "--state",
        "all",
        "--limit",
        "500",
        "--json",
        "number,title",
    )
    return {item["title"]: int(item["number"]) for item in json.loads(raw or "[]")}


def create_issue(repo: str, item: dict[str, str], milestone: str, labels: list[str]) -> int:
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as body:
        body.write(item["body"])
        body_path = body.name
    args = [
        "issue",
        "create",
        "--repo",
        repo,
        "--title",
        item["title"],
        "--body-file",
        body_path,
        "--milestone",
        milestone,
    ]
    for label in labels:
        args.extend(["--label", label])
    url = gh(*args)
    Path(body_path).unlink(missing_ok=True)
    return int(url.rstrip("/").rsplit("/", 1)[1])


def issue_database_id(repo: str, number: int) -> int:
    return int(gh("api", f"repos/{repo}/issues/{number}", "--jq", ".id"))


def link_sub_issue(repo: str, parent: int, child: int) -> bool:
    child_id = issue_database_id(repo, child)
    result = run(
        [
            "gh",
            "api",
            "--method",
            "POST",
            f"repos/{repo}/issues/{parent}/sub_issues",
            "-F",
            f"sub_issue_id={child_id}",
        ],
        check=False,
    )
    if result.returncode != 0:
        print(f"  ! could not link #{child} to #{parent}: {(result.stderr or result.stdout).strip()}")
        return False
    return True


def print_plan(items: list[dict[str, str]], repo: str, numbers: dict[str, int], labels: set[str] | None) -> None:
    for item in ordered(items):
        number = numbers.get(item["id"])
        action = f"reuse #{number}" if number else "create"
        kind = "parent" if item["kind"] == "parent" else f"sub of {item.get('parent')}"
        detail = f"milestone {item['milestone']}" if item["kind"] == "parent" else kind
        print(f"  {action:10} {item['kind']:6} {item['title']}  [{detail}]")
        if labels is not None:
            missing = [label for label in item["labels_list"] if label not in labels]
            if missing:
                print(f"             ! labels not in repository, will be skipped: {', '.join(missing)}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dry-run", action="store_true", help="print the plan and index table; no writes")
    parser.add_argument("--repo", help="OWNER/REPO (defaults to the current gh repository)")
    args = parser.parse_args()

    items = load_items()
    validate(items)
    repo = args.repo or "OWNER/REPO"

    if args.dry_run:
        print(f"Roadmap manifest: {len(items)} items in {MANIFEST_DIR.relative_to(ROOT)}")
        print_plan(items, repo, {}, None)
        print("\nROADMAP index table that would be written:\n")
        print(render_index(items, repo, {}))
        return 0

    repo = args.repo or repo_slug()
    if not issues_enabled():
        print(
            "error: GitHub Issues is disabled for this repository, so nothing was created.\n\n"
            "Enable it once, as a repository admin:\n"
            "  Settings → General → Features → Issues\n"
            "or with a token that has Administration write access:\n"
            f"  gh api --method PATCH repos/{repo} -F has_issues=true\n\n"
            "Then re-run: python3 scripts/roadmap-issues.py\n"
            "Until then the definitions in documentation/roadmap/ remain the checklist of record.",
            file=sys.stderr,
        )
        return 1

    milestones = milestone_titles(repo)
    labels = existing_labels(repo)
    known = existing_issues(repo)
    numbers: dict[str, int] = {
        item["id"]: known[item["title"]] for item in items if item["title"] in known
    }
    created = 0

    print(f"Repository: {repo}")
    print_plan(items, repo, numbers, labels)
    print()

    for item in ordered(items):
        number = known.get(item["title"])
        if number is not None:
            numbers[item["id"]] = number
            # Re-link on re-runs: the parent always comes first in `ordered`.
            if item["kind"] == "sub" and item["parent"] in numbers:
                link_sub_issue(repo, numbers[item["parent"]], number)
            continue

        if item["kind"] == "parent":
            milestone = milestones.get(item["milestone"])
            if milestone is None:
                raise SystemExit(f"error: milestone #{item['milestone']} does not exist in {repo}")
        else:
            milestone = milestones[item["milestone"]] if "milestone" in item else None
            if milestone is None:
                parent = next(candidate for candidate in items if candidate["id"] == item["parent"])
                milestone = milestones.get(parent["milestone"])
                if milestone is None:
                    raise SystemExit(
                        f"error: milestone #{parent['milestone']} does not exist in {repo}"
                    )

        item_labels = [label for label in item["labels_list"] if label in labels]
        number = create_issue(repo, item, milestone, item_labels)
        known[item["title"]] = number
        numbers[item["id"]] = number
        created += 1
        print(f"  + #{number} {item['title']}")

        if item["kind"] == "sub":
            parent_number = numbers.get(item["parent"])
            if parent_number is None:
                parent_number = known.get(next(c["title"] for c in items if c["id"] == item["parent"]))
            if parent_number:
                link_sub_issue(repo, parent_number, number)

    update_roadmap(render_index(items, repo, numbers))

    print(f"\nCreated {created} issue(s); {len(numbers) - created} already existed.")
    print(f"Updated the roadmap index table in {ROADMAP.relative_to(ROOT)}.")
    print(
        "\nNext steps:\n"
        "  - Close the Phase 1 parent once the back-link rail pull request is merged.\n"
        "  - Add the e2e check to branch protection when it lands in CI (the API token may not be\n"
        "    allowed to change repository settings).\n"
        "  - Commit the regenerated documentation/ROADMAP.md."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
