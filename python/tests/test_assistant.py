"""Check the assistant catalog through the installed package resource API."""

import importlib.resources
from pathlib import Path


def test_assistant_resource() -> None:
    """Given the package, when opening its catalog, then it equals the documented catalog."""
    resource = importlib.resources.files("pyrmathquad").joinpath("assistant.json")
    expected = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert resource.read_bytes() == expected.read_bytes()


if __name__ == "__main__":
    test_assistant_resource()
    print("assistant resource: equal to docs/assistant/functions.json")
