// C++ includes the uncertain header and the plain header, in both orders.
#include "ricemath_mie_uncertain.h"
#include "ricemath_mie.h"
#include <cstddef>
static_assert(sizeof(rm_measured_out) == 24, "frozen size");
static_assert(offsetof(rm_measured_out_f32, note) == 8, "frozen offset");
int main() { return 0; }
