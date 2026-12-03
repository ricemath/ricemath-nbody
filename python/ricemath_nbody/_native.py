"""ctypes declarations in C export order; no shared error record."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned mirror of rm_nbody_error_detail."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        *[(n, ct.c_uint64) for n in ("expected", "found", "index")],
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


# Each declaration records argument names and C kinds, with outputs/detail last.
_DECLARATIONS = {
    "accelerations": ("mu:p mu_len:z pos:p pos_len:z softening:s acc:p acc_len:z detail:d", "int"),
    "energy": ("mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z softening:s out:p detail:d", "int"),
    "momentum": ("mu:p mu_len:z vel:p vel_len:z out:p detail:d", "int"),
    "angular_momentum": ("mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z out:p detail:d", "int"),
    "center_of_mass": (
        "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z out_pos:p out_vel:p detail:d",
        "int",
    ),
    "to_center_of_mass_frame": ("mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z detail:d", "int"),
    "min_free_fall_time": ("mu:p mu_len:z pos:p pos_len:z out:p detail:d", "int"),
    "min_crossing_time": ("pos:p pos_len:z vel:p vel_len:z out:p detail:d", "int"),
    "hill_radius": ("a:s e:s mu_body:s mu_central:s out:p detail:d", "int"),
    "virial_ratio": (
        "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z softening:s out:p detail:d",
        "int",
    ),
    "leapfrog_kdk": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "leapfrog_dkd": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "yoshida4": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "triple_jump6": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "triple_jump8": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "to_jacobi": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z out_pos:p out_pos_len:z "
            "out_vel:p out_vel_len:z detail:d"
        ),
        "int",
    ),
    "from_jacobi": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z out_pos:p out_pos_len:z "
            "out_vel:p out_vel_len:z detail:d"
        ),
        "int",
    ),
    "closest_pair": ("pos:p pos_len:z out_i:j out_j:j out_distance:p detail:d", "int"),
    "linear_closest_approach": ("r1:p v1:p r2:p v2:p dt:s out:p detail:d", "int"),
    "add": ("a:p b:p out:p detail:d", "int"),
    "sub": ("a:p b:p out:p detail:d", "int"),
    "scale": ("s:s a:p out:p detail:d", "int"),
    "dot": ("a:p b:p out:p detail:d", "int"),
    "cross": ("a:p b:p out:p detail:d", "int"),
    "norm": ("a:p out:p detail:d", "int"),
    "kick": ("vel:p vel_len:z acc:p acc_len:z h:s detail:d", "int"),
    "drift": ("pos:p pos_len:z vel:p vel_len:z h:s detail:d", "int"),
    "changeover_weight": ("r:s r_crit:s out:p detail:d", "int"),
    "changeover_weight_derivative": ("r:s r_crit:s out:p detail:d", "int"),
    "mutual_hill_radius": ("a1:s a2:s mu1:s mu2:s mu_central:s out:p detail:d", "int"),
    "linear_collision_time": (
        "r1:p v1:p r2:p v2:p radius_sum:s dt:s out_present:j out:p detail:d",
        "int",
    ),
    "merge_pair": ("mu1:s r1:p v1:p mu2:s r2:p v2:p out_mu:p out_pos:p out_vel:p detail:d", "int"),
    "suzuki4": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "suzuki6": (
        (
            "mu:p mu_len:z pos:p pos_len:z vel:p vel_len:z acc:p acc_len:z "
            "softening:s dt:s steps:u detail:d"
        ),
        "int",
    ),
    "error_kind": ("code:i", "int"),
    "error_kind_name": ("code:i", "text"),
    "version": ("", "text"),
}
_ORDER = [n for name in list(_DECLARATIONS)[:10] for n in (name, name + "_f32")]
_ORDER += list(_DECLARATIONS)[10:19]
_ORDER += [n + "_f32" for n in list(_DECLARATIONS)[10:19]]
_ORDER += [
    n
    for name in list(_DECLARATIONS)[19:]
    if name not in ("error_kind", "error_kind_name", "version")
    for n in (name, name + "_f32")
]
_ORDER += ["error_kind", "error_kind_name", "version"]
PROTOTYPES = [(name, *_DECLARATIONS[name.removesuffix("_f32")]) for name in _ORDER]


def load() -> ct.CDLL:
    """Load the explicit path, or the platform library under the repository root."""
    suffix = ".dylib" if sys.platform == "darwin" else ".dll" if sys.platform == "win32" else ".so"
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_nbody_capi" + suffix
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_NBODY_LIB")
    try:
        library = ct.CDLL(str(configured or fallback))
    except OSError as exc:
        message = f"RICEMATH_NBODY_LIB={configured!r}; repository library {fallback}: {exc}"
        raise LibraryNotFoundError(message) from exc
    for name, declaration, result in PROTOTYPES:
        scalar = ct.c_float if name.endswith("_f32") else ct.c_double
        kinds = {
            "s": scalar,
            "p": ct.POINTER(scalar),
            "z": ct.c_size_t,
            "u": ct.c_uint32,
            "i": ct.c_int32,
            "j": ct.POINTER(ct.c_size_t),
            "d": ct.POINTER(ErrorDetail),
        }
        function = getattr(library, "rm_nbody_" + name)
        function.argtypes = [kinds[field.split(":")[1]] for field in declaration.split()]
        function.restype = ct.c_char_p if result == "text" else ct.c_int32
    return library


LIB = load()
