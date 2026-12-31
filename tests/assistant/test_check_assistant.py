"""Exercise package-specific adaptations without calling the numerical library."""

import json
import math
import runpy
import unittest
from functools import partial
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import NamedTuple

import pytest

CHECKER = runpy.run_path(str(Path(__file__).resolve().parents[2] / "tools/check_assistant.py"))


class AssistantTests(unittest.TestCase):
    """Check exported inventory, safe callback construction, and native record serialization."""

    def test_public_inventory(self) -> None:
        """Given backend exports, when enumerated, then helpers and forms are omitted."""
        package = ModuleType("example")
        vars(package).update(
            area=lambda: 1,
            area_f32=lambda: 1,
            area_u=lambda: 1,
            area_u_f32=lambda: 1,
            settings=partial(int, "2"),
            points=len,
            Record=type("Record", (), {}),
            imported=int,
            __all__=[
                "area",
                "area_f32",
                "area_u",
                "area_u_f32",
                "settings",
                "points",
                "Record",
            ],
        )
        assert set(CHECKER["public"](package)) == {"area", "settings", "points"}

    def test_native_records(self) -> None:
        """Given native fields, when simplified, then JSON holds fields rather than a repr."""
        record = SimpleNamespace(value=4.0, abserr=0.0, evaluations=5, steps=1, status=0)
        assert CHECKER["simple"](record) == vars(record)

        class ValueRecord(NamedTuple):
            """A named tuple exercises its mapping serialization method."""

            value: float

        assert CHECKER["simple"](ValueRecord(4.0)) == {"value": 4.0}
        assert json.loads(json.dumps(CHECKER["simple"](record))) == vars(record)

    def test_build_callbacks_and_endpoints(self) -> None:
        """Given JSON callback names, when built, then only known callbacks and infinities work."""
        build = CHECKER["build"]
        assert build("callback", {"callback": "cube"})(2) == 8
        assert build("endpoint", "inf") == math.inf
        assert build("endpoint", "-inf") == -math.inf
        with pytest.raises(KeyError):
            build("callback", {"callback": "unknown"})

    def test_positional_wrapper(self) -> None:
        """Given a positional-only function, when its example runs, then binding preserves order."""
        entry = {"example": {"arguments": {"obj": [1, 2, 3]}}}
        assert CHECKER["run"](len, entry) == 3

    def test_comparison_edges(self) -> None:
        """Given changed keys, lengths or values, when compared, then corrupted results differ."""
        same = CHECKER["same"]
        assert not same({"a": 1}, {"b": 1})
        assert not same([1], [1, 2])
        assert not same(1.0, 1.1)
        assert not same(0.0, 1e-20)
        assert same(1.0, 1 + 1e-13)


if __name__ == "__main__":
    unittest.main()
