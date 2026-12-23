/* Measured call: size parameter from a radius, a wavelength and a medium index, each with a
 * standard deviation. Always read the note, also after status 0. */
#include <stdio.h>
#include "ricemath_mie_uncertain.h"

int main(void) {
    rm_measured radius = {0.5, 0.3};
    rm_measured wavelength = {0.55, 0.001};
    rm_measured n_medium = {1.33, 0.001};
    rm_measured_out x;
    rm_mie_error_detail detail;
    int32_t status = rm_mie_size_parameter_u(radius, wavelength, n_medium, &x, &detail);
    if (status != 0) {
        printf("error %d (%s): %s\n", (int)status, detail.field, detail.reason);
        return 1;
    }
    printf("x = %g +/- %g\n", x.value, x.std_dev);
    if (x.note != 0) { /* status 0 does not mean "no warning" */
        printf("note %d: %s\n", (int)x.note, rm_mie_note_text(x.note));
    }
    return 0;
}
