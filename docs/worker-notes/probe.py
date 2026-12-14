import sys

sys.path.insert(0, "python")
import pyrmathnbody as nb

tests = (
    lambda: nb.norm([1e200, 1e200, 0]),
    lambda: nb.norm([1, float("nan"), 0]),
    lambda: nb.norm([1, 2]),
    lambda: nb.closest_pair([[0, 0, 0]]),
    lambda: nb.energy([1, 1], [[0, 0, 0], [0, 0, 0]], [[0, 0, 0]] * 2, 0.0),
)
for f in tests:
    try:
        print(f())
    except Exception as e:
        print(type(e).__mro__[:3], e, getattr(e, "position", None), getattr(e, "name", ""))
