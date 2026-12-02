#include "ricemath_nbody.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    const double mu[] = {0.6, 0.4};
    double pos[] = {-0.4,0,0, 0.6,0,0};
    double vel[] = {0,-0.5,0, 0,0.75,0};
    double acc[6] = {0};
    double initial = 0;
    double energy = 0;
    double angular[3] = {0};
    double time = 0;
    double distance = 0;
    size_t i = 0;
    size_t j = 0;
    const float mu_f32[] = {0.6f, 0.4f};
    const float pos_f32[] = {-0.4f,0,0, 0.6f,0,0};
    const float vel_f32[] = {0,-0.5f,0, 0,0.75f,0};
    float energy_f32 = 0;
    rm_nbody_error_detail detail;
    int32_t code;
    if (rm_nbody_energy(mu,2,pos,2,vel,2,0,&initial,NULL) != 0) { return 1; }
    printf("energy %.15g\n", initial);
    if (rm_nbody_angular_momentum(mu,2,pos,2,vel,2,angular,NULL) != 0) { return 1; }
    printf("angular_momentum %.15g %.15g %.15g\n", angular[0], angular[1], angular[2]);
    if (rm_nbody_min_free_fall_time(mu,2,pos,2,&time,NULL) != 0) { return 1; }
    printf("min_free_fall_time %.15g\n", time);
    if (rm_nbody_yoshida4(mu,2,pos,2,vel,2,acc,2,0,0.01,100,NULL) != 0) { return 1; }
    if (rm_nbody_energy(mu,2,pos,2,vel,2,0,&energy,NULL) != 0) { return 1; }
    printf("energy_after %.15g relative_change %.3e\n", energy, (energy - initial) / initial);
    if (rm_nbody_closest_pair(pos,2,&i,&j,&distance,NULL) != 0) { return 1; }
    printf("closest_pair %zu %zu %.15g\n", i, j, distance);
    if (rm_nbody_energy_f32(mu_f32,2,pos_f32,2,vel_f32,2,0,&energy_f32,NULL) != 0) { return 1; }
    printf("energy_f32 %.6g\n", (double)energy_f32);
    code = rm_nbody_hill_radius(1,1,0.4,0.6,&distance,&detail);
    printf("hill_radius code %" PRId32 " kind %" PRId32 " %s input %" PRId32 " field %s\n",
           code, rm_nbody_error_kind(code), rm_nbody_error_kind_name(code), code / 256 - 1, detail.field);
    return 0;
}
