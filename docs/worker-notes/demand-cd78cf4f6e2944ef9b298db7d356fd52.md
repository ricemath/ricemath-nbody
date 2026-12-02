I will inspect the C boundary and its tests, then add tests for caller-owned error details.
I will implement the detail layout, fault conversion and final write without stored state.
I will limit implementation changes to capi/src/lib.rs and the AGENTS.md appendix, and run the required checks.
Added tests first; the base fails because the new detail type is absent. Implemented fault conversion and final writes; checking focused tests next.
