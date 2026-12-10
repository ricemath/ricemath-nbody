Plan: change ctypes name assertion in python/tests/test_replay.py to identity check; grep python/ for other __name__ comparisons; run gate.
Edited line 227 to identity check and added import ctypes; running gate next.
