package com.ricemath.nbody;

import java.util.Arrays;
import java.util.List;

/**
 * One output of an uncertain call: value, standard deviation, gradient and warnings.
 *
 * <p>The value has the bits of the plain result. When the output is unavailable (a jump of the
 * formula near the nominal point), {@link #isAvailable()} is false and reading the value, the
 * standard deviation or the gradient throws {@link NBodyException} with the reason.
 */
public final class Uncertain {
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<String> warnings;
    private final String reason;

    Uncertain(double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = List.copyOf(warnings);
        this.reason = reason;
    }

    private void require() {
        if (reason != null) {
            throw new NBodyException(ErrorKind.UNAVAILABLE, "", reason);
        }
    }

    /**
     * Tells if the output has a value.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return reason == null;
    }

    /**
     * Gives the value, with the bits of the plain result.
     *
     * @return the value
     * @throws NBodyException when the output is unavailable
     */
    public double value() {
        require();
        return value;
    }

    /**
     * Gives the standard deviation of the output.
     *
     * @return the standard deviation
     * @throws NBodyException when the output is unavailable
     */
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * Gives the partial derivatives of the output, in the order of the inputs.
     *
     * @return a copy of the gradient
     * @throws NBodyException when the output is unavailable
     */
    public double[] gradient() {
        require();
        return gradient.clone();
    }

    /**
     * Gives the warnings of the call; each near_limit warning names the input.
     *
     * @return the warnings, empty when none
     */
    public List<String> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        if (reason != null) {
            return "unavailable (" + reason + ")";
        }
        String s = value + " +/- " + stdDev;
        return warnings.isEmpty() ? s : s + " " + warnings;
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof Uncertain u && Double.compare(value, u.value) == 0
            && Double.compare(stdDev, u.stdDev) == 0 && Arrays.equals(gradient, u.gradient)
            && warnings.equals(u.warnings) && java.util.Objects.equals(reason, u.reason);
    }

    @Override
    public int hashCode() {
        return java.util.Objects.hash(value, stdDev, Arrays.hashCode(gradient), warnings, reason);
    }
}
