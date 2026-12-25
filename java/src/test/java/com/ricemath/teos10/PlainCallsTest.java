package com.ricemath.teos10;

/** Plain calls with double and float arguments compile without a cast and keep their bits. */
public final class PlainCallsTest {
    private PlainCallsTest() {
    }

    public static void main(String[] args) {
        double d = Teos10.rhoT(35.0, 10.0, 1000.0);
        float f = Teos10.rhoT(35.0f, 10.0f, 1000.0f);
        double ice = Teos10.rhoIce(-10.0, 1000.0);
        float iceF = Teos10.rhoIce(-10.0f, 1000.0f);
        double g = Teos10.gibbsIce(0, 0, -10.0, 1000.0);
        float gF = Teos10.gibbsIce(0, 0, -10.0f, 1000.0f);
        // The Measured form gives the bits of the plain result.
        double viaMeasured = Teos10.rhoT(Measured.exact(35.0), Measured.exact(10.0), Measured.exact(1000.0))
                .value();
        if (Double.doubleToLongBits(d) != Double.doubleToLongBits(viaMeasured)) {
            System.out.println("FAIL plain bits differ from the Measured value");
            System.exit(1);
        }
        if (Math.abs(f - d) > 1e-4 * Math.abs(d) || Math.abs(iceF - ice) > 1e-4 * Math.abs(ice)
                || Math.abs(gF - g) > 1e-3 * Math.abs(g) + 1e-3) {
            System.out.println("FAIL float form is far from the double form");
            System.exit(1);
        }
        System.out.println("PlainCallsTest ok");
    }
}
