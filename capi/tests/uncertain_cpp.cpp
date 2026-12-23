// C++ compile test: the two headers with the same guarded types, in both orders.
#include "headers/other_measured.h"
#include "ricemath_nbody_uncertain.h"
#include "headers/other_measured.h"

int main() {
    rm_measured r = {0.5, 0.01}, rc = {1.0, 0.02};
    rm_measured_out o;
    rm_nbody_error_detail d;
    return rm_nbody_changeover_weight_u(r, rc, &o, &d) == 0 && o.note == 0 ? 0 : 1;
}
