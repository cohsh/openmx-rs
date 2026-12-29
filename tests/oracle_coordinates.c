/* Test-only driver; the implementation is linked from the unchanged OpenMX
 * source/xyz2spherical.c and source/openmx_common.c (T. Ozaki, GNU GPL).
 * Hexadecimal IEEE-754 encodings preserve signed zeros and non-finite inputs.
 * This file and the C oracle are not dependencies of the Rust library.
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

void xyz2spherical(double x, double y, double z,
                   double xo, double yo, double zo, double result[3]);

int main(void)
{
    uint64_t input_bits[6], output_bits[3];
    double input[6], output[3];
    int count;

    _Static_assert(sizeof(double) == sizeof(uint64_t), "64-bit doubles required");
    while ((count = scanf("%" SCNx64 " %" SCNx64 " %" SCNx64
                         " %" SCNx64 " %" SCNx64 " %" SCNx64,
                         &input_bits[0], &input_bits[1], &input_bits[2],
                         &input_bits[3], &input_bits[4], &input_bits[5])) == 6) {
        memcpy(input, input_bits, sizeof(input));
        xyz2spherical(input[0], input[1], input[2], input[3], input[4], input[5], output);
        memcpy(output_bits, output, sizeof(output));
        printf("%016" PRIx64 " %016" PRIx64 " %016" PRIx64 "\n",
               output_bits[0], output_bits[1], output_bits[2]);
    }
    return count == EOF ? 0 : 2;
}
