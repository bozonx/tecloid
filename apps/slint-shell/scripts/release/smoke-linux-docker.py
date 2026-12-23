#!/usr/bin/env python3
"""Run the release package smoke matrix against existing artifacts in Docker."""

import argparse
import json
from pathlib import Path
import subprocess


def main():
    script = Path(__file__).resolve()
    repo = script.parents[4]
    smoke = script.with_name("smoke-linux-package.sh").relative_to(repo).as_posix()
    matrix = json.loads(script.with_name("smoke-linux-matrix.json").read_text())

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, help="directory containing the release packages")
    parser.add_argument("--image", help="only run cases for this image")
    parser.add_argument("--package", help="only run cases for this package pattern from the matrix")
    args = parser.parse_args()

    artifacts = args.artifacts.resolve()
    if not artifacts.is_dir():
        parser.error(f"artifact directory does not exist: {artifacts}")
    cases = [
        case for case in matrix["include"]
        if (args.image is None or args.image == case["image"])
        and (args.package is None or args.package == case["package"])
    ]
    if not cases:
        parser.error("no matching smoke matrix cases")

    runs = []
    for case in cases:
        pattern = case["package"]
        candidates = sorted(path.name for path in artifacts.glob(pattern) if path.is_file())
        if len(candidates) != 1:
            parser.error(f"expected one {pattern} in {artifacts}, found: {', '.join(candidates) or 'none'}")
        package = candidates[0]
        prefix, suffix = pattern.split("*")
        version = package.removeprefix(prefix).removesuffix(suffix)
        if not version:
            parser.error(f"missing version in artifact name: {package}")
        runs.append((case["image"], package, version))

    failures = []
    for image, package, version in runs:
        print(f"Smoke / {image} / {package}", flush=True)
        try:
            result = subprocess.run([
                "docker", "run", "--rm", "--pull=always", "--platform=linux/amd64",
                "--volume", f"{repo}:/src:ro", "--volume", f"{artifacts}:/artifacts:ro",
                "--workdir", "/src", image, "sh", smoke, f"/artifacts/{package}", version,
            ])
        except OSError as error:
            parser.exit(1, f"Cannot run Docker: {error}\n")
        if result.returncode:
            failures.append(f"{image} / {package} (exit {result.returncode})")
    if failures:
        parser.exit(1, "Failed smoke cases:\n" + "\n".join(failures) + "\n")
    print(f"Passed all {len(runs)} smoke cases")


if __name__ == "__main__":
    main()
