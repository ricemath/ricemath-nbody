Implement the two leapfrog integrators using the documented stage order and shared validation.
Write fixture replay and invariant tests first; confirm they fail on the stub.
Keep changes to the module, its tests and spec, plus this required work record.
Run focused tests for both feature modes, then the declared project gate.
Replay tests written; baseline compilation fails because both integrator exports are absent, as required. Energy criterion needs clarification: zero test mass gives zero total energy.
Implemented both methods in documented stage order; all seven focused tests pass, including both fixture types. Awaiting energy-test clarification; next run formatting and the gate.
Full gate passed with GATE GREEN, including default/no_std tests, documentation and the installed microcontroller target. No fixture changes were needed.
Independent circular-orbit calculations give specific-energy error ratios 15.997944 (KDK) and 15.996169 (DKD); the requested total energy with mu=[1,0] is identically zero.
Stopped with NEEDS_OWNER.json: the frozen energy criterion requires owner clarification. Both implementations and seven focused tests are written; the energy property tests remain pending.
