package com.ricemath.teos10;

/** The bulk call keeps the bits of the plain call and marks a bad row with its status code. */
public final class BulkTest {
    private BulkTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    public static void main(String[] args) {
        double[] sa = {35.0, 35.0, -1.0, 35.0};
        double[] ct = {10.0, -5.0, 10.0, 20.0};
        double[] p = {0.0, 1000.0, 0.0, 4000.0};
        double[] out = new double[4];
        int[] status = new int[4];
        Bulk.call("rho", new double[][] {sa, ct, p}, out, status);
        for (int i = 0; i < 4; i++) {
            if (i == 2) {
                check(status[i] == Bulk.STATUS_INVALID_INPUT && Double.isNaN(out[i]), "bad row has its status");
                continue;
            }
            double want = Teos10.rho(sa[i], ct[i], p[i]);
            check(status[i] == Bulk.STATUS_OK, "good row status " + i);
            check(Double.doubleToLongBits(out[i]) == Double.doubleToLongBits(want), "good row bits " + i);
        }
        // A constant input (length 1) is used for every row.
        double[] ctColumn = {1.0, 5.0, 9.0};
        double[] o3 = new double[3];
        int[] s3 = new int[3];
        Bulk.call("rho", new double[][] {{35.0}, ctColumn, {0.0}}, o3, s3);
        for (int i = 0; i < 3; i++) {
            check(Double.doubleToLongBits(o3[i]) == Double.doubleToLongBits(Teos10.rho(35.0, ctColumn[i], 0.0)),
                    "constant input row " + i);
        }
        // A bad call writes nothing.
        double[] keep = {7.0, 7.0};
        int[] keepStatus = {9, 9};
        boolean threw = false;
        try {
            Bulk.call("no_such_function", new double[][] {{1.0}}, keep, keepStatus);
        } catch (IllegalArgumentException e) {
            threw = true;
        }
        check(threw && keep[0] == 7.0 && keepStatus[1] == 9, "unknown function");
        threw = false;
        try {
            Bulk.call("rho", new double[][] {{1.0}, {1.0}}, keep, keepStatus);
        } catch (IllegalArgumentException e) {
            threw = true;
        }
        check(threw && keep[0] == 7.0, "input count");
        System.out.println("BulkTest ok");
    }
}
