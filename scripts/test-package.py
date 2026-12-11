"""Verify the published archive includes and passes the repository test suite."""

import json
import pathlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib


def main():
    root = pathlib.Path(__file__).resolve().parent.parent
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    package = manifest["package"]
    rdf_requirement = manifest["dependencies"]["rdf-structural-model"]
    stem = f"{package['name']}-{package['version']}"
    sources = subprocess.check_output(
        ["git", "ls-files", "tests/", "docs/guides/"], cwd=root, text=True
    ).splitlines()
    if not any(name.startswith("tests/") for name in sources):
        raise RuntimeError("No tracked integration tests found")

    with tempfile.TemporaryDirectory(prefix="shacl-model-package-") as directory:
        target = pathlib.Path(directory)
        subprocess.run(
            [
                "cargo", "package", "--allow-dirty", "--no-verify",
                "--target-dir", str(target),
            ],
            cwd=root, check=True,
        )
        with tarfile.open(target / "package" / f"{stem}.crate") as archive:
            members = set(archive.getnames())
            missing = [name for name in sources if f"{stem}/{name}" not in members]
            if missing:
                raise RuntimeError(f"Published archive omits tests or guides: {', '.join(missing)}")
            archive.extractall(target / "unpacked", filter="data")

        # Cargo excludes nested packages, so ship a consumer manifest template
        # and materialize it outside each source tree before testing.
        for label, source in [("checkout", root), ("archive", target / "unpacked" / stem)]:
            fixture = source / "tests/fixtures/shared-model-consumer"
            consumer = target / f"consumer-{label}"
            consumer.mkdir()
            consumer_manifest = (
                (fixture / "consumer.toml")
                .read_text()
                .replace('"__SHACL_ROOT__"', json.dumps(str(source)))
                .replace('"__RDF_REQUIREMENT__"', json.dumps(rdf_requirement))
            )
            (consumer / "Cargo.toml").write_text(consumer_manifest)
            shutil.copyfile(fixture / "consumer.lock", consumer / "Cargo.lock")
            shutil.copyfile(fixture / "consumer.rs", consumer / "consumer.rs")
            subprocess.run(
                ["cargo", "test", "--manifest-path", str(consumer / "Cargo.toml"),
                 "--target-dir", str(target / "consumer-build")],
                cwd=source, check=True,
            )

        # Execute from the extracted archive, with no repository test sources.
        unpacked = target / "unpacked" / stem
        for selection in ["--all-targets", "--doc"]:
            subprocess.run(
                ["cargo", "test", "--locked", selection,
                 "--target-dir", str(target / "test-build")],
                cwd=unpacked, check=True,
            )


if __name__ == "__main__":
    main()
