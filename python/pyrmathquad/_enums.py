# Copyright (c) 2026 Kevin J. Rice
"""The integer enums Status and Pair, one class per name for both layers."""

from enum import IntEnum

Status = IntEnum(
    "Status",
    "CONVERGED SUBDIVISION_LIMIT ROUNDOFF BAD_INTEGRAND "
    "NO_CONVERGENCE DIVERGENT EVALUATION_LIMIT UNKNOWN",
    start=0,
    module=__name__,
)
Pair = IntEnum("Pair", "GK15 GK21 GK31 GK41 GK51 GK61", start=1, module=__name__)
