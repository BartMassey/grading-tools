#!/usr/bin/env python3
"""Run the seven Exercism grading suites on temporary crate copies."""

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import tomllib


TESTS = Path(__file__).resolve().parent / "tests"
EXERCISES = (
    "reverse-string", "difference-of-squares", "prime-factors",
    "matching-brackets", "collatz-conjecture", "bob", "robot-simulator",
)
EXCLUDED = {"target", ".git", ".hg", ".svn", "__pycache__"}


def find_crates(root, exercises):
    """Find exercise packages, allowing wrapper directories and underscores."""
    found = {name: [] for name in exercises}
    errors = []
    for directory, children, files in os.walk(root, followlinks=False):
        children[:] = sorted(name for name in children if name not in EXCLUDED)
        if "Cargo.toml" not in files:
            continue
        manifest = Path(directory) / "Cargo.toml"
        try:
            data = tomllib.loads(manifest.read_text())
            package = data.get("package", {}).get("name", "")
            exercise = package.replace("_", "-")
        except (OSError, ValueError, AttributeError) as error:
            errors.append(f"{manifest}: {error}")
            continue
        if exercise in found:
            found[exercise].append((manifest.parent, package))
    return found, errors


def run(command, cwd, timeout, env=None):
    """Report Cargo failures and terminate the process group on timeout."""
    print("  $ " + " ".join(command), flush=True)
    try:
        with subprocess.Popen(
            command, cwd=cwd, env=env, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, text=True, start_new_session=True,
        ) as process:
            try:
                output, _ = process.communicate(timeout=timeout)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                output, _ = process.communicate()
                print(output, end="")
                print(f"  TIMEOUT after {timeout:g} seconds", flush=True)
                return False
    except OSError as error:
        print(f"  ERROR: {error}", flush=True)
        return False
    print(output, end="", flush=True)
    return process.returncode == 0


def check_crate(source, package, exercise, args):
    """Keep manifests, test files, lockfiles, and targets out of the original."""
    with tempfile.TemporaryDirectory(prefix="grade-exercism-") as temporary:
        work = Path(temporary)
        crate = work / "submission"
        shutil.copytree(source, crate, ignore=shutil.ignore_patterns(*EXCLUDED))
        harness = work / "harness"
        (harness / "tests").mkdir(parents=True)
        shutil.copyfile(TESTS / f"{exercise}.rs", harness / "tests/grading.rs")
        # The dependency alias avoids assuming the library's crate name.
        (harness / "Cargo.toml").write_text(
            '[package]\nname = "exercism-grading"\nversion = "0.0.0"\n'
            'edition = "2021"\n\n[workspace]\n\n'
            '[dependencies.submission]\n'
            f'package = {json.dumps(package)}\npath = "../submission"\n'
        )
        env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"))

        def cargo(arguments, directory, warnings=False):
            command = ["cargo", "+stable", *arguments]
            if args.offline and arguments[0] != "fmt":
                command.insert(3, "--offline")
            command_env = env.copy()
            if warnings:
                command_env["RUSTFLAGS"] = (
                    command_env.get("RUSTFLAGS", "") + " -D warnings"
                ).strip()
            return run(command, directory, args.timeout, command_env)

        results = [cargo(["test", "--test", "grading", "--", "--nocapture"], harness)]
        if args.checks:
            results.append(cargo(["check", "--all-targets"], crate, warnings=True))
            results.append(cargo(["fmt", "--", "--check"], crate))
            results.append(cargo(["clippy", "--all-targets", "--", "-D", "warnings"], crate))
        if args.student_tests:
            results.append(cargo(["test"], crate))
        return all(results)


def grade(root, args):
    """Report each exercise independently; missing or duplicate crates fail."""
    exercises = args.exercise or EXERCISES
    found, errors = find_crates(root, exercises)
    print(f"\nSubmission: {root}", flush=True)
    for error in errors:
        print(f"  Invalid manifest: {error}", flush=True)
    results = []
    for exercise in exercises:
        matches = found[exercise]
        print(f"\n* {exercise}", flush=True)
        if not matches:
            status = "MISSING"
        elif len(matches) > 1:
            status = "DUPLICATE: " + ", ".join(str(path) for path, _ in matches)
        else:
            source, package = matches[0]
            try:
                status = "PASS" if check_crate(source, package, exercise, args) else "FAIL"
            except (OSError, shutil.Error) as error:
                status = f"ERROR: {error}"
        results.append((exercise, status))
        print(f"{exercise}: {status}", flush=True)
    print(f"\nSummary: {root.name}", flush=True)
    for exercise, status in results:
        print(f"  {exercise}: {status}", flush=True)
    return not errors and all(status == "PASS" for _, status in results)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("submission", type=Path, nargs="?", default=Path.cwd(),
                        help="one submission, or parent of submissions with --batch")
    parser.add_argument("--batch", action="store_true",
                        help="grade each immediate, non-hidden subdirectory")
    parser.add_argument("--checks", action="store_true",
                        help="also check compiler warnings, rustfmt, and clippy")
    parser.add_argument("--student-tests", action="store_true",
                        help="also run the submitted unit, integration, and doc tests")
    parser.add_argument("--exercise", choices=EXERCISES, action="append",
                        help="select an exercise (repeatable; default: all seven)")
    parser.add_argument("--offline", action="store_true",
                        help="use only locally cached Cargo dependencies")
    parser.add_argument("--timeout", type=float, default=120,
                        help="seconds per Cargo command (default: 120)")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    root = args.submission.resolve()
    if not root.is_dir():
        parser.error(f"not a directory: {root}")
    if args.batch:
        submissions = sorted(path for path in root.iterdir()
                             if path.is_dir() and not path.name.startswith("."))
    else:
        submissions = [root]
    if not submissions:
        parser.error("no submission directories found")
    results = [(path, grade(path, args)) for path in submissions]
    print("\nOverall:", flush=True)
    for path, ok in results:
        print(f"  {path.name}: {'PASS' if ok else 'FAIL'}", flush=True)
    return 0 if all(ok for _, ok in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
