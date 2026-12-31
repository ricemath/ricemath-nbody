"""Assistant metadata is available as an installed package resource."""

from importlib.resources import files
from pathlib import Path


def test_assistant_resource() -> None:
    """Given the package, when its resource is opened, then it equals the source catalog."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert files("pyrmathnbody").joinpath("assistant.json").read_bytes() == source.read_bytes()
